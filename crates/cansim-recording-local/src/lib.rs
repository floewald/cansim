#![forbid(unsafe_code)]

//! Private local durable storage for one managed virtual recording attempt.
//!
//! This adapter deliberately owns neither a session nor analysis/replay.  The
//! application keeps those responsibilities and composes this type around one
//! [`cansim_core::VirtualRecordingCoordinator`].  Its directory layout and
//! bytes are private v1 implementation details, not an interchange format.

use std::error::Error;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use cansim_core::{
    AdapterId, CanCapturePoint, CanEndpointId, CanFdFlags, CanFrame, CanFrameForm, CanIdentifier,
    CanJournalEntry, CanJournalFactSink, CanJournalFactSinkAppend, CanJournalPayload,
    CanObservationProvenance, CanTransmitIntent, CanTransmitOrigin, CanTxAccepted, CanTxCompleted,
    CanTxCompletionEvidence, CanTxId, CanTxRejectReason, CanTxRejected, ClassicDlc,
    ErrorStateIndicator, JournalSequence, RecordedCanJournalFact, RecordingBackpressureChanged,
    RecordingId, RecordingPersistenceGap, RecordingStarted, RecordingWriteFailed,
    RecordingWriteFailure, VirtualActorId, VirtualCanSession, VirtualRecordingCapacity,
    VirtualRecordingCoordinator, VirtualRecordingCoordinatorError, VirtualRecordingHealth,
    VirtualRecordingStartError, VirtualRecordingStatus, VirtualTransmitResult,
};

mod guarded_audit;
mod physical_snapshot;
mod session_v2_archive;
mod session_v3_archive;
mod session_v3_stream;
pub use session_v3_archive::{read_rx_v3_archive, save_rx_v3_archive};
pub use session_v3_stream::*;
mod virtual_catalog;
pub use guarded_audit::{
    GuardedAuditAckV1, GuardedAuditWriterIdV1, GuardedAuditWriterV1, read_guarded_audit_page,
    read_guarded_audit_v1, validate_guarded_audit_entry_v1,
};
pub use physical_snapshot::{
    MAX_PHYSICAL_SNAPSHOT_FACTS, MAX_PHYSICAL_STREAM_FACTS, PhysicalRecordingDisposition,
    PhysicalRecordingFinalization, PhysicalRecordingReadError, PhysicalRecordingReader,
    PhysicalRecordingRecovery, PhysicalSnapshotWriterError, PhysicalStreamRecordingReader,
    PhysicalStreamWriter, PhysicalStreamWriterError, save_physical_snapshot,
};
pub use session_v2_archive::{
    RxSessionV2SegmentedWriter, RxSessionV2StreamWriter, SegmentedAppendOutcome,
    SegmentedPrefixPage, SegmentedPrefixRecovery, SegmentedRecordProducer,
    SegmentedTerminalCommitment, read_rx_v2_archive, read_rx_v2_archive_page,
    read_rx_v2_segmented_page, save_rx_v2_archive,
};
pub use virtual_catalog::{VirtualCatalogError, scan_virtual_catalog};

const HEADER_NAME: &str = "header.v1";
const CHUNKS_DIRECTORY: &str = "chunks";
const MANIFEST_NAME: &str = "manifest.v1";
const FINALIZATION_PENDING_NAME: &str = "finalization.pending.v1";
const HEADER_MAGIC: &[u8; 8] = b"CSLRH001";
const CHUNK_MAGIC: &[u8; 8] = b"CSLRC001";
const MANIFEST_MAGIC: &[u8; 8] = b"CSLRM001";
const FINALIZATION_PENDING_MAGIC: &[u8; 8] = b"CSLRP001";
const FORMAT_VERSION: u16 = 1;

/// The virtual capture profile named by a local private-v1 header.
///
/// It says only what the recording attempt was configured to carry. It does
/// not claim physical capability, source fidelity, or a public file profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualCaptureProfile {
    /// The current virtual reference path permits both Classic CAN and CAN FD.
    ClassicAndCanFd,
    /// Configured target-position fixture, not the distinct motor-v1 decoder.
    /// This label does not validate payloads; strict decoding remains necessary.
    /// Persist the identity rather than infer it from identifier0x101.
    MotorTargetV1,
}

impl VirtualCaptureProfile {
    const fn code(self) -> u8 {
        match self {
            Self::ClassicAndCanFd => 1,
            Self::MotorTargetV1 => 2,
        }
    }

    fn from_code(code: u8) -> Result<Self, LocalRecoveryError> {
        match code {
            1 => Ok(Self::ClassicAndCanFd),
            2 => Ok(Self::MotorTargetV1),
            _ => Err(LocalRecoveryError::InvalidHeader),
        }
    }
}

/// A private local writer bound to one coordinator and one recording attempt.
///
/// The wrapper exposes only managed transmit, drain, and finalization. There
/// is intentionally no public sink-replacement route.
#[derive(Debug)]
pub struct LocalVirtualRecording {
    coordinator: VirtualRecordingCoordinator,
    writer: LocalWriter,
}

impl LocalVirtualRecording {
    /// Creates a recording in a path that must not already exist.
    ///
    /// The header is written, read back, and `sync_all()` succeeds before the
    /// canonical `RecordingStarted` fact is admitted to the supplied newly
    /// created virtual session. This reports one local writer-protection level;
    /// it does not assert directory-entry or universal power-loss durability.
    pub fn create(
        session: &mut VirtualCanSession,
        directory: impl Into<PathBuf>,
        recording_id: RecordingId,
        profile: VirtualCaptureProfile,
        capacity: VirtualRecordingCapacity,
    ) -> Result<Self, LocalRecordingStartError> {
        let writer = LocalWriter::create(directory.into(), recording_id, profile)?;
        let coordinator = VirtualRecordingCoordinator::start_new_virtual_session(
            session,
            recording_id,
            capacity,
        )?;
        Ok(Self {
            coordinator,
            writer,
        })
    }

    /// Returns the coordinator status without finalization or durability claims.
    #[must_use]
    pub fn status(&self) -> VirtualRecordingStatus {
        self.coordinator.status()
    }

    /// Pre-admits and performs one virtual transport operation through this
    /// recording attempt's single coordinator.
    pub fn transmit(
        &mut self,
        session: &mut VirtualCanSession,
        endpoint: cansim_core::CanEndpointId,
        sender: VirtualActorId,
        frame: CanFrame,
    ) -> Result<VirtualTransmitResult, LocalRecordingError> {
        if self.writer.is_finalized() {
            return Err(LocalRecordingError::Finalized);
        }
        self.coordinator
            .transmit(session, endpoint, sender, frame)
            .map_err(LocalRecordingError::TransmitCoordinator)
    }

    /// Writes every currently pending canonical fact in exact journal order.
    ///
    /// A successful return means each newly accepted fact passed this writer's
    /// write/read-back/`sync_all()` path. It does not finalize the artifact.
    pub fn drain(&mut self, session: &mut VirtualCanSession) -> Result<usize, LocalRecordingError> {
        if self.writer.is_finalized() {
            return Err(LocalRecordingError::Finalized);
        }
        self.coordinator
            .drain_into_recording(session, &mut self.writer)
            .map_err(LocalRecordingError::DrainCoordinator)
    }

    /// Syncs pending facts, then explicitly releases the accepted live prefix.
    ///
    /// Unlike `drain`, this opts out of whole-history live inspection. Readers
    /// must use the stored artifact for released facts; global sequence numbers
    /// and transport state are unchanged. A failed drain releases nothing.
    /// This synchronous tracer is not a production continuous recording worker.
    pub fn drain_and_release(
        &mut self,
        session: &mut VirtualCanSession,
    ) -> Result<usize, LocalRecordingError> {
        self.drain(session)?;
        self.coordinator
            .release_accepted_prefix(session)
            .map_err(LocalRecordingError::ReleaseCoordinator)
    }

    /// Writes a terminal manifest only for a healthy, caught-up attempt.
    ///
    /// The resulting value is a local `file-sync-all-succeeded` report, not a
    /// broader filesystem or power-loss guarantee.
    pub fn finalize(
        &mut self,
        session: &mut VirtualCanSession,
    ) -> Result<LocalRecordingFinalization, LocalRecordingFinalizeError> {
        if self.writer.is_finalized() {
            return Err(LocalRecordingFinalizeError::AlreadyFinalized);
        }
        let status = self
            .coordinator
            .status_for_session(session)
            .map_err(LocalRecordingFinalizeError::Coordinator)?;
        if status.health() != VirtualRecordingHealth::Healthy {
            return Err(LocalRecordingFinalizeError::UncleanHealth(status.health()));
        }
        if status.pending_fact_count() != 0 {
            return Err(LocalRecordingFinalizeError::PendingFacts {
                count: status.pending_fact_count(),
            });
        }
        // Released facts remain part of the canonical lifetime horizon. Their
        // absence from the live Vec must neither block nor fabricate completion.
        if self.writer.fact_count != session.journal().appended_count() {
            return Err(LocalRecordingFinalizeError::UnmanagedFacts);
        }
        let final_sequence = self
            .writer
            .last_committed
            .ok_or(LocalRecordingFinalizeError::NoCommittedFacts)?;
        self.writer.finalize(final_sequence)?;
        Ok(LocalRecordingFinalization::FileSyncAllSucceeded {
            recording_id: self.writer.recording_id,
            final_sequence: final_sequence.value(),
            fact_count: self.writer.fact_count,
        })
    }

    #[cfg(test)]
    fn reject_next_append_for_test(&mut self) {
        self.writer.reject_next_append_for_test = true;
    }

    #[cfg(test)]
    fn fail_next_manifest_sync_after_verify_for_test(&mut self) {
        self.writer.fail_next_manifest_sync_after_verify_for_test = true;
    }
}

/// The strongest truthful terminal report made by this adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalRecordingFinalization {
    /// Every chunk and the terminal manifest completed this writer's local
    /// write/read-back/`sync_all()` path.
    FileSyncAllSucceeded {
        recording_id: RecordingId,
        final_sequence: u64,
        fact_count: u64,
    },
}

/// Start failure for one local private-v1 attempt.
#[derive(Debug)]
pub enum LocalRecordingStartError {
    /// The directory/header writer could not begin a new local attempt.
    Writer(LocalWriterError),
    /// The virtual coordinator rejected the requested new-session start.
    Coordinator(VirtualRecordingStartError),
}

impl fmt::Display for LocalRecordingStartError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Writer(error) => {
                write!(formatter, "local recording writer start failed: {error}")
            }
            Self::Coordinator(error) => {
                write!(formatter, "virtual recording start failed: {error:?}")
            }
        }
    }
}

impl Error for LocalRecordingStartError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Writer(error) => Some(error),
            Self::Coordinator(_) => None,
        }
    }
}

impl From<LocalWriterError> for LocalRecordingStartError {
    fn from(value: LocalWriterError) -> Self {
        Self::Writer(value)
    }
}

impl From<VirtualRecordingStartError> for LocalRecordingStartError {
    fn from(value: VirtualRecordingStartError) -> Self {
        Self::Coordinator(value)
    }
}

/// Failure while operating a local recording attempt.
#[derive(Debug)]
pub enum LocalRecordingError {
    /// This artifact already has a terminal manifest and cannot accept facts.
    Finalized,
    /// The inward coordinator rejected a source operation before writer use.
    TransmitCoordinator(VirtualRecordingCoordinatorError<std::convert::Infallible>),
    /// The accepted live prefix could not safely be released.
    ReleaseCoordinator(VirtualRecordingCoordinatorError<std::convert::Infallible>),
    /// The inward coordinator rejected a writer result while draining.
    DrainCoordinator(VirtualRecordingCoordinatorError<LocalWriterError>),
}

impl fmt::Display for LocalRecordingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Finalized => write!(formatter, "local recording is already finalized"),
            Self::TransmitCoordinator(error) => {
                write!(formatter, "managed transmit failed: {error:?}")
            }
            Self::ReleaseCoordinator(error) => {
                write!(formatter, "local recording release failed: {error:?}")
            }
            Self::DrainCoordinator(error) => {
                write!(formatter, "local recording drain failed: {error:?}")
            }
        }
    }
}

impl Error for LocalRecordingError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Finalized
            | Self::TransmitCoordinator(_)
            | Self::DrainCoordinator(_)
            | Self::ReleaseCoordinator(_) => None,
        }
    }
}

/// Why a terminal manifest was not written.
#[derive(Debug)]
pub enum LocalRecordingFinalizeError {
    /// This artifact already reached its terminal local state.
    AlreadyFinalized,
    /// The bound source changed or has direct, unmanaged facts.
    Coordinator(VirtualRecordingCoordinatorError<std::convert::Infallible>),
    /// Canonical recording health has already made this attempt unclean.
    UncleanHealth(VirtualRecordingHealth),
    /// Canonical facts still await a definite local writer acceptance.
    PendingFacts { count: usize },
    /// The writer cannot account for every canonical journal fact.
    UnmanagedFacts,
    /// No canonical fact was committed, so no terminal horizon exists.
    NoCommittedFacts,
    /// The terminal manifest did not complete the local writer's protection path.
    Writer(LocalWriterError),
}

impl fmt::Display for LocalRecordingFinalizeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyFinalized => write!(formatter, "local recording is already finalized"),
            Self::Coordinator(error) => {
                write!(formatter, "cannot finalize local recording: {error:?}")
            }
            Self::UncleanHealth(health) => write!(
                formatter,
                "cannot finalize unclean recording health: {health:?}"
            ),
            Self::PendingFacts { count } => {
                write!(formatter, "cannot finalize with {count} pending fact(s)")
            }
            Self::UnmanagedFacts => {
                write!(formatter, "cannot finalize after unmanaged journal facts")
            }
            Self::NoCommittedFacts => write!(
                formatter,
                "cannot finalize without a committed journal fact"
            ),
            Self::Writer(error) => write!(formatter, "cannot finalize local recording: {error}"),
        }
    }
}

impl Error for LocalRecordingFinalizeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Coordinator(_) => None,
            Self::Writer(error) => Some(error),
            Self::AlreadyFinalized
            | Self::UncleanHealth(_)
            | Self::PendingFacts { .. }
            | Self::UnmanagedFacts
            | Self::NoCommittedFacts => None,
        }
    }
}

impl From<LocalWriterError> for LocalRecordingFinalizeError {
    fn from(value: LocalWriterError) -> Self {
        Self::Writer(value)
    }
}

/// Metadata-only recovery result for a private-v1 directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalRecordingRecovery {
    /// Header, every contiguous chunk, and terminal manifest agree exactly.
    Finalized {
        recording_id: RecordingId,
        final_sequence: u64,
        fact_count: u64,
    },
    /// The verified prefix is useful evidence but not a clean artifact.
    RecoverableUncleanPrefix {
        recording_id: RecordingId,
        verified_through: Option<u64>,
        fact_count: u64,
    },
}

/// Recovers only recording metadata and integrity horizons, never facts.
pub fn recover(directory: impl AsRef<Path>) -> Result<LocalRecordingRecovery, LocalRecoveryError> {
    let directory = directory.as_ref();
    let header =
        parse_header(&fs::read(directory.join(HEADER_NAME)).map_err(LocalRecoveryError::Io)?)?;
    let chunks_directory = directory.join(CHUNKS_DIRECTORY);
    let (mut sequences, mut clean_chunks) = match fs::read_dir(&chunks_directory) {
        Ok(entries) => (
            entries
                .map(|entry| entry.map_err(LocalRecoveryError::Io))
                .collect::<Result<Vec<_>, _>>()?,
            true,
        ),
        Err(error) if error.kind() == io::ErrorKind::NotFound => (Vec::new(), false),
        Err(error) => return Err(LocalRecoveryError::Io(error)),
    };
    sequences.sort_by_key(|entry| entry.file_name());

    let mut expected = 1_u64;
    let mut fact_count = 0_u64;
    let mut verified_through = None;
    for entry in sequences {
        let name = entry.file_name();
        let Some(sequence) = parse_chunk_file_name(name.as_os_str().to_string_lossy().as_ref())
        else {
            clean_chunks = false;
            break;
        };
        if sequence != expected {
            clean_chunks = false;
            break;
        }
        let bytes = match fs::read(entry.path()) {
            Ok(bytes) => bytes,
            Err(_) => {
                clean_chunks = false;
                break;
            }
        };
        match parse_chunk(&bytes, header.recording_id) {
            Ok(chunk) if chunk.sequence == expected => {
                verified_through = Some(chunk.sequence);
                fact_count += 1;
                expected += 1;
            }
            _ => {
                clean_chunks = false;
                break;
            }
        }
    }

    let manifest = fs::read(directory.join(MANIFEST_NAME))
        .ok()
        .and_then(|bytes| parse_manifest(&bytes, header.recording_id).ok());
    let finalization_pending = directory
        .join(FINALIZATION_PENDING_NAME)
        .try_exists()
        .map_err(LocalRecoveryError::Io)?;
    let finalized = clean_chunks
        && !finalization_pending
        && manifest.is_some_and(|manifest| {
            manifest.final_sequence == verified_through
                && manifest.fact_count == fact_count
                && manifest.profile == header.profile
        });
    if finalized {
        let manifest = manifest.expect("checked as present above");
        Ok(LocalRecordingRecovery::Finalized {
            recording_id: header.recording_id,
            final_sequence: manifest
                .final_sequence
                .expect("a finalized manifest has one committed chunk"),
            fact_count,
        })
    } else {
        Ok(LocalRecordingRecovery::RecoverableUncleanPrefix {
            recording_id: header.recording_id,
            verified_through,
            fact_count,
        })
    }
}

/// Detects the one semantic identity violation that must never be downgraded
/// into a merely unclean prefix: a health fact attributed to another attempt.
fn reject_mismatched_health_fact(
    directory: &Path,
    recording_id: RecordingId,
) -> Result<(), LocalRecoveryError> {
    let chunks = match fs::read_dir(directory.join(CHUNKS_DIRECTORY)) {
        Ok(chunks) => chunks,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(LocalRecoveryError::Io(error)),
    };
    for entry in chunks {
        let entry = entry.map_err(LocalRecoveryError::Io)?;
        if parse_chunk_file_name(entry.file_name().to_string_lossy().as_ref()).is_none() {
            continue;
        }
        let bytes = fs::read(entry.path()).map_err(LocalRecoveryError::Io)?;
        if matches!(
            parse_chunk(&bytes, recording_id),
            Err(LocalRecoveryError::RecordingIdentityMismatch)
        ) {
            return Err(LocalRecoveryError::RecordingIdentityMismatch);
        }
    }
    Ok(())
}

/// The integrity disposition of one immutable local-reader snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalRecordingDisposition {
    /// Header, chunks, and terminal manifest agreed at open time.
    Finalized {
        final_sequence: u64,
        fact_count: u64,
    },
    /// Only a verified contiguous prefix was available at open time.
    RecoverableUncleanPrefix {
        verified_through: Option<u64>,
        fact_count: u64,
    },
}

/// One bounded, immutable page from a private local recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalRecordingFactPage {
    facts: Vec<RecordedCanJournalFact>,
    next_sequence: Option<u64>,
    has_more: bool,
}

impl LocalRecordingFactPage {
    #[must_use]
    pub fn facts(&self) -> &[RecordedCanJournalFact] {
        &self.facts
    }
    #[must_use]
    pub const fn next_sequence(&self) -> Option<u64> {
        self.next_sequence
    }
    #[must_use]
    pub const fn has_more(&self) -> bool {
        self.has_more
    }
}

/// Read-only, validated view of one private-v1 local artifact.
///
/// It stores only snapshot metadata. Individual chunks are decoded anew for a
/// requested page, so opening a long recording does not retain its facts.
#[derive(Debug)]
pub struct LocalRecordingReader {
    directory: PathBuf,
    recording_id: RecordingId,
    disposition: LocalRecordingDisposition,
    profile: VirtualCaptureProfile,
}

impl LocalRecordingReader {
    /// Opens one private-v1 directory as historical evidence.
    pub fn open(directory: impl Into<PathBuf>) -> Result<Self, LocalRecordingReadError> {
        let directory = directory.into();
        let recovery = recover(&directory).map_err(LocalRecordingReadError::Recovery)?;
        let (recording_id, disposition) = match recovery {
            LocalRecordingRecovery::Finalized {
                recording_id,
                final_sequence,
                fact_count,
            } => (
                recording_id,
                LocalRecordingDisposition::Finalized {
                    final_sequence,
                    fact_count,
                },
            ),
            LocalRecordingRecovery::RecoverableUncleanPrefix {
                recording_id,
                verified_through,
                fact_count,
            } => (
                recording_id,
                LocalRecordingDisposition::RecoverableUncleanPrefix {
                    verified_through,
                    fact_count,
                },
            ),
        };
        reject_mismatched_health_fact(&directory, recording_id)
            .map_err(LocalRecordingReadError::Recovery)?;
        let profile = parse_header(
            &fs::read(directory.join(HEADER_NAME)).map_err(LocalRecordingReadError::Io)?,
        )
        .map_err(LocalRecordingReadError::Recovery)?
        .profile;
        Ok(Self {
            directory,
            recording_id,
            disposition,
            profile,
        })
    }

    #[must_use]
    pub const fn recording_id(&self) -> RecordingId {
        self.recording_id
    }
    #[must_use]
    pub const fn disposition(&self) -> LocalRecordingDisposition {
        self.disposition
    }

    #[must_use]
    pub const fn profile(&self) -> VirtualCaptureProfile {
        self.profile
    }

    /// Returns at most 256 persisted facts starting at the requested sequence.
    ///
    /// The artifact is revalidated before every page. A changed directory does
    /// not retain the earlier clean or prefix claim.
    pub fn page_from(
        &self,
        first_sequence: u64,
        limit: usize,
    ) -> Result<LocalRecordingFactPage, LocalRecordingReadError> {
        if !(1..=256).contains(&limit) {
            return Err(LocalRecordingReadError::InvalidLimit);
        }
        self.ensure_snapshot_unchanged()?;
        let horizon = match self.disposition {
            LocalRecordingDisposition::Finalized { final_sequence, .. } => Some(final_sequence),
            LocalRecordingDisposition::RecoverableUncleanPrefix {
                verified_through, ..
            } => verified_through,
        };
        let Some(horizon) = horizon else {
            return if first_sequence == 1 {
                Ok(LocalRecordingFactPage {
                    facts: Vec::new(),
                    next_sequence: None,
                    has_more: false,
                })
            } else {
                Err(LocalRecordingReadError::SequenceOutsideSnapshot)
            };
        };
        if first_sequence == 0 || first_sequence > horizon.saturating_add(1) {
            return Err(LocalRecordingReadError::SequenceOutsideSnapshot);
        }
        if first_sequence == horizon.saturating_add(1) {
            return Ok(LocalRecordingFactPage {
                facts: Vec::new(),
                next_sequence: None,
                has_more: false,
            });
        }
        let last = first_sequence.saturating_add(limit as u64 - 1).min(horizon);
        let mut facts = Vec::with_capacity((last - first_sequence + 1) as usize);
        for sequence in first_sequence..=last {
            let bytes = fs::read(self.directory.join(CHUNKS_DIRECTORY).join(chunk_file_name(
                JournalSequence::from_recorded(sequence).expect("page sequences are non-zero"),
            )))
            .map_err(LocalRecordingReadError::Io)?;
            let chunk = parse_chunk(&bytes, self.recording_id)
                .map_err(LocalRecordingReadError::Recovery)?;
            if chunk.sequence != sequence {
                return Err(LocalRecordingReadError::ArtifactChanged);
            }
            facts.push(chunk.fact);
        }
        let has_more = last < horizon;
        Ok(LocalRecordingFactPage {
            facts,
            next_sequence: has_more.then_some(last + 1),
            has_more,
        })
    }

    fn ensure_snapshot_unchanged(&self) -> Result<(), LocalRecordingReadError> {
        let current = Self::open(self.directory.clone())?;
        if current.recording_id != self.recording_id
            || current.disposition != self.disposition
            || current.profile != self.profile
        {
            return Err(LocalRecordingReadError::ArtifactChanged);
        }
        Ok(())
    }
}

/// Failure while opening or paging a private local recording artifact.
#[derive(Debug)]
pub enum LocalRecordingReadError {
    Recovery(LocalRecoveryError),
    Io(io::Error),
    InvalidLimit,
    SequenceOutsideSnapshot,
    ArtifactChanged,
}

impl fmt::Display for LocalRecordingReadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Recovery(error) => write!(formatter, "invalid local recording artifact: {error}"),
            Self::Io(error) => write!(formatter, "local recording read failed: {error}"),
            Self::InvalidLimit => write!(formatter, "recording page limit must be 1 through 256"),
            Self::SequenceOutsideSnapshot => {
                write!(formatter, "recording cursor is outside its snapshot")
            }
            Self::ArtifactChanged => {
                write!(formatter, "recording artifact changed after it was opened")
            }
        }
    }
}

impl Error for LocalRecordingReadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Recovery(error) => Some(error),
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct LocalWriter {
    directory: PathBuf,
    recording_id: RecordingId,
    profile: VirtualCaptureProfile,
    last_committed: Option<JournalSequence>,
    fact_count: u64,
    state: LocalWriterState,
    #[cfg(test)]
    reject_next_append_for_test: bool,
    #[cfg(test)]
    fail_next_manifest_sync_after_verify_for_test: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LocalWriterState {
    Open,
    Finalized,
}

impl LocalWriter {
    fn create(
        directory: PathBuf,
        recording_id: RecordingId,
        profile: VirtualCaptureProfile,
    ) -> Result<Self, LocalWriterError> {
        if directory.exists() {
            return Err(LocalWriterError::DirectoryAlreadyExists { directory });
        }
        fs::create_dir(&directory).map_err(LocalWriterError::Io)?;
        fs::create_dir(directory.join(CHUNKS_DIRECTORY)).map_err(LocalWriterError::Io)?;
        let header = encode_header(recording_id, profile);
        write_verify_sync(&directory.join(HEADER_NAME), &header, true)?;
        Ok(Self {
            directory,
            recording_id,
            profile,
            last_committed: None,
            fact_count: 0,
            state: LocalWriterState::Open,
            #[cfg(test)]
            reject_next_append_for_test: false,
            #[cfg(test)]
            fail_next_manifest_sync_after_verify_for_test: false,
        })
    }

    fn write_chunk(&mut self, entry: &CanJournalEntry) -> Result<(), LocalWriterAppendError> {
        if self.is_finalized() {
            return Err(LocalWriterAppendError::Rejected(
                LocalWriterError::AlreadyFinalized,
            ));
        }
        #[cfg(test)]
        if self.reject_next_append_for_test {
            self.reject_next_append_for_test = false;
            return Err(LocalWriterAppendError::Rejected(
                LocalWriterError::InjectedFailure,
            ));
        }
        let expected = self
            .last_committed
            .map_or(1, |sequence| sequence.value().saturating_add(1));
        if entry.sequence().value() != expected {
            return Err(LocalWriterAppendError::Rejected(
                LocalWriterError::UnexpectedSequence {
                    expected,
                    actual: entry.sequence().value(),
                },
            ));
        }
        let bytes = encode_chunk(self.recording_id, entry);
        let path = self
            .directory
            .join(CHUNKS_DIRECTORY)
            .join(chunk_file_name(entry.sequence()));
        write_verify_sync(&path, &bytes, true).map_err(LocalWriterAppendError::Indeterminate)?;
        self.last_committed = Some(entry.sequence());
        self.fact_count += 1;
        Ok(())
    }

    fn finalize(&mut self, final_sequence: JournalSequence) -> Result<(), LocalWriterError> {
        if self.is_finalized() {
            return Err(LocalWriterError::AlreadyFinalized);
        }
        let pending_path = self.directory.join(FINALIZATION_PENDING_NAME);
        let pending = encode_finalization_pending(
            self.recording_id,
            self.profile,
            final_sequence,
            self.fact_count,
        );
        write_verify_sync(&pending_path, &pending, true)?;
        let bytes = encode_manifest(
            self.recording_id,
            self.profile,
            final_sequence,
            self.fact_count,
        );
        #[cfg(test)]
        let fail_manifest_sync_after_verify =
            std::mem::take(&mut self.fail_next_manifest_sync_after_verify_for_test);
        #[cfg(not(test))]
        let fail_manifest_sync_after_verify = false;
        write_verify_sync_inner(
            &self.directory.join(MANIFEST_NAME),
            &bytes,
            true,
            fail_manifest_sync_after_verify,
        )?;
        fs::remove_file(&pending_path).map_err(LocalWriterError::Io)?;
        self.state = LocalWriterState::Finalized;
        Ok(())
    }

    const fn is_finalized(&self) -> bool {
        matches!(self.state, LocalWriterState::Finalized)
    }
}

impl CanJournalFactSink for LocalWriter {
    type Error = LocalWriterError;

    fn append(&mut self, entry: &CanJournalEntry) -> CanJournalFactSinkAppend<Self::Error> {
        match self.write_chunk(entry) {
            Ok(()) => CanJournalFactSinkAppend::Accepted,
            Err(LocalWriterAppendError::Rejected(error)) => {
                CanJournalFactSinkAppend::Rejected(error)
            }
            Err(LocalWriterAppendError::Indeterminate(error)) => {
                CanJournalFactSinkAppend::Indeterminate(error)
            }
        }
    }
}

#[derive(Debug)]
enum LocalWriterAppendError {
    Rejected(LocalWriterError),
    Indeterminate(LocalWriterError),
}

/// Local writer failure category. OS diagnostics are preserved as sources.
#[derive(Debug)]
pub enum LocalWriterError {
    /// A terminal manifest was already accepted for this writer instance.
    AlreadyFinalized,
    /// A caller tried to overwrite or join an existing recording directory.
    DirectoryAlreadyExists { directory: PathBuf },
    /// A canonical sequence did not match this writer's committed horizon.
    UnexpectedSequence { expected: u64, actual: u64 },
    /// A test-only pre-write failure prevented any append attempt.
    InjectedFailure,
    /// A test-only failure after write/read-back and before `sync_all()`.
    InjectedSyncFailure,
    /// A local filesystem operation failed.
    Io(io::Error),
    /// A write completed but did not read back as the exact expected bytes.
    VerificationFailed,
}

impl fmt::Display for LocalWriterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyFinalized => write!(formatter, "local writer is already finalized"),
            Self::DirectoryAlreadyExists { directory } => {
                write!(
                    formatter,
                    "recording directory already exists: {}",
                    directory.display()
                )
            }
            Self::UnexpectedSequence { expected, actual } => {
                write!(
                    formatter,
                    "writer expected journal sequence {expected}, got {actual}"
                )
            }
            Self::InjectedFailure => write!(formatter, "test-only local writer failure"),
            Self::InjectedSyncFailure => {
                write!(formatter, "test-only local writer sync failure")
            }
            Self::Io(error) => write!(formatter, "local filesystem error: {error}"),
            Self::VerificationFailed => write!(formatter, "written local bytes did not verify"),
        }
    }
}

impl Error for LocalWriterError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::AlreadyFinalized
            | Self::DirectoryAlreadyExists { .. }
            | Self::UnexpectedSequence { .. }
            | Self::InjectedFailure
            | Self::InjectedSyncFailure
            | Self::VerificationFailed => None,
        }
    }
}

/// Recovery failure before a truthful prefix identity can be established.
#[derive(Debug)]
pub enum LocalRecoveryError {
    /// Header bytes are absent, malformed, or incompatible with this private v1 reader.
    InvalidHeader,
    /// A persisted recording-health fact named a different recording attempt.
    RecordingIdentityMismatch,
    /// Metadata could not be read from the local filesystem.
    Io(io::Error),
}

impl fmt::Display for LocalRecoveryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHeader => write!(formatter, "invalid private local recording header"),
            Self::RecordingIdentityMismatch => write!(
                formatter,
                "recording-health fact identity differs from the local header"
            ),
            Self::Io(error) => write!(formatter, "local recording metadata error: {error}"),
        }
    }
}

impl Error for LocalRecoveryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::InvalidHeader | Self::RecordingIdentityMismatch => None,
        }
    }
}

fn write_verify_sync(path: &Path, bytes: &[u8], create_new: bool) -> Result<(), LocalWriterError> {
    write_verify_sync_inner(path, bytes, create_new, false)
}

fn write_verify_sync_inner(
    path: &Path,
    bytes: &[u8],
    create_new: bool,
    fail_sync_after_verify: bool,
) -> Result<(), LocalWriterError> {
    let mut options = OpenOptions::new();
    options.write(true);
    if create_new {
        options.create_new(true);
    } else {
        options.create(true).truncate(true);
    }
    let mut file = options.open(path).map_err(LocalWriterError::Io)?;
    file.write_all(bytes).map_err(LocalWriterError::Io)?;
    file.flush().map_err(LocalWriterError::Io)?;
    if fs::read(path).map_err(LocalWriterError::Io)? != bytes {
        return Err(LocalWriterError::VerificationFailed);
    }
    if fail_sync_after_verify {
        return Err(LocalWriterError::InjectedSyncFailure);
    }
    file.sync_all().map_err(LocalWriterError::Io)?;
    Ok(())
}

fn crc32c(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0x82f6_3b78
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn chunk_file_name(sequence: JournalSequence) -> String {
    format!("{:020}.chunk", sequence.value())
}

fn parse_chunk_file_name(name: &str) -> Option<u64> {
    let number = name.strip_suffix(".chunk")?;
    if number.len() != 20 || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    number.parse().ok()
}

fn encode_header(recording_id: RecordingId, profile: VirtualCaptureProfile) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(HEADER_MAGIC);
    push_u16(&mut bytes, FORMAT_VERSION);
    push_u64(&mut bytes, recording_id.value());
    push_u8(&mut bytes, profile.code());
    append_crc(&mut bytes);
    bytes
}

fn encode_chunk(recording_id: RecordingId, entry: &CanJournalEntry) -> Vec<u8> {
    let entry_bytes = encode_entry(entry);
    let mut bytes = Vec::new();
    bytes.extend_from_slice(CHUNK_MAGIC);
    push_u16(&mut bytes, FORMAT_VERSION);
    push_u64(&mut bytes, recording_id.value());
    push_u64(&mut bytes, entry.sequence().value());
    push_u32(
        &mut bytes,
        u32::try_from(entry_bytes.len()).expect("private entry encoding fits u32"),
    );
    bytes.extend_from_slice(&entry_bytes);
    append_crc(&mut bytes);
    bytes
}

fn encode_manifest(
    recording_id: RecordingId,
    profile: VirtualCaptureProfile,
    final_sequence: JournalSequence,
    fact_count: u64,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(MANIFEST_MAGIC);
    push_u16(&mut bytes, FORMAT_VERSION);
    push_u64(&mut bytes, recording_id.value());
    push_u8(&mut bytes, profile.code());
    push_u64(&mut bytes, final_sequence.value());
    push_u64(&mut bytes, fact_count);
    append_crc(&mut bytes);
    bytes
}

fn encode_finalization_pending(
    recording_id: RecordingId,
    profile: VirtualCaptureProfile,
    final_sequence: JournalSequence,
    fact_count: u64,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(FINALIZATION_PENDING_MAGIC);
    push_u16(&mut bytes, FORMAT_VERSION);
    push_u64(&mut bytes, recording_id.value());
    push_u8(&mut bytes, profile.code());
    push_u64(&mut bytes, final_sequence.value());
    push_u64(&mut bytes, fact_count);
    append_crc(&mut bytes);
    bytes
}

fn append_crc(bytes: &mut Vec<u8>) {
    push_u32(bytes, crc32c(bytes));
}

#[derive(Debug, Clone, Copy)]
struct HeaderMetadata {
    recording_id: RecordingId,
    profile: VirtualCaptureProfile,
}

#[derive(Debug, Clone)]
struct ChunkMetadata {
    sequence: u64,
    fact: RecordedCanJournalFact,
}

#[derive(Debug, Clone, Copy)]
struct ManifestMetadata {
    profile: VirtualCaptureProfile,
    final_sequence: Option<u64>,
    fact_count: u64,
}

fn parse_header(bytes: &[u8]) -> Result<HeaderMetadata, LocalRecoveryError> {
    let mut reader = ByteReader::new(bytes);
    if reader.take_exact(8) != Some(HEADER_MAGIC.as_slice()) || reader.u16() != Some(FORMAT_VERSION)
    {
        return Err(LocalRecoveryError::InvalidHeader);
    }
    let recording_id = reader.u64().ok_or(LocalRecoveryError::InvalidHeader)?;
    let profile =
        VirtualCaptureProfile::from_code(reader.u8().ok_or(LocalRecoveryError::InvalidHeader)?)?;
    if !reader.finish_with_valid_crc() {
        return Err(LocalRecoveryError::InvalidHeader);
    }
    Ok(HeaderMetadata {
        recording_id: RecordingId::new(recording_id),
        profile,
    })
}

fn parse_chunk(
    bytes: &[u8],
    recording_id: RecordingId,
) -> Result<ChunkMetadata, LocalRecoveryError> {
    let mut reader = ByteReader::new(bytes);
    if reader.take_exact(8) != Some(CHUNK_MAGIC.as_slice()) || reader.u16() != Some(FORMAT_VERSION)
    {
        return Err(LocalRecoveryError::InvalidHeader);
    }
    if reader.u64() != Some(recording_id.value()) {
        return Err(LocalRecoveryError::InvalidHeader);
    }
    let sequence = reader.u64().ok_or(LocalRecoveryError::InvalidHeader)?;
    let payload_length = reader.u32().ok_or(LocalRecoveryError::InvalidHeader)? as usize;
    let payload = reader
        .take_exact(payload_length)
        .ok_or(LocalRecoveryError::InvalidHeader)?;
    if payload.len() < 8
        || u64::from_le_bytes(
            payload[..8]
                .try_into()
                .expect("checked entry sequence width"),
        ) != sequence
        || !reader.finish_with_valid_crc()
    {
        return Err(LocalRecoveryError::InvalidHeader);
    }
    let entry = decode_entry(payload).map_err(|_| LocalRecoveryError::InvalidHeader)?;
    if entry.sequence != sequence {
        return Err(LocalRecoveryError::InvalidHeader);
    }
    let fact = entry.into_recorded_fact(recording_id)?;
    Ok(ChunkMetadata { sequence, fact })
}

fn parse_manifest(
    bytes: &[u8],
    recording_id: RecordingId,
) -> Result<ManifestMetadata, LocalRecoveryError> {
    let mut reader = ByteReader::new(bytes);
    if reader.take_exact(8) != Some(MANIFEST_MAGIC.as_slice())
        || reader.u16() != Some(FORMAT_VERSION)
    {
        return Err(LocalRecoveryError::InvalidHeader);
    }
    if reader.u64() != Some(recording_id.value()) {
        return Err(LocalRecoveryError::InvalidHeader);
    }
    let profile =
        VirtualCaptureProfile::from_code(reader.u8().ok_or(LocalRecoveryError::InvalidHeader)?)?;
    let final_sequence = reader.u64().ok_or(LocalRecoveryError::InvalidHeader)?;
    let fact_count = reader.u64().ok_or(LocalRecoveryError::InvalidHeader)?;
    if !reader.finish_with_valid_crc() {
        return Err(LocalRecoveryError::InvalidHeader);
    }
    Ok(ManifestMetadata {
        profile,
        final_sequence: Some(final_sequence),
        fact_count,
    })
}

fn encode_entry(entry: &CanJournalEntry) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_u64(&mut bytes, entry.sequence().value());
    push_u64(&mut bytes, entry.at().as_nanos());
    match entry.payload() {
        CanJournalPayload::RecordingStarted(value) => {
            push_u8(&mut bytes, 1);
            push_u64(&mut bytes, value.recording_id().value());
        }
        CanJournalPayload::RecordingBackpressureChanged(value) => {
            push_u8(&mut bytes, 2);
            push_u64(&mut bytes, value.recording_id().value());
            push_u8(&mut bytes, u8::from(value.is_backpressured()));
        }
        CanJournalPayload::RecordingWriteFailed(value) => {
            push_u8(&mut bytes, 3);
            push_u64(&mut bytes, value.recording_id().value());
            push_u8(
                &mut bytes,
                match value.failure() {
                    cansim_core::RecordingWriteFailure::SinkRejected => 1,
                    cansim_core::RecordingWriteFailure::SinkIndeterminate => 2,
                },
            );
        }
        CanJournalPayload::RecordingPersistenceGap(value) => {
            push_u8(&mut bytes, 4);
            push_u64(&mut bytes, value.recording_id().value());
            push_u64(&mut bytes, value.first_missing().value());
            push_u64(&mut bytes, value.last_missing().value());
        }
        CanJournalPayload::TransmitIntent(value) => {
            push_u8(&mut bytes, 5);
            push_u64(&mut bytes, value.tx_id().value());
            push_u64(&mut bytes, value.endpoint().value());
            encode_origin(&mut bytes, value.origin());
            encode_frame(&mut bytes, value.frame());
        }
        CanJournalPayload::TransmitAccepted(value) => {
            push_u8(&mut bytes, 6);
            push_u64(&mut bytes, value.tx_id().value());
            push_u64(&mut bytes, value.endpoint().value());
        }
        CanJournalPayload::TransmitRejected(value) => {
            push_u8(&mut bytes, 7);
            push_u64(&mut bytes, value.tx_id().value());
            push_u64(&mut bytes, value.endpoint().value());
            encode_reject_reason(&mut bytes, value.reason());
        }
        CanJournalPayload::TransmitCompleted(value) => {
            push_u8(&mut bytes, 8);
            push_u64(&mut bytes, value.tx_id().value());
            push_u64(&mut bytes, value.endpoint().value());
            push_u8(
                &mut bytes,
                match value.evidence() {
                    CanTxCompletionEvidence::VirtualBusDelivered => 1,
                },
            );
        }
        CanJournalPayload::FrameObserved(value) => {
            push_u8(&mut bytes, 9);
            push_u64(&mut bytes, value.endpoint().value());
            encode_frame(&mut bytes, value.frame());
            push_u8(
                &mut bytes,
                match value.capture_point() {
                    CanCapturePoint::VirtualBusMonitor => 1,
                    CanCapturePoint::AdapterBusCapture => 2,
                    CanCapturePoint::AdapterLocalTxEcho => 3,
                },
            );
            match value.provenance() {
                CanObservationProvenance::VirtualActor(actor) => {
                    push_u8(&mut bytes, 1);
                    push_u64(&mut bytes, actor.value());
                }
                CanObservationProvenance::Adapter(adapter) => {
                    push_u8(&mut bytes, 2);
                    push_u64(&mut bytes, adapter.value());
                }
            }
            match value.caused_by_tx() {
                Some(tx_id) => {
                    push_u8(&mut bytes, 1);
                    push_u64(&mut bytes, tx_id.value());
                }
                None => push_u8(&mut bytes, 0),
            }
        }
    }
    bytes
}

/// Adapter-private decoded representation used to verify that the on-disk
/// entry bytes retain canonical semantics without making a replay API.
#[derive(Debug, Clone, PartialEq, Eq)]
struct StoredEntry {
    sequence: u64,
    at_nanos: u64,
    payload: StoredPayload,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum StoredPayload {
    RecordingStarted {
        recording_id: u64,
    },
    Backpressure {
        recording_id: u64,
        backpressured: bool,
    },
    WriteFailed {
        recording_id: u64,
        failure: u8,
    },
    PersistenceGap {
        recording_id: u64,
        first: u64,
        last: u64,
    },
    Intent {
        tx_id: u64,
        endpoint: u64,
        origin: StoredOrigin,
        frame: StoredFrame,
    },
    Accepted {
        tx_id: u64,
        endpoint: u64,
    },
    Rejected {
        tx_id: u64,
        endpoint: u64,
        reason: u8,
        unsupported_form: Option<u8>,
    },
    Completed {
        tx_id: u64,
        endpoint: u64,
        evidence: u8,
    },
    Observed {
        endpoint: u64,
        frame: StoredFrame,
        capture_point: u8,
        provenance: StoredProvenance,
        caused_by_tx: Option<u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum StoredOrigin {
    VirtualActor(u64),
    LocalApplication,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum StoredProvenance {
    VirtualActor(u64),
    Adapter(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct StoredFrame {
    form: u8,
    identifier_format: u8,
    identifier: u32,
    dlc: u8,
    fd_flags: Option<(bool, u8)>,
    payload: Vec<u8>,
}

impl StoredEntry {
    fn into_recorded_fact(
        self,
        recording_id: RecordingId,
    ) -> Result<RecordedCanJournalFact, LocalRecoveryError> {
        let sequence = JournalSequence::from_recorded(self.sequence)
            .ok_or(LocalRecoveryError::InvalidHeader)?;
        let health_recording_id = match &self.payload {
            StoredPayload::RecordingStarted { recording_id }
            | StoredPayload::Backpressure { recording_id, .. }
            | StoredPayload::WriteFailed { recording_id, .. }
            | StoredPayload::PersistenceGap { recording_id, .. } => Some(*recording_id),
            _ => None,
        };
        if health_recording_id.is_some_and(|id| id != recording_id.value()) {
            return Err(LocalRecoveryError::RecordingIdentityMismatch);
        }
        let payload = match self.payload {
            StoredPayload::RecordingStarted { recording_id: id } if id == recording_id.value() => {
                CanJournalPayload::RecordingStarted(RecordingStarted::new(recording_id))
            }
            StoredPayload::Backpressure {
                recording_id: id,
                backpressured,
            } if id == recording_id.value() => CanJournalPayload::RecordingBackpressureChanged(
                RecordingBackpressureChanged::new(recording_id, backpressured),
            ),
            StoredPayload::WriteFailed {
                recording_id: id,
                failure,
            } if id == recording_id.value() => {
                let failure = match failure {
                    1 => RecordingWriteFailure::SinkRejected,
                    2 => RecordingWriteFailure::SinkIndeterminate,
                    _ => return Err(LocalRecoveryError::InvalidHeader),
                };
                CanJournalPayload::RecordingWriteFailed(RecordingWriteFailed::new(
                    recording_id,
                    failure,
                ))
            }
            StoredPayload::PersistenceGap {
                recording_id: id,
                first,
                last,
            } if id == recording_id.value() => {
                let first = JournalSequence::from_recorded(first)
                    .ok_or(LocalRecoveryError::InvalidHeader)?;
                let last = JournalSequence::from_recorded(last)
                    .ok_or(LocalRecoveryError::InvalidHeader)?;
                if first > last {
                    return Err(LocalRecoveryError::InvalidHeader);
                }
                CanJournalPayload::RecordingPersistenceGap(RecordingPersistenceGap::new(
                    recording_id,
                    first,
                    last,
                ))
            }
            StoredPayload::Intent {
                tx_id: id,
                endpoint,
                origin,
                frame,
            } => CanJournalPayload::TransmitIntent(CanTransmitIntent::new(
                tx_id(id)?,
                CanEndpointId::new(endpoint),
                origin.into_origin()?,
                frame.into_frame()?,
            )),
            StoredPayload::Accepted {
                tx_id: id,
                endpoint,
            } => CanJournalPayload::TransmitAccepted(CanTxAccepted::new(
                tx_id(id)?,
                CanEndpointId::new(endpoint),
            )),
            StoredPayload::Rejected {
                tx_id: id,
                endpoint,
                reason,
                unsupported_form,
            } => {
                let reason = match (reason, unsupported_form) {
                    (1, None) => CanTxRejectReason::UnknownEndpoint,
                    (2, None) => CanTxRejectReason::EndpointUnavailable,
                    (3, Some(form)) => CanTxRejectReason::UnsupportedFrameForm {
                        form: decode_frame_form(form)?,
                    },
                    _ => return Err(LocalRecoveryError::InvalidHeader),
                };
                CanJournalPayload::TransmitRejected(CanTxRejected::new(
                    tx_id(id)?,
                    CanEndpointId::new(endpoint),
                    reason,
                ))
            }
            StoredPayload::Completed {
                tx_id: id,
                endpoint,
                evidence: 1,
            } => CanJournalPayload::TransmitCompleted(CanTxCompleted::new(
                tx_id(id)?,
                CanEndpointId::new(endpoint),
                CanTxCompletionEvidence::VirtualBusDelivered,
            )),
            StoredPayload::Observed {
                endpoint,
                frame,
                capture_point,
                provenance,
                caused_by_tx,
            } => {
                let capture_point = match capture_point {
                    1 => CanCapturePoint::VirtualBusMonitor,
                    2 => CanCapturePoint::AdapterBusCapture,
                    3 => CanCapturePoint::AdapterLocalTxEcho,
                    _ => return Err(LocalRecoveryError::InvalidHeader),
                };
                let caused_by_tx = caused_by_tx.map(tx_id).transpose()?;
                CanJournalPayload::FrameObserved(cansim_core::CanFrameObserved::new(
                    CanEndpointId::new(endpoint),
                    frame.into_frame()?,
                    capture_point,
                    provenance.into_provenance()?,
                    caused_by_tx,
                ))
            }
            _ => return Err(LocalRecoveryError::InvalidHeader),
        };
        Ok(RecordedCanJournalFact::from_validated_storage(
            sequence,
            cansim_core::VirtualInstant::from_nanos(self.at_nanos),
            payload,
        ))
    }

    #[cfg(test)]
    fn from_entry(entry: &CanJournalEntry) -> Self {
        let payload = match entry.payload() {
            CanJournalPayload::RecordingStarted(value) => {
                Self::started(value.recording_id().value())
            }
            CanJournalPayload::RecordingBackpressureChanged(value) => StoredPayload::Backpressure {
                recording_id: value.recording_id().value(),
                backpressured: value.is_backpressured(),
            },
            CanJournalPayload::RecordingWriteFailed(value) => StoredPayload::WriteFailed {
                recording_id: value.recording_id().value(),
                failure: match value.failure() {
                    cansim_core::RecordingWriteFailure::SinkRejected => 1,
                    cansim_core::RecordingWriteFailure::SinkIndeterminate => 2,
                },
            },
            CanJournalPayload::RecordingPersistenceGap(value) => StoredPayload::PersistenceGap {
                recording_id: value.recording_id().value(),
                first: value.first_missing().value(),
                last: value.last_missing().value(),
            },
            CanJournalPayload::TransmitIntent(value) => StoredPayload::Intent {
                tx_id: value.tx_id().value(),
                endpoint: value.endpoint().value(),
                origin: StoredOrigin::from_origin(value.origin()),
                frame: StoredFrame::from_frame(value.frame()),
            },
            CanJournalPayload::TransmitAccepted(value) => StoredPayload::Accepted {
                tx_id: value.tx_id().value(),
                endpoint: value.endpoint().value(),
            },
            CanJournalPayload::TransmitRejected(value) => {
                let (reason, unsupported_form) = match value.reason() {
                    CanTxRejectReason::UnknownEndpoint => (1, None),
                    CanTxRejectReason::EndpointUnavailable => (2, None),
                    CanTxRejectReason::UnsupportedFrameForm { form } => {
                        (3, Some(frame_form_code(form)))
                    }
                };
                StoredPayload::Rejected {
                    tx_id: value.tx_id().value(),
                    endpoint: value.endpoint().value(),
                    reason,
                    unsupported_form,
                }
            }
            CanJournalPayload::TransmitCompleted(value) => StoredPayload::Completed {
                tx_id: value.tx_id().value(),
                endpoint: value.endpoint().value(),
                evidence: match value.evidence() {
                    CanTxCompletionEvidence::VirtualBusDelivered => 1,
                },
            },
            CanJournalPayload::FrameObserved(value) => StoredPayload::Observed {
                endpoint: value.endpoint().value(),
                frame: StoredFrame::from_frame(value.frame()),
                capture_point: match value.capture_point() {
                    CanCapturePoint::VirtualBusMonitor => 1,
                    CanCapturePoint::AdapterBusCapture => 2,
                    CanCapturePoint::AdapterLocalTxEcho => 3,
                },
                provenance: StoredProvenance::from_provenance(value.provenance()),
                caused_by_tx: value.caused_by_tx().map(|tx_id| tx_id.value()),
            },
        };
        Self {
            sequence: entry.sequence().value(),
            at_nanos: entry.at().as_nanos(),
            payload,
        }
    }

    #[cfg(test)]
    const fn started(recording_id: u64) -> StoredPayload {
        StoredPayload::RecordingStarted { recording_id }
    }
}

impl StoredOrigin {
    fn into_origin(self) -> Result<CanTransmitOrigin, LocalRecoveryError> {
        match self {
            Self::VirtualActor(id) => Ok(CanTransmitOrigin::VirtualActor(VirtualActorId::new(id))),
            Self::LocalApplication => Ok(CanTransmitOrigin::LocalApplication),
        }
    }
    #[cfg(test)]
    fn from_origin(origin: CanTransmitOrigin) -> Self {
        match origin {
            CanTransmitOrigin::VirtualActor(actor) => Self::VirtualActor(actor.value()),
            CanTransmitOrigin::LocalApplication => Self::LocalApplication,
        }
    }
}

impl StoredProvenance {
    fn into_provenance(self) -> Result<CanObservationProvenance, LocalRecoveryError> {
        match self {
            Self::VirtualActor(id) => Ok(CanObservationProvenance::VirtualActor(
                VirtualActorId::new(id),
            )),
            Self::Adapter(id) => Ok(CanObservationProvenance::Adapter(AdapterId::new(id))),
        }
    }
    #[cfg(test)]
    fn from_provenance(provenance: CanObservationProvenance) -> Self {
        match provenance {
            CanObservationProvenance::VirtualActor(actor) => Self::VirtualActor(actor.value()),
            CanObservationProvenance::Adapter(adapter) => Self::Adapter(adapter.value()),
        }
    }
}

impl StoredFrame {
    fn into_frame(self) -> Result<CanFrame, LocalRecoveryError> {
        let identifier = match self.identifier_format {
            1 => CanIdentifier::standard(self.identifier),
            2 => CanIdentifier::extended(self.identifier),
            _ => return Err(LocalRecoveryError::InvalidHeader),
        }
        .map_err(|_| LocalRecoveryError::InvalidHeader)?;
        match (self.form, self.fd_flags) {
            (1, None) => CanFrame::classic_data(identifier, &self.payload),
            (2, None) => Ok(CanFrame::classic_remote(
                identifier,
                ClassicDlc::new(self.dlc).map_err(|_| LocalRecoveryError::InvalidHeader)?,
            )),
            (3, Some((brs, esi))) => {
                let esi = match esi {
                    1 => ErrorStateIndicator::ErrorActive,
                    2 => ErrorStateIndicator::ErrorPassive,
                    _ => return Err(LocalRecoveryError::InvalidHeader),
                };
                CanFrame::fd_data(identifier, &self.payload, CanFdFlags::new(brs, esi))
            }
            _ => return Err(LocalRecoveryError::InvalidHeader),
        }
        .map_err(|_| LocalRecoveryError::InvalidHeader)
    }
    #[cfg(test)]
    fn from_frame(frame: &CanFrame) -> Self {
        Self {
            form: frame_form_code(frame.form()),
            identifier_format: match frame.identifier().format() {
                cansim_core::CanIdentifierFormat::Standard => 1,
                cansim_core::CanIdentifierFormat::Extended => 2,
            },
            identifier: frame.identifier().raw(),
            dlc: frame.data_length_code(),
            fd_flags: frame.fd_flags().map(|flags| {
                (
                    flags.bit_rate_switch(),
                    match flags.error_state_indicator() {
                        cansim_core::ErrorStateIndicator::ErrorActive => 1,
                        cansim_core::ErrorStateIndicator::ErrorPassive => 2,
                    },
                )
            }),
            payload: frame.payload().unwrap_or(&[]).to_vec(),
        }
    }
}

fn tx_id(value: u64) -> Result<CanTxId, LocalRecoveryError> {
    if value == 0 {
        Err(LocalRecoveryError::InvalidHeader)
    } else {
        Ok(CanTxId::new(value))
    }
}

fn decode_frame_form(value: u8) -> Result<CanFrameForm, LocalRecoveryError> {
    match value {
        1 => Ok(CanFrameForm::ClassicData),
        2 => Ok(CanFrameForm::ClassicRemote),
        3 => Ok(CanFrameForm::FdData),
        _ => Err(LocalRecoveryError::InvalidHeader),
    }
}

fn decode_entry(bytes: &[u8]) -> Result<StoredEntry, ()> {
    let mut reader = ByteReader::new(bytes);
    let sequence = reader.u64().ok_or(())?;
    let at_nanos = reader.u64().ok_or(())?;
    let payload = match reader.u8().ok_or(())? {
        1 => StoredPayload::RecordingStarted {
            recording_id: reader.u64().ok_or(())?,
        },
        2 => StoredPayload::Backpressure {
            recording_id: reader.u64().ok_or(())?,
            backpressured: read_bool(&mut reader)?,
        },
        3 => StoredPayload::WriteFailed {
            recording_id: reader.u64().ok_or(())?,
            failure: read_enum(&mut reader, &[1, 2])?,
        },
        4 => StoredPayload::PersistenceGap {
            recording_id: reader.u64().ok_or(())?,
            first: reader.u64().ok_or(())?,
            last: reader.u64().ok_or(())?,
        },
        5 => StoredPayload::Intent {
            tx_id: reader.u64().ok_or(())?,
            endpoint: reader.u64().ok_or(())?,
            origin: decode_origin(&mut reader)?,
            frame: decode_frame(&mut reader)?,
        },
        6 => StoredPayload::Accepted {
            tx_id: reader.u64().ok_or(())?,
            endpoint: reader.u64().ok_or(())?,
        },
        7 => {
            let tx_id = reader.u64().ok_or(())?;
            let endpoint = reader.u64().ok_or(())?;
            let reason = read_enum(&mut reader, &[1, 2, 3])?;
            let unsupported_form = if reason == 3 {
                Some(read_enum(&mut reader, &[1, 2, 3])?)
            } else {
                None
            };
            StoredPayload::Rejected {
                tx_id,
                endpoint,
                reason,
                unsupported_form,
            }
        }
        8 => StoredPayload::Completed {
            tx_id: reader.u64().ok_or(())?,
            endpoint: reader.u64().ok_or(())?,
            evidence: read_enum(&mut reader, &[1])?,
        },
        9 => {
            let endpoint = reader.u64().ok_or(())?;
            let frame = decode_frame(&mut reader)?;
            let capture_point = read_enum(&mut reader, &[1, 2, 3])?;
            let provenance = decode_provenance(&mut reader)?;
            let caused_by_tx = match reader.u8().ok_or(())? {
                0 => None,
                1 => Some(reader.u64().ok_or(())?),
                _ => return Err(()),
            };
            StoredPayload::Observed {
                endpoint,
                frame,
                capture_point,
                provenance,
                caused_by_tx,
            }
        }
        _ => return Err(()),
    };
    if !reader.at_end() {
        return Err(());
    }
    Ok(StoredEntry {
        sequence,
        at_nanos,
        payload,
    })
}

fn decode_origin(reader: &mut ByteReader<'_>) -> Result<StoredOrigin, ()> {
    match reader.u8().ok_or(())? {
        1 => Ok(StoredOrigin::VirtualActor(reader.u64().ok_or(())?)),
        2 => Ok(StoredOrigin::LocalApplication),
        _ => Err(()),
    }
}

fn decode_provenance(reader: &mut ByteReader<'_>) -> Result<StoredProvenance, ()> {
    match reader.u8().ok_or(())? {
        1 => Ok(StoredProvenance::VirtualActor(reader.u64().ok_or(())?)),
        2 => Ok(StoredProvenance::Adapter(reader.u64().ok_or(())?)),
        _ => Err(()),
    }
}

fn decode_frame(reader: &mut ByteReader<'_>) -> Result<StoredFrame, ()> {
    let form = read_enum(reader, &[1, 2, 3])?;
    let identifier_format = read_enum(reader, &[1, 2])?;
    let identifier = reader.u32().ok_or(())?;
    let dlc = reader.u8().ok_or(())?;
    let fd_flags = match reader.u8().ok_or(())? {
        0 => None,
        1 => Some((read_bool(reader)?, read_enum(reader, &[1, 2])?)),
        _ => return Err(()),
    };
    let payload_length = reader.u8().ok_or(())? as usize;
    let payload = reader.take_exact(payload_length).ok_or(())?.to_vec();
    let valid = match form {
        1 => fd_flags.is_none() && payload.len() <= 8 && dlc == payload.len() as u8,
        2 => fd_flags.is_none() && payload.is_empty() && dlc <= 8,
        3 => fd_flags.is_some() && fd_payload_length(dlc) == Some(payload.len()),
        _ => false,
    };
    if !valid {
        return Err(());
    }
    Ok(StoredFrame {
        form,
        identifier_format,
        identifier,
        dlc,
        fd_flags,
        payload,
    })
}

fn fd_payload_length(dlc: u8) -> Option<usize> {
    match dlc {
        0..=8 => Some(dlc as usize),
        9 => Some(12),
        10 => Some(16),
        11 => Some(20),
        12 => Some(24),
        13 => Some(32),
        14 => Some(48),
        15 => Some(64),
        _ => None,
    }
}

fn read_bool(reader: &mut ByteReader<'_>) -> Result<bool, ()> {
    match reader.u8().ok_or(())? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(()),
    }
}

fn read_enum(reader: &mut ByteReader<'_>, allowed: &[u8]) -> Result<u8, ()> {
    let value = reader.u8().ok_or(())?;
    if allowed.contains(&value) {
        Ok(value)
    } else {
        Err(())
    }
}

fn encode_origin(bytes: &mut Vec<u8>, origin: CanTransmitOrigin) {
    match origin {
        CanTransmitOrigin::VirtualActor(actor) => {
            push_u8(bytes, 1);
            push_u64(bytes, actor.value());
        }
        CanTransmitOrigin::LocalApplication => push_u8(bytes, 2),
    }
}

fn encode_reject_reason(bytes: &mut Vec<u8>, reason: CanTxRejectReason) {
    match reason {
        CanTxRejectReason::UnknownEndpoint => push_u8(bytes, 1),
        CanTxRejectReason::EndpointUnavailable => push_u8(bytes, 2),
        CanTxRejectReason::UnsupportedFrameForm { form } => {
            push_u8(bytes, 3);
            push_u8(bytes, frame_form_code(form));
        }
    }
}

fn encode_frame(bytes: &mut Vec<u8>, frame: &CanFrame) {
    push_u8(bytes, frame_form_code(frame.form()));
    push_u8(
        bytes,
        match frame.identifier().format() {
            cansim_core::CanIdentifierFormat::Standard => 1,
            cansim_core::CanIdentifierFormat::Extended => 2,
        },
    );
    push_u32(bytes, frame.identifier().raw());
    push_u8(bytes, frame.data_length_code());
    match frame.fd_flags() {
        Some(flags) => {
            push_u8(bytes, 1);
            push_u8(bytes, u8::from(flags.bit_rate_switch()));
            push_u8(
                bytes,
                match flags.error_state_indicator() {
                    cansim_core::ErrorStateIndicator::ErrorActive => 1,
                    cansim_core::ErrorStateIndicator::ErrorPassive => 2,
                },
            );
        }
        None => push_u8(bytes, 0),
    }
    let payload = frame.payload().unwrap_or(&[]);
    push_u8(
        bytes,
        u8::try_from(payload.len()).expect("CAN payload length fits u8"),
    );
    bytes.extend_from_slice(payload);
}

const fn frame_form_code(form: CanFrameForm) -> u8 {
    match form {
        CanFrameForm::ClassicData => 1,
        CanFrameForm::ClassicRemote => 2,
        CanFrameForm::FdData => 3,
    }
}

fn push_u8(bytes: &mut Vec<u8>, value: u8) {
    bytes.push(value);
}
fn push_u16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_le_bytes());
}
fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}
fn push_u64(bytes: &mut Vec<u8>, value: u64) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

struct ByteReader<'a> {
    bytes: &'a [u8],
    cursor: usize,
}
impl<'a> ByteReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, cursor: 0 }
    }
    fn take_exact(&mut self, count: usize) -> Option<&'a [u8]> {
        let end = self.cursor.checked_add(count)?;
        let part = self.bytes.get(self.cursor..end)?;
        self.cursor = end;
        Some(part)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take_exact(1).map(|bytes| bytes[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take_exact(2)
            .map(|bytes| u16::from_le_bytes(bytes.try_into().expect("exact width")))
    }
    fn u32(&mut self) -> Option<u32> {
        self.take_exact(4)
            .map(|bytes| u32::from_le_bytes(bytes.try_into().expect("exact width")))
    }
    fn u64(&mut self) -> Option<u64> {
        self.take_exact(8)
            .map(|bytes| u64::from_le_bytes(bytes.try_into().expect("exact width")))
    }
    fn finish_with_valid_crc(&self) -> bool {
        if self.cursor.checked_add(4) != Some(self.bytes.len()) {
            return false;
        }
        let expected = u32::from_le_bytes(self.bytes[self.cursor..].try_into().expect("crc width"));
        crc32c(&self.bytes[..self.cursor]) == expected
    }
    fn at_end(&self) -> bool {
        self.cursor == self.bytes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_core::{CanEndpointId, CanFdFlags, CanIdentifier, ErrorStateIndicator};

    const ENDPOINT: CanEndpointId = CanEndpointId::new(1);
    const SENDER: VirtualActorId = VirtualActorId::new(1);

    fn unique_directory(label: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time available for isolated test directory")
            .as_nanos();
        std::env::temp_dir().join(format!("cansim-recording-local-{label}-{nonce}"))
    }

    fn session() -> VirtualCanSession {
        let mut session = VirtualCanSession::new();
        session.add_bus(ENDPOINT).unwrap();
        session
    }

    fn classic() -> CanFrame {
        CanFrame::classic_data(CanIdentifier::standard(0x321).unwrap(), &[1, 2, 3]).unwrap()
    }

    fn fd() -> CanFrame {
        CanFrame::fd_data(
            CanIdentifier::extended(0x18ff_50aa).unwrap(),
            &[0x55; 12],
            CanFdFlags::new(true, ErrorStateIndicator::ErrorActive),
        )
        .unwrap()
    }

    fn recording(session: &mut VirtualCanSession, directory: PathBuf) -> LocalVirtualRecording {
        LocalVirtualRecording::create(
            session,
            directory,
            RecordingId::new(42),
            VirtualCaptureProfile::ClassicAndCanFd,
            VirtualRecordingCapacity::new(32, 4096).unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn persisted_fixture_profile_is_distinct_and_part_of_reader_snapshot_identity() {
        let target = unique_directory("target-profile");
        let generic = unique_directory("generic-profile");
        for (directory, profile) in [
            (&target, VirtualCaptureProfile::MotorTargetV1),
            (&generic, VirtualCaptureProfile::ClassicAndCanFd),
        ] {
            let mut source = session();
            let mut recorder = LocalVirtualRecording::create(
                &mut source,
                directory,
                RecordingId::new(42),
                profile,
                VirtualRecordingCapacity::new(32, 4096).unwrap(),
            )
            .unwrap();
            recorder.drain(&mut source).unwrap();
            recorder.finalize(&mut source).unwrap();
            assert_eq!(
                LocalRecordingReader::open(directory).unwrap().profile(),
                profile
            );
        }
        let reader = LocalRecordingReader::open(&target).unwrap();
        // Valid header/manifest with equal IDs/counts but another profile must
        // invalidate an already opened reader, not silently select a new codec.
        fs::copy(generic.join(HEADER_NAME), target.join(HEADER_NAME)).unwrap();
        fs::copy(generic.join(MANIFEST_NAME), target.join(MANIFEST_NAME)).unwrap();
        assert!(matches!(
            reader.page_from(1, 1),
            Err(LocalRecordingReadError::ArtifactChanged)
        ));
        fs::remove_dir_all(target).unwrap();
        fs::remove_dir_all(generic).unwrap();
    }

    fn finalized_recording(directory: PathBuf) -> Vec<RecordedCanJournalFact> {
        let mut session = session();
        let mut recorder = recording(&mut session, directory);
        recorder.drain(&mut session).unwrap();
        recorder
            .transmit(&mut session, ENDPOINT, SENDER, classic())
            .unwrap();
        recorder.drain(&mut session).unwrap();
        recorder
            .transmit(&mut session, ENDPOINT, SENDER, fd())
            .unwrap();
        recorder.drain(&mut session).unwrap();
        recorder.finalize(&mut session).unwrap();
        session
            .journal()
            .entries()
            .iter()
            .map(|entry| {
                RecordedCanJournalFact::from_validated_storage(
                    entry.sequence(),
                    entry.at(),
                    entry.payload().clone(),
                )
            })
            .collect()
    }

    #[test]
    fn released_synced_history_finalizes_and_reopens_original_typed_facts() {
        let directory = unique_directory("released-history");
        let mut source = session();
        let mut recorder = recording(&mut source, directory.clone());
        let mut expected = Vec::new();
        for cycle in 0..20 {
            if cycle > 0 {
                source
                    .advance_to(cansim_core::VirtualInstant::from_nanos(cycle * 1_000_000))
                    .unwrap();
                recorder
                    .transmit(
                        &mut source,
                        ENDPOINT,
                        SENDER,
                        if cycle % 2 == 0 { fd() } else { classic() },
                    )
                    .unwrap();
            }
            expected.extend(source.journal().entries().iter().map(|entry| {
                RecordedCanJournalFact::from_validated_storage(
                    entry.sequence(),
                    entry.at(),
                    entry.payload().clone(),
                )
            }));
            let count = source.journal().entries().len();
            assert_eq!(recorder.drain_and_release(&mut source).unwrap(), count);
            assert!(source.journal().entries().is_empty());
            assert_eq!(source.journal().appended_count(), expected.len() as u64);
        }
        recorder.finalize(&mut source).unwrap();
        let reader = LocalRecordingReader::open(&directory).unwrap();
        assert_eq!(
            reader.disposition(),
            LocalRecordingDisposition::Finalized {
                final_sequence: expected.len() as u64,
                fact_count: expected.len() as u64
            }
        );
        assert_eq!(reader.page_from(1, 256).unwrap().facts(), expected);
        // A released live Vec cannot hide corruption from the independent reader.
        fs::remove_file(
            directory
                .join(CHUNKS_DIRECTORY)
                .join(format!("{:020}.chunk", 6)),
        )
        .unwrap();
        assert!(matches!(
            recover(&directory).unwrap(),
            LocalRecordingRecovery::RecoverableUncleanPrefix { fact_count: 5, .. }
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn drain_and_release_failure_preserves_pending_history_and_unclean_prefix() {
        for uncertain in [false, true] {
            let directory = unique_directory("release-failure");
            let mut source = session();
            let mut recorder = recording(&mut source, directory.clone());
            recorder.drain_and_release(&mut source).unwrap();
            recorder
                .transmit(&mut source, ENDPOINT, SENDER, fd())
                .unwrap();
            let before = source.journal().entries().to_vec();
            if uncertain {
                // A create-new collision exercises the actual writer failure path.
                fs::write(
                    directory
                        .join(CHUNKS_DIRECTORY)
                        .join(format!("{:020}.chunk", 2)),
                    b"interrupted",
                )
                .unwrap();
            } else {
                recorder.reject_next_append_for_test();
            }
            assert!(recorder.drain_and_release(&mut source).is_err());
            assert_eq!(&source.journal().entries()[..before.len()], before);
            assert_eq!(source.journal().released_count(), 1);
            assert!(recorder.finalize(&mut source).is_err());
            assert!(!directory.join(MANIFEST_NAME).exists());
            assert!(matches!(
                recover(&directory).unwrap(),
                LocalRecordingRecovery::RecoverableUncleanPrefix { fact_count: 1, .. }
            ));
            fs::remove_dir_all(directory).unwrap();
        }
    }

    #[test]
    fn released_recording_refuses_unmanaged_tail_and_post_finalize_release() {
        let directory = unique_directory("release-unmanaged");
        let mut source = session();
        let mut recorder = recording(&mut source, directory.clone());
        recorder.drain_and_release(&mut source).unwrap();
        source.transmit(ENDPOINT, SENDER, classic()).unwrap();
        assert!(recorder.drain_and_release(&mut source).is_err());
        assert_eq!(source.journal().entries().len(), 4);
        assert!(recorder.finalize(&mut source).is_err());
        fs::remove_dir_all(directory).unwrap();

        let directory = unique_directory("release-finalized");
        let mut source = session();
        let mut recorder = recording(&mut source, directory.clone());
        recorder.drain_and_release(&mut source).unwrap();
        recorder.finalize(&mut source).unwrap();
        assert!(matches!(
            recorder.drain_and_release(&mut source),
            Err(LocalRecordingError::Finalized)
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reader_pages_finalized_typed_facts_in_exact_journal_order() {
        let directory = unique_directory("reader-pages");
        let expected = finalized_recording(directory.clone());
        let reader = LocalRecordingReader::open(directory.clone()).unwrap();
        assert!(matches!(
            reader.disposition(),
            LocalRecordingDisposition::Finalized { .. }
        ));
        let first = reader.page_from(1, 2).unwrap();
        assert_eq!(first.facts(), &expected[..2]);
        assert_eq!(first.next_sequence(), Some(3));
        let second = reader
            .page_from(first.next_sequence().unwrap(), 256)
            .unwrap();
        assert_eq!(second.facts(), &expected[2..]);
        assert!(!second.has_more());
        assert_eq!(second.next_sequence(), None);
        let payloads: Vec<_> = expected.iter().map(|fact| fact.payload()).collect();
        assert!(payloads.iter().any(|payload| matches!(payload, CanJournalPayload::RecordingStarted(value) if value.recording_id() == RecordingId::new(42))));
        assert!(payloads.iter().any(|payload| matches!(payload, CanJournalPayload::FrameObserved(value) if value.frame().form() == CanFrameForm::FdData && value.frame().identifier().is_extended())));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reader_rejects_bad_limits_stale_artifacts_and_out_of_horizon_requests() {
        let directory = unique_directory("reader-near-miss");
        let expected = finalized_recording(directory.clone());
        let reader = LocalRecordingReader::open(directory.clone()).unwrap();
        assert!(matches!(
            reader.page_from(1, 0),
            Err(LocalRecordingReadError::InvalidLimit)
        ));
        assert!(matches!(
            reader.page_from(1, 257),
            Err(LocalRecordingReadError::InvalidLimit)
        ));
        assert!(matches!(
            reader.page_from(expected.len() as u64 + 2, 1),
            Err(LocalRecordingReadError::SequenceOutsideSnapshot)
        ));
        let chunk = directory
            .join(CHUNKS_DIRECTORY)
            .join(chunk_file_name(JournalSequence::from_recorded(1).unwrap()));
        let mut bytes = fs::read(&chunk).unwrap();
        bytes[0] ^= 0xff;
        fs::write(chunk, bytes).unwrap();
        assert!(matches!(
            reader.page_from(1, 1),
            Err(LocalRecordingReadError::ArtifactChanged)
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reader_rejects_a_recording_health_fact_with_another_header_identity() {
        let directory = unique_directory("reader-health-identity");
        finalized_recording(directory.clone());
        let chunk = directory
            .join(CHUNKS_DIRECTORY)
            .join(chunk_file_name(JournalSequence::from_recorded(1).unwrap()));
        let mut bytes = fs::read(&chunk).unwrap();
        // Fixed v1 chunk header (30 bytes) + entry sequence/time/tag (17 bytes).
        bytes[47..55].copy_from_slice(&43_u64.to_le_bytes());
        let checksum_start = bytes.len() - 4;
        let checksum = crc32c(&bytes[..checksum_start]).to_le_bytes();
        bytes[checksum_start..].copy_from_slice(&checksum);
        fs::write(chunk, bytes).unwrap();
        assert!(matches!(
            LocalRecordingReader::open(directory.clone()),
            Err(LocalRecordingReadError::Recovery(
                LocalRecoveryError::RecordingIdentityMismatch
            ))
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reader_exposes_only_the_verified_unclean_prefix_without_synthesizing_a_gap() {
        let directory = unique_directory("reader-unclean-prefix");
        let mut session = session();
        let mut recorder = recording(&mut session, directory.clone());
        recorder.drain(&mut session).unwrap();
        recorder
            .transmit(&mut session, ENDPOINT, SENDER, classic())
            .unwrap();
        recorder.drain(&mut session).unwrap();
        let expected: Vec<_> = session
            .journal()
            .entries()
            .iter()
            .map(|entry| {
                RecordedCanJournalFact::from_validated_storage(
                    entry.sequence(),
                    entry.at(),
                    entry.payload().clone(),
                )
            })
            .collect();
        drop(recorder);

        let reader = LocalRecordingReader::open(directory.clone()).unwrap();
        assert!(matches!(
            reader.disposition(),
            LocalRecordingDisposition::RecoverableUncleanPrefix { .. }
        ));
        let page = reader.page_from(1, 256).unwrap();
        assert_eq!(page.facts(), expected);
        assert!(!page.facts().iter().any(|fact| matches!(
            fact.payload(),
            CanJournalPayload::RecordingPersistenceGap(_)
        )));
        assert!(matches!(
            reader.page_from(expected.len() as u64 + 2, 1),
            Err(LocalRecordingReadError::SequenceOutsideSnapshot)
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reader_preserves_every_persisted_recording_health_fact_in_order() {
        let directory = unique_directory("reader-all-health-facts");
        let recording_id = RecordingId::new(77);
        fs::create_dir(&directory).unwrap();
        fs::create_dir(directory.join(CHUNKS_DIRECTORY)).unwrap();
        fs::write(
            directory.join(HEADER_NAME),
            encode_header(recording_id, VirtualCaptureProfile::ClassicAndCanFd),
        )
        .unwrap();

        let id_bytes = recording_id.value().to_le_bytes();
        let gap_first = 2_u64.to_le_bytes();
        let gap_last = 3_u64.to_le_bytes();
        let facts = [
            health_entry(1, 10, 1, &[&id_bytes]),
            health_entry(2, 20, 2, &[&id_bytes, &[true as u8]]),
            health_entry(3, 30, 3, &[&id_bytes, &[1]]),
            health_entry(4, 40, 4, &[&id_bytes, &gap_first, &gap_last]),
        ];
        for (sequence, entry) in facts.into_iter().enumerate() {
            write_test_chunk(&directory, recording_id, (sequence + 1) as u64, &entry);
        }
        fs::write(
            directory.join(MANIFEST_NAME),
            encode_manifest(
                recording_id,
                VirtualCaptureProfile::ClassicAndCanFd,
                JournalSequence::from_recorded(4).unwrap(),
                4,
            ),
        )
        .unwrap();

        let page = LocalRecordingReader::open(directory.clone())
            .unwrap()
            .page_from(1, 256)
            .unwrap();
        assert_eq!(page.facts().len(), 4);
        assert!(matches!(
            page.facts()[0].payload(),
            CanJournalPayload::RecordingStarted(value) if value.recording_id() == recording_id
        ));
        assert!(matches!(
            page.facts()[1].payload(),
            CanJournalPayload::RecordingBackpressureChanged(value)
                if value.recording_id() == recording_id && value.is_backpressured()
        ));
        assert!(matches!(
            page.facts()[2].payload(),
            CanJournalPayload::RecordingWriteFailed(value)
                if value.recording_id() == recording_id && value.failure() == RecordingWriteFailure::SinkRejected
        ));
        assert!(matches!(
            page.facts()[3].payload(),
            CanJournalPayload::RecordingPersistenceGap(value)
                if value.recording_id() == recording_id
                    && value.first_missing().value() == 2
                    && value.last_missing().value() == 3
        ));
        assert!(!page.has_more());
        assert_eq!(
            page.facts()
                .iter()
                .filter(|fact| matches!(
                    fact.payload(),
                    CanJournalPayload::RecordingPersistenceGap(_)
                ))
                .count(),
            1
        );
        fs::remove_dir_all(directory).unwrap();
    }

    fn health_entry(sequence: u64, at_nanos: u64, tag: u8, fields: &[&[u8]]) -> Vec<u8> {
        let mut bytes = Vec::new();
        push_u64(&mut bytes, sequence);
        push_u64(&mut bytes, at_nanos);
        push_u8(&mut bytes, tag);
        for field in fields {
            bytes.extend_from_slice(field);
        }
        bytes
    }

    fn write_test_chunk(directory: &Path, recording_id: RecordingId, sequence: u64, entry: &[u8]) {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(CHUNK_MAGIC);
        push_u16(&mut bytes, FORMAT_VERSION);
        push_u64(&mut bytes, recording_id.value());
        push_u64(&mut bytes, sequence);
        push_u32(&mut bytes, u32::try_from(entry.len()).unwrap());
        bytes.extend_from_slice(entry);
        append_crc(&mut bytes);
        fs::write(
            directory.join(CHUNKS_DIRECTORY).join(chunk_file_name(
                JournalSequence::from_recorded(sequence).unwrap(),
            )),
            bytes,
        )
        .unwrap();
    }

    #[test]
    fn managed_classic_fd_and_health_facts_round_trip_as_private_semantic_entries() {
        let directory = unique_directory("semantic");
        let mut session = session();
        let mut recorder = LocalVirtualRecording::create(
            &mut session,
            directory.clone(),
            RecordingId::new(42),
            VirtualCaptureProfile::ClassicAndCanFd,
            VirtualRecordingCapacity::new(4, 4096).unwrap(),
        )
        .unwrap();
        recorder.drain(&mut session).unwrap();
        recorder
            .transmit(&mut session, ENDPOINT, SENDER, classic())
            .unwrap();
        recorder.drain(&mut session).unwrap();
        recorder
            .transmit(&mut session, ENDPOINT, SENDER, classic())
            .unwrap();
        assert!(matches!(
            recorder.transmit(&mut session, ENDPOINT, SENDER, fd()),
            Err(LocalRecordingError::TransmitCoordinator(
                VirtualRecordingCoordinatorError::Backpressured { .. }
            ))
        ));
        recorder.drain(&mut session).unwrap();
        recorder
            .transmit(&mut session, ENDPOINT, SENDER, fd())
            .unwrap();
        recorder.drain(&mut session).unwrap();
        assert!(matches!(
            recorder.finalize(&mut session).unwrap(),
            LocalRecordingFinalization::FileSyncAllSucceeded { fact_count: 15, .. }
        ));
        assert!(matches!(
            recover(&directory).unwrap(),
            LocalRecordingRecovery::Finalized { fact_count: 15, .. }
        ));

        for entry in session.journal().entries() {
            let bytes = fs::read(
                directory
                    .join(CHUNKS_DIRECTORY)
                    .join(chunk_file_name(entry.sequence())),
            )
            .unwrap();
            let decoded = decode_entry(chunk_entry_bytes_for_test(&bytes).unwrap()).unwrap();
            assert_eq!(decoded, StoredEntry::from_entry(entry));
        }
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn pending_or_unmanaged_session_facts_cannot_finalize() {
        let directory = unique_directory("unclean");
        let mut session = session();
        let mut recorder = recording(&mut session, directory.clone());
        assert!(matches!(
            recorder.finalize(&mut session),
            Err(LocalRecordingFinalizeError::PendingFacts { .. })
        ));
        recorder.drain(&mut session).unwrap();
        session.transmit(ENDPOINT, SENDER, classic()).unwrap();
        assert!(matches!(
            recorder.finalize(&mut session),
            Err(LocalRecordingFinalizeError::Coordinator(_))
        ));
        assert!(matches!(
            recover(&directory).unwrap(),
            LocalRecordingRecovery::RecoverableUncleanPrefix { fact_count: 1, .. }
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn missing_middle_or_corrupt_chunk_never_looks_finalized() {
        let directory = unique_directory("corrupt");
        let mut session = session();
        let mut recorder = recording(&mut session, directory.clone());
        recorder.drain(&mut session).unwrap();
        recorder
            .transmit(&mut session, ENDPOINT, SENDER, classic())
            .unwrap();
        recorder.drain(&mut session).unwrap();
        recorder.finalize(&mut session).unwrap();
        fs::remove_file(
            directory
                .join(CHUNKS_DIRECTORY)
                .join(format!("{:020}.chunk", 3)),
        )
        .unwrap();
        assert!(matches!(
            recover(&directory).unwrap(),
            LocalRecordingRecovery::RecoverableUncleanPrefix { fact_count: 2, .. }
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn corrupt_chunk_or_manifest_never_looks_finalized() {
        let directory = unique_directory("corrupt-bytes");
        let mut chunk_session = session();
        let mut recorder = recording(&mut chunk_session, directory.clone());
        recorder.drain(&mut chunk_session).unwrap();
        recorder
            .transmit(&mut chunk_session, ENDPOINT, SENDER, classic())
            .unwrap();
        recorder.drain(&mut chunk_session).unwrap();
        recorder.finalize(&mut chunk_session).unwrap();
        let chunk = directory.join(CHUNKS_DIRECTORY).join(chunk_file_name(
            chunk_session.journal().entries()[2].sequence(),
        ));
        let mut bytes = fs::read(&chunk).unwrap();
        bytes[12] ^= 0x80;
        fs::write(&chunk, bytes).unwrap();
        assert!(matches!(
            recover(&directory).unwrap(),
            LocalRecordingRecovery::RecoverableUncleanPrefix { fact_count: 2, .. }
        ));
        fs::remove_dir_all(directory).unwrap();

        let directory = unique_directory("corrupt-manifest");
        let mut manifest_session = session();
        let mut recorder = recording(&mut manifest_session, directory.clone());
        recorder.drain(&mut manifest_session).unwrap();
        recorder.finalize(&mut manifest_session).unwrap();
        let manifest = directory.join(MANIFEST_NAME);
        let mut bytes = fs::read(&manifest).unwrap();
        bytes[12] ^= 0x80;
        fs::write(&manifest, bytes).unwrap();
        assert!(matches!(
            recover(&directory).unwrap(),
            LocalRecordingRecovery::RecoverableUncleanPrefix { fact_count: 1, .. }
        ));
        fs::remove_dir_all(directory).unwrap();

        let directory = unique_directory("inconsistent-manifest");
        let mut inconsistent_session = session();
        let mut recorder = recording(&mut inconsistent_session, directory.clone());
        recorder.drain(&mut inconsistent_session).unwrap();
        recorder.finalize(&mut inconsistent_session).unwrap();
        let manifest = directory.join(MANIFEST_NAME);
        let mut bytes = fs::read(&manifest).unwrap();
        let count_offset = 8 + 2 + 8 + 1 + 8;
        bytes[count_offset] = 2;
        let crc_offset = bytes.len() - 4;
        let replacement_crc = crc32c(&bytes[..crc_offset]).to_le_bytes();
        bytes[crc_offset..].copy_from_slice(&replacement_crc);
        fs::write(&manifest, bytes).unwrap();
        assert!(matches!(
            recover(&directory).unwrap(),
            LocalRecordingRecovery::RecoverableUncleanPrefix { fact_count: 1, .. }
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn writer_rejection_records_unclean_evidence_and_blocks_terminal_manifest() {
        let directory = unique_directory("failure");
        let mut session = session();
        let mut recorder = recording(&mut session, directory.clone());
        recorder.reject_next_append_for_test();
        assert!(matches!(
            recorder.drain(&mut session),
            Err(LocalRecordingError::DrainCoordinator(_))
        ));
        assert!(matches!(
            recorder.finalize(&mut session),
            Err(LocalRecordingFinalizeError::UncleanHealth(_)
                | LocalRecordingFinalizeError::PendingFacts { .. })
        ));
        assert!(!directory.join(MANIFEST_NAME).exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn manifest_sync_failure_keeps_the_pending_marker_and_recovers_unclean() {
        let directory = unique_directory("manifest-sync-failure");
        let mut session = session();
        let mut recorder = recording(&mut session, directory.clone());
        recorder.drain(&mut session).unwrap();
        recorder.fail_next_manifest_sync_after_verify_for_test();
        assert!(matches!(
            recorder.finalize(&mut session),
            Err(LocalRecordingFinalizeError::Writer(
                LocalWriterError::InjectedSyncFailure
            ))
        ));
        assert!(directory.join(MANIFEST_NAME).exists());
        assert!(directory.join(FINALIZATION_PENDING_NAME).exists());
        assert!(matches!(
            recover(&directory).unwrap(),
            LocalRecordingRecovery::RecoverableUncleanPrefix { fact_count: 1, .. }
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn finalized_writer_rejects_any_further_managed_operation() {
        let directory = unique_directory("terminal-state");
        let mut session = session();
        let mut recorder = recording(&mut session, directory.clone());
        recorder.drain(&mut session).unwrap();
        recorder.finalize(&mut session).unwrap();
        let chunks_before = fs::read_dir(directory.join(CHUNKS_DIRECTORY))
            .unwrap()
            .count();
        assert!(matches!(
            recorder.transmit(&mut session, ENDPOINT, SENDER, classic()),
            Err(LocalRecordingError::Finalized)
        ));
        assert!(matches!(
            recorder.drain(&mut session),
            Err(LocalRecordingError::Finalized)
        ));
        assert!(matches!(
            recorder.finalize(&mut session),
            Err(LocalRecordingFinalizeError::AlreadyFinalized)
        ));
        assert_eq!(
            fs::read_dir(directory.join(CHUNKS_DIRECTORY))
                .unwrap()
                .count(),
            chunks_before
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn missing_chunks_directory_is_an_unclean_empty_prefix_not_a_not_found_error() {
        let directory = unique_directory("missing-chunks-directory");
        let mut session = session();
        let _recorder = recording(&mut session, directory.clone());
        fs::remove_dir(directory.join(CHUNKS_DIRECTORY)).unwrap();
        assert!(matches!(
            recover(&directory).unwrap(),
            LocalRecordingRecovery::RecoverableUncleanPrefix {
                verified_through: None,
                fact_count: 0,
                ..
            }
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn existing_directory_is_never_overwritten() {
        let directory = unique_directory("existing");
        fs::create_dir(&directory).unwrap();
        let mut session = session();
        assert!(matches!(
            recording_result(&mut session, directory.clone()),
            Err(LocalRecordingStartError::Writer(
                LocalWriterError::DirectoryAlreadyExists { .. }
            ))
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    fn recording_result(
        session: &mut VirtualCanSession,
        directory: PathBuf,
    ) -> Result<LocalVirtualRecording, LocalRecordingStartError> {
        LocalVirtualRecording::create(
            session,
            directory,
            RecordingId::new(42),
            VirtualCaptureProfile::ClassicAndCanFd,
            VirtualRecordingCapacity::new(32, 4096).unwrap(),
        )
    }

    fn chunk_entry_bytes_for_test(bytes: &[u8]) -> Option<&[u8]> {
        let start = 8 + 2 + 8 + 8;
        let length = u32::from_le_bytes(bytes.get(start..start + 4)?.try_into().ok()?) as usize;
        bytes.get(start + 4..start + 4 + length)
    }
}
