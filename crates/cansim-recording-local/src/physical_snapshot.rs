//! Private, bounded, read-only persistence for an H1 physical-history snapshot.
//!
//! This is intentionally a one-shot export of already accepted fake-gateway
//! evidence. It does not attach to a live source, run serial I/O, arm a bus,
//! or reuse the virtual recording schema.

use std::error::Error;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use cansim_core::{
    AdapterId, CanCapturePoint, CanFdFlags, CanFrame, CanIdentifier, CanIdentifierFormat, CanTxId,
    ClassicDlc, ErrorStateIndicator, RecordingId,
};
use cansim_physical::{
    CanControllerState, DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId,
    GatewayHealthState, GatewayProtocolFault, GatewayProtocolFaultKind, GatewayStreamSequence,
    HostDataLoss, HostDataLossReason, HostEventMetadata, HostGatewayDisconnected,
    HostProtocolFault, HostProtocolFaultKind, HostReceiptTimeUs, HostTxTerminalResultUnknown,
    PhysicalAdapterCapabilities, PhysicalCanFrameObserved, PhysicalChannelId, PhysicalConfigEpoch,
    PhysicalControllerStateChanged, PhysicalDataLoss, PhysicalDataLossQuantity,
    PhysicalDataLossReason, PhysicalEventMetadata, PhysicalEventScope, PhysicalGatewayEvent,
    PhysicalGatewayHealth, PhysicalHistoryFact, PhysicalHistorySequence, PhysicalHistorySnapshot,
    PhysicalHistorySource, PhysicalTimeUs, PhysicalTxAccepted, PhysicalTxControllerFailure,
    PhysicalTxTerminalOutcome, PhysicalTxTerminalResult,
};

use super::crc32c;

// A child module can share the private typed chunk codec without exposing an
// interchange API or changing snapshot-v1's intended-count semantics.
#[path = "physical_stream.rs"]
mod stream;
pub use stream::{
    MAX_PHYSICAL_STREAM_FACTS, PhysicalStreamRecordingReader, PhysicalStreamWriter,
    PhysicalStreamWriterError,
};

const HEADER_NAME: &str = "physical_header.v1";
const CHUNKS_DIRECTORY: &str = "physical_chunks";
const MANIFEST_NAME: &str = "physical_manifest.v1";
const PENDING_NAME: &str = "physical_finalization.pending.v1";
const HEADER_MAGIC: &[u8; 8] = b"CSPRH001";
const CHUNK_MAGIC: &[u8; 8] = b"CSPRC001";
const MANIFEST_MAGIC: &[u8; 8] = b"CSPRM001";
const PENDING_MAGIC: &[u8; 8] = b"CSPRP001";
const VERSION: u16 = 1;
/// Maximum retained facts accepted by the private physical snapshot format.
/// Capture callers must respect this bound before exporting, rather than
/// silently dropping facts to make an oversized history fit.
pub const MAX_PHYSICAL_SNAPSHOT_FACTS: usize = 256;
const MAX_FACTS: usize = MAX_PHYSICAL_SNAPSHOT_FACTS;
const MAX_EVENT_BYTES: usize = 256;

/// Truthful completion state of a physical snapshot artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalRecordingDisposition {
    /// Header, every intended chunk, and final manifest agree.
    Finalized {
        final_sequence: Option<u64>,
        fact_count: u64,
    },
    /// Only a validated contiguous prefix was available at open time.
    RecoverableUncleanPrefix {
        verified_through: Option<u64>,
        fact_count: u64,
    },
}

/// Metadata returned after a successful one-shot local snapshot export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalRecordingFinalization {
    /// All artifacts completed this writer's write/read-back/`sync_all()` path.
    FileSyncAllSucceeded {
        recording_id: RecordingId,
        fact_count: u64,
    },
}

/// Error while creating a private physical snapshot artifact.
#[derive(Debug)]
pub enum PhysicalSnapshotWriterError {
    DirectoryAlreadyExists { directory: PathBuf },
    TooManyFacts,
    FactSequenceInvalid,
    SourceMismatch,
    EventTooLarge,
    Io(io::Error),
    VerificationFailed,
}

impl fmt::Display for PhysicalSnapshotWriterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DirectoryAlreadyExists { directory } => write!(
                f,
                "physical snapshot directory already exists: {}",
                directory.display()
            ),
            Self::TooManyFacts => write!(f, "physical snapshot exceeds its bounded fact limit"),
            Self::FactSequenceInvalid => {
                write!(f, "physical snapshot append sequence is not contiguous")
            }
            Self::SourceMismatch => {
                write!(f, "physical snapshot fact is outside the selected source")
            }
            Self::EventTooLarge => {
                write!(f, "physical snapshot event exceeds its bounded encoding")
            }
            Self::Io(error) => write!(f, "physical snapshot filesystem error: {error}"),
            Self::VerificationFailed => {
                write!(f, "physical snapshot bytes did not read back exactly")
            }
        }
    }
}
impl Error for PhysicalSnapshotWriterError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        if let Self::Io(error) = self {
            Some(error)
        } else {
            None
        }
    }
}

/// Error while opening or paging a physical snapshot artifact.
#[derive(Debug)]
pub enum PhysicalRecordingReadError {
    Io(io::Error),
    InvalidHeader,
    InvalidChunk,
    InvalidManifest,
    RecordingIdentityMismatch,
    BoundsExceeded,
    ArtifactChanged,
    InvalidLimit,
    SequenceOutsideSnapshot,
}

impl fmt::Display for PhysicalRecordingReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "physical snapshot read failed: {error}"),
            Self::InvalidHeader => write!(f, "physical snapshot header is invalid"),
            Self::InvalidChunk => write!(f, "physical snapshot chunk is invalid"),
            Self::InvalidManifest => write!(f, "physical snapshot manifest is invalid"),
            Self::RecordingIdentityMismatch => {
                write!(f, "physical snapshot artifact identity mismatch")
            }
            Self::BoundsExceeded => write!(f, "physical snapshot exceeds a bounded reader limit"),
            Self::ArtifactChanged => write!(f, "physical snapshot artifact changed after open"),
            Self::InvalidLimit => write!(
                f,
                "physical snapshot page limit must be 1 through {MAX_FACTS}"
            ),
            Self::SequenceOutsideSnapshot => write!(
                f,
                "physical snapshot cursor is outside its immutable prefix"
            ),
        }
    }
}
impl Error for PhysicalRecordingReadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        if let Self::Io(error) = self {
            Some(error)
        } else {
            None
        }
    }
}

/// Metadata-only physical recovery result. Source exhaustion remains distinct
/// from artifact finalization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalRecordingRecovery {
    recording_id: RecordingId,
    source: PhysicalHistorySource,
    source_history_exhausted: bool,
    disposition: PhysicalRecordingDisposition,
}

impl PhysicalRecordingRecovery {
    #[must_use]
    pub const fn recording_id(&self) -> RecordingId {
        self.recording_id
    }
    #[must_use]
    pub const fn source(&self) -> PhysicalHistorySource {
        self.source
    }
    #[must_use]
    pub const fn source_history_exhausted(&self) -> bool {
        self.source_history_exhausted
    }
    #[must_use]
    pub const fn disposition(&self) -> PhysicalRecordingDisposition {
        self.disposition
    }
}

/// An immutable, fully validated physical-history reader.
#[derive(Debug, Clone)]
pub struct PhysicalRecordingReader {
    recovery: PhysicalRecordingRecovery,
    snapshot: PhysicalHistorySnapshot,
}

impl PhysicalRecordingReader {
    /// Opens and validates the complete available contiguous prefix once.
    pub fn open(directory: impl Into<PathBuf>) -> Result<Self, PhysicalRecordingReadError> {
        let directory = directory.into();
        let opened = load(&directory)?;
        Ok(Self {
            recovery: opened.recovery,
            snapshot: opened.snapshot,
        })
    }

    #[must_use]
    pub const fn recovery(&self) -> PhysicalRecordingRecovery {
        self.recovery
    }
    #[must_use]
    pub fn snapshot(&self) -> &PhysicalHistorySnapshot {
        &self.snapshot
    }

    /// Pages immutable facts from the validated in-memory prefix.
    pub fn page_from(
        &self,
        first_sequence: u64,
        limit: usize,
    ) -> Result<&[PhysicalHistoryFact], PhysicalRecordingReadError> {
        if !(1..=MAX_FACTS).contains(&limit) {
            return Err(PhysicalRecordingReadError::InvalidLimit);
        }
        let count = self.snapshot.facts().len() as u64;
        if first_sequence == 0 || first_sequence > count.saturating_add(1) {
            return Err(PhysicalRecordingReadError::SequenceOutsideSnapshot);
        }
        let start = usize::try_from(first_sequence - 1).expect("bounded sequence fits usize");
        let end = start.saturating_add(limit).min(self.snapshot.facts().len());
        Ok(&self.snapshot.facts()[start..end])
    }
}

/// Persists an already accepted bounded prefix to a brand-new private directory.
/// This is an offline export, not a live recorder.
pub fn save_physical_snapshot(
    directory: impl Into<PathBuf>,
    recording_id: RecordingId,
    snapshot: &PhysicalHistorySnapshot,
) -> Result<PhysicalRecordingFinalization, PhysicalSnapshotWriterError> {
    if snapshot.facts().len() > MAX_FACTS {
        return Err(PhysicalSnapshotWriterError::TooManyFacts);
    }
    let directory = directory.into();
    if directory.exists() {
        return Err(PhysicalSnapshotWriterError::DirectoryAlreadyExists { directory });
    }
    fs::create_dir(&directory).map_err(PhysicalSnapshotWriterError::Io)?;
    fs::create_dir(directory.join(CHUNKS_DIRECTORY)).map_err(PhysicalSnapshotWriterError::Io)?;
    let header = Header {
        recording_id,
        source: snapshot.source(),
        source_history_exhausted: snapshot.history_exhausted(),
        intended_fact_count: snapshot.facts().len() as u64,
    };
    let header_bytes = encode_header(header);
    write_verify_sync(&directory.join(HEADER_NAME), &header_bytes, true)?;
    let pending = encode_pending(header);
    write_verify_sync(&directory.join(PENDING_NAME), &pending, true)?;
    let mut integrity = crc32c(content_bytes(&header_bytes));
    for (offset, fact) in snapshot.facts().iter().enumerate() {
        let expected = offset as u64 + 1;
        if fact.append_sequence().value() != expected {
            return Err(PhysicalSnapshotWriterError::FactSequenceInvalid);
        }
        if !event_matches_source(fact.event(), snapshot.source()) {
            return Err(PhysicalSnapshotWriterError::SourceMismatch);
        }
        let bytes = encode_chunk(recording_id, fact)?;
        integrity = crc32c_pair(integrity, crc32c(content_bytes(&bytes)));
        write_verify_sync(
            &directory.join(CHUNKS_DIRECTORY).join(chunk_name(expected)),
            &bytes,
            true,
        )?;
    }
    let manifest = Manifest {
        header,
        final_sequence: snapshot
            .facts()
            .last()
            .map(|fact| fact.append_sequence().value()),
        fact_count: snapshot.facts().len() as u64,
        integrity,
    };
    let manifest_bytes = encode_manifest(manifest);
    write_verify_sync(&directory.join(MANIFEST_NAME), &manifest_bytes, true)?;
    fs::remove_file(directory.join(PENDING_NAME)).map_err(PhysicalSnapshotWriterError::Io)?;
    Ok(PhysicalRecordingFinalization::FileSyncAllSucceeded {
        recording_id,
        fact_count: snapshot.facts().len() as u64,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Header {
    recording_id: RecordingId,
    source: PhysicalHistorySource,
    source_history_exhausted: bool,
    intended_fact_count: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Manifest {
    header: Header,
    final_sequence: Option<u64>,
    fact_count: u64,
    integrity: u32,
}
struct Opened {
    recovery: PhysicalRecordingRecovery,
    snapshot: PhysicalHistorySnapshot,
}

fn load(directory: &Path) -> Result<Opened, PhysicalRecordingReadError> {
    let header_bytes = read_bounded(&directory.join(HEADER_NAME), 128)?;
    let header = parse_header(&header_bytes)?;
    if header.intended_fact_count > MAX_FACTS as u64 {
        return Err(PhysicalRecordingReadError::BoundsExceeded);
    }
    let mut facts = Vec::with_capacity(header.intended_fact_count as usize);
    let mut integrity = crc32c(content_bytes(&header_bytes));
    let mut clean_chunks = true;
    for sequence in 1..=header.intended_fact_count {
        let path = directory.join(CHUNKS_DIRECTORY).join(chunk_name(sequence));
        let bytes = match read_bounded(&path, MAX_EVENT_BYTES + 64) {
            Ok(bytes) => bytes,
            Err(_) => {
                clean_chunks = false;
                break;
            }
        };
        match parse_chunk(&bytes, header.recording_id) {
            Ok(fact)
                if fact.append_sequence().value() == sequence
                    && event_matches_source(fact.event(), header.source) =>
            {
                integrity = crc32c_pair(integrity, crc32c(content_bytes(&bytes)));
                facts.push(fact);
            }
            Ok(_) | Err(PhysicalRecordingReadError::InvalidChunk) => {
                clean_chunks = false;
                break;
            }
            Err(error) => return Err(error),
        }
    }
    let manifest = read_bounded(&directory.join(MANIFEST_NAME), 160)
        .ok()
        .and_then(|bytes| parse_manifest(&bytes, header.recording_id).ok());
    let pending = directory
        .join(PENDING_NAME)
        .try_exists()
        .map_err(PhysicalRecordingReadError::Io)?;
    let final_sequence = facts.last().map(|fact| fact.append_sequence().value());
    let finalized = clean_chunks
        && facts.len() as u64 == header.intended_fact_count
        && !pending
        && manifest.is_some_and(|manifest| {
            manifest.header == header
                && manifest.final_sequence == final_sequence
                && manifest.fact_count == facts.len() as u64
                && manifest.integrity == integrity
        });
    let disposition = if finalized {
        PhysicalRecordingDisposition::Finalized {
            final_sequence,
            fact_count: facts.len() as u64,
        }
    } else {
        PhysicalRecordingDisposition::RecoverableUncleanPrefix {
            verified_through: final_sequence,
            fact_count: facts.len() as u64,
        }
    };
    let recovery = PhysicalRecordingRecovery {
        recording_id: header.recording_id,
        source: header.source,
        source_history_exhausted: header.source_history_exhausted,
        disposition,
    };
    Ok(Opened {
        recovery,
        snapshot: PhysicalHistorySnapshot::new(
            header.source,
            facts,
            header.source_history_exhausted,
        ),
    })
}

fn write_verify_sync(
    path: &Path,
    bytes: &[u8],
    create_new: bool,
) -> Result<(), PhysicalSnapshotWriterError> {
    let mut options = OpenOptions::new();
    options.write(true).create(true);
    if create_new {
        options.create_new(true);
    } else {
        options.truncate(true);
    }
    let mut file = options
        .open(path)
        .map_err(PhysicalSnapshotWriterError::Io)?;
    file.write_all(bytes)
        .map_err(PhysicalSnapshotWriterError::Io)?;
    file.flush().map_err(PhysicalSnapshotWriterError::Io)?;
    let read_back = fs::read(path).map_err(PhysicalSnapshotWriterError::Io)?;
    if read_back != bytes {
        return Err(PhysicalSnapshotWriterError::VerificationFailed);
    }
    file.sync_all().map_err(PhysicalSnapshotWriterError::Io)
}

fn chunk_name(sequence: u64) -> String {
    format!("{sequence:020}.chunk.v1")
}
fn crc32c_pair(left: u32, right: u32) -> u32 {
    let mut bytes = [0_u8; 8];
    bytes[..4].copy_from_slice(&left.to_le_bytes());
    bytes[4..].copy_from_slice(&right.to_le_bytes());
    crc32c(&bytes)
}
fn content_bytes(bytes: &[u8]) -> &[u8] {
    bytes
        .get(..bytes.len().saturating_sub(4))
        .unwrap_or_default()
}
fn read_bounded(path: &Path, maximum: usize) -> Result<Vec<u8>, PhysicalRecordingReadError> {
    let length = fs::metadata(path)
        .map_err(PhysicalRecordingReadError::Io)?
        .len();
    if length > maximum as u64 {
        return Err(PhysicalRecordingReadError::BoundsExceeded);
    }
    fs::read(path).map_err(PhysicalRecordingReadError::Io)
}
fn event_matches_source(event: &PhysicalGatewayEvent, source: PhysicalHistorySource) -> bool {
    let matches_scope = |scope: PhysicalEventScope| {
        scope.adapter() == source.adapter() && scope.channel() == source.channel()
    };
    event
        .gateway_metadata()
        .is_none_or(|metadata| matches_scope(metadata.scope()))
        && event
            .host_metadata()
            .is_none_or(|metadata| metadata.last_known_scope().is_none_or(matches_scope))
}

fn encode_header(header: Header) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(HEADER_MAGIC);
    put_u16(&mut out, VERSION);
    encode_header_fields(&mut out, header);
    append_crc(&mut out);
    out
}
fn encode_pending(header: Header) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(PENDING_MAGIC);
    put_u16(&mut out, VERSION);
    encode_header_fields(&mut out, header);
    append_crc(&mut out);
    out
}
fn encode_manifest(manifest: Manifest) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MANIFEST_MAGIC);
    put_u16(&mut out, VERSION);
    encode_header_fields(&mut out, manifest.header);
    put_option_u64(&mut out, manifest.final_sequence);
    put_u64(&mut out, manifest.fact_count);
    put_u32(&mut out, manifest.integrity);
    append_crc(&mut out);
    out
}
fn encode_header_fields(out: &mut Vec<u8>, header: Header) {
    put_u64(out, header.recording_id.value());
    encode_source(out, header.source);
    out.push(u8::from(header.source_history_exhausted));
    put_u64(out, header.intended_fact_count);
}

fn encode_chunk(
    recording_id: RecordingId,
    fact: &PhysicalHistoryFact,
) -> Result<Vec<u8>, PhysicalSnapshotWriterError> {
    let mut event = Vec::new();
    encode_event(&mut event, fact.event());
    if event.len() > MAX_EVENT_BYTES {
        return Err(PhysicalSnapshotWriterError::EventTooLarge);
    }
    let mut out = Vec::new();
    out.extend_from_slice(CHUNK_MAGIC);
    put_u16(&mut out, VERSION);
    put_u64(&mut out, recording_id.value());
    put_u64(&mut out, fact.append_sequence().value());
    put_u16(&mut out, event.len() as u16);
    out.extend_from_slice(&event);
    append_crc(&mut out);
    Ok(out)
}

fn parse_header(bytes: &[u8]) -> Result<Header, PhysicalRecordingReadError> {
    let mut read = Reader::new(bytes);
    read_magic(
        &mut read,
        HEADER_MAGIC,
        PhysicalRecordingReadError::InvalidHeader,
    )?;
    read_version(&mut read, PhysicalRecordingReadError::InvalidHeader)?;
    let header = decode_header_fields(&mut read)?;
    read_crc_end(&mut read, bytes, PhysicalRecordingReadError::InvalidHeader)?;
    Ok(header)
}
fn parse_manifest(
    bytes: &[u8],
    expected_id: RecordingId,
) -> Result<Manifest, PhysicalRecordingReadError> {
    let mut read = Reader::new(bytes);
    read_magic(
        &mut read,
        MANIFEST_MAGIC,
        PhysicalRecordingReadError::InvalidManifest,
    )?;
    read_version(&mut read, PhysicalRecordingReadError::InvalidManifest)?;
    let header = decode_header_fields(&mut read)?;
    if header.recording_id != expected_id {
        return Err(PhysicalRecordingReadError::RecordingIdentityMismatch);
    }
    let final_sequence = read.option_u64()?;
    let fact_count = read.u64()?;
    let integrity = read.u32()?;
    read_crc_end(
        &mut read,
        bytes,
        PhysicalRecordingReadError::InvalidManifest,
    )?;
    Ok(Manifest {
        header,
        final_sequence,
        fact_count,
        integrity,
    })
}
fn parse_chunk(
    bytes: &[u8],
    expected_id: RecordingId,
) -> Result<PhysicalHistoryFact, PhysicalRecordingReadError> {
    let mut read = Reader::new(bytes);
    read_magic(
        &mut read,
        CHUNK_MAGIC,
        PhysicalRecordingReadError::InvalidChunk,
    )?;
    read_version(&mut read, PhysicalRecordingReadError::InvalidChunk)?;
    let id = RecordingId::new(read.u64()?);
    if id != expected_id {
        return Err(PhysicalRecordingReadError::RecordingIdentityMismatch);
    }
    let sequence = PhysicalHistorySequence::from_recorded(read.u64()?)
        .ok_or(PhysicalRecordingReadError::InvalidChunk)?;
    let event_len = read.u16()? as usize;
    if event_len > MAX_EVENT_BYTES {
        return Err(PhysicalRecordingReadError::BoundsExceeded);
    }
    let event_bytes = read.bytes(event_len)?;
    let event = decode_event(event_bytes)?;
    read_crc_end(&mut read, bytes, PhysicalRecordingReadError::InvalidChunk)?;
    Ok(PhysicalHistoryFact::new(sequence, event))
}

fn encode_source(out: &mut Vec<u8>, source: PhysicalHistorySource) {
    match source {
        PhysicalHistorySource::FakeGatewayTest { adapter, channel } => {
            out.push(1);
            put_u64(out, adapter.value());
            put_u16(out, channel.value());
        }
        PhysicalHistorySource::LiveEsp32Gateway { adapter, channel } => {
            out.push(2);
            put_u64(out, adapter.value());
            put_u16(out, channel.value());
        }
    }
}
fn decode_header_fields(read: &mut Reader<'_>) -> Result<Header, PhysicalRecordingReadError> {
    let recording_id = RecordingId::new(read.u64()?);
    let source = decode_source(read)?;
    let source_history_exhausted = read.bool()?;
    let intended_fact_count = read.u64()?;
    Ok(Header {
        recording_id,
        source,
        source_history_exhausted,
        intended_fact_count,
    })
}
fn decode_source(
    read: &mut Reader<'_>,
) -> Result<PhysicalHistorySource, PhysicalRecordingReadError> {
    let source = match read.u8()? {
        1 => PhysicalHistorySource::FakeGatewayTest {
            adapter: AdapterId::new(read.u64()?),
            channel: PhysicalChannelId::new(read.u16()?),
        },
        2 => PhysicalHistorySource::LiveEsp32Gateway {
            adapter: AdapterId::new(read.u64()?),
            channel: PhysicalChannelId::new(read.u16()?),
        },
        _ => return Err(PhysicalRecordingReadError::InvalidHeader),
    };
    Ok(source)
}

fn encode_event(out: &mut Vec<u8>, event: &PhysicalGatewayEvent) {
    match event {
        PhysicalGatewayEvent::Capabilities(value) => {
            out.push(0);
            encode_gateway_metadata(out, value.metadata());
            put_u32(out, value.nominal_bitrate());
            out.push(u8::from(value.supports_classic_can()));
            out.push(u8::from(value.supports_can_fd()));
        }
        PhysicalGatewayEvent::CanFrameObserved(value) => {
            out.push(1);
            encode_gateway_metadata(out, value.metadata());
            out.push(capture_code(value.capture_point()));
            encode_frame(out, value.frame());
        }
        PhysicalGatewayEvent::TxAccepted(value) => {
            out.push(2);
            encode_gateway_metadata(out, value.metadata());
            put_u64(out, value.tx_id().value());
        }
        PhysicalGatewayEvent::TxTerminalResult(value) => {
            out.push(3);
            encode_gateway_metadata(out, value.metadata());
            put_u64(out, value.tx_id().value());
            encode_terminal(out, value.outcome());
        }
        PhysicalGatewayEvent::ControllerStateChanged(value) => {
            out.push(4);
            encode_gateway_metadata(out, value.metadata());
            out.push(controller_code(value.state()));
        }
        PhysicalGatewayEvent::DataLoss(value) => {
            out.push(5);
            encode_gateway_metadata(out, value.metadata());
            encode_quantity(out, value.quantity());
            out.push(1);
        }
        PhysicalGatewayEvent::ProtocolFault(value) => {
            out.push(6);
            encode_gateway_metadata(out, value.metadata());
            out.push(gateway_fault_code(value.kind()));
        }
        PhysicalGatewayEvent::Health(value) => {
            out.push(7);
            encode_gateway_metadata(out, value.metadata());
            out.push(health_code(value.state()));
        }
        PhysicalGatewayEvent::HostDataLoss(value) => {
            out.push(8);
            encode_host_metadata(out, value.metadata());
            encode_quantity(out, value.quantity());
            out.push(host_loss_code(value.reason()));
        }
        PhysicalGatewayEvent::HostProtocolFault(value) => {
            out.push(9);
            encode_host_metadata(out, value.metadata());
            out.push(host_fault_code(value.kind()));
        }
        PhysicalGatewayEvent::HostTxTerminalResultUnknown(value) => {
            out.push(10);
            encode_host_metadata(out, value.metadata());
            put_u64(out, value.tx_id().value());
        }
        PhysicalGatewayEvent::HostGatewayDisconnected(value) => {
            out.push(11);
            encode_host_metadata(out, value.metadata());
        }
    }
}

fn decode_event(bytes: &[u8]) -> Result<PhysicalGatewayEvent, PhysicalRecordingReadError> {
    let mut read = Reader::new(bytes);
    let event = match read.u8()? {
        0 => PhysicalGatewayEvent::Capabilities(
            PhysicalAdapterCapabilities::new(
                decode_gateway_metadata(&mut read)?,
                read.u32()?,
                read.bool()?,
                read.bool()?,
            )
            .map_err(|_| PhysicalRecordingReadError::InvalidChunk)?,
        ),
        1 => PhysicalGatewayEvent::CanFrameObserved(
            PhysicalCanFrameObserved::new(
                decode_gateway_metadata(&mut read)?,
                decode_capture(read.u8()?)?,
                decode_frame(&mut read)?,
            )
            .map_err(|_| PhysicalRecordingReadError::InvalidChunk)?,
        ),
        2 => PhysicalGatewayEvent::TxAccepted(PhysicalTxAccepted::new(
            decode_gateway_metadata(&mut read)?,
            CanTxId::new(read.u64()?),
        )),
        3 => PhysicalGatewayEvent::TxTerminalResult(PhysicalTxTerminalResult::new(
            decode_gateway_metadata(&mut read)?,
            CanTxId::new(read.u64()?),
            decode_terminal(&mut read)?,
        )),
        4 => PhysicalGatewayEvent::ControllerStateChanged(PhysicalControllerStateChanged::new(
            decode_gateway_metadata(&mut read)?,
            decode_controller(read.u8()?)?,
        )),
        5 => PhysicalGatewayEvent::DataLoss(
            PhysicalDataLoss::new(
                decode_gateway_metadata(&mut read)?,
                decode_quantity(&mut read)?,
                match read.u8()? {
                    1 => PhysicalDataLossReason::ReceiveOverflow,
                    _ => return Err(PhysicalRecordingReadError::InvalidChunk),
                },
            )
            .map_err(|_| PhysicalRecordingReadError::InvalidChunk)?,
        ),
        6 => PhysicalGatewayEvent::ProtocolFault(GatewayProtocolFault::new(
            decode_gateway_metadata(&mut read)?,
            decode_gateway_fault(read.u8()?)?,
        )),
        7 => PhysicalGatewayEvent::Health(PhysicalGatewayHealth::new(
            decode_gateway_metadata(&mut read)?,
            decode_health(read.u8()?)?,
        )),
        8 => PhysicalGatewayEvent::HostDataLoss(
            HostDataLoss::new(
                decode_host_metadata(&mut read)?,
                decode_quantity(&mut read)?,
                decode_host_loss(read.u8()?)?,
            )
            .map_err(|_| PhysicalRecordingReadError::InvalidChunk)?,
        ),
        9 => PhysicalGatewayEvent::HostProtocolFault(HostProtocolFault::new(
            decode_host_metadata(&mut read)?,
            decode_host_fault(read.u8()?)?,
        )),
        10 => PhysicalGatewayEvent::HostTxTerminalResultUnknown(HostTxTerminalResultUnknown::new(
            decode_host_metadata(&mut read)?,
            CanTxId::new(read.u64()?),
        )),
        11 => PhysicalGatewayEvent::HostGatewayDisconnected(HostGatewayDisconnected::new(
            decode_host_metadata(&mut read)?,
        )),
        _ => return Err(PhysicalRecordingReadError::InvalidChunk),
    };
    if !read.done() {
        return Err(PhysicalRecordingReadError::InvalidChunk);
    }
    Ok(event)
}

fn encode_gateway_metadata(out: &mut Vec<u8>, metadata: PhysicalEventMetadata) {
    let scope = metadata.scope();
    put_u64(out, scope.adapter().value());
    put_u16(out, scope.channel().value());
    put_u64(out, scope.boot().value());
    put_u64(out, scope.configuration().value());
    put_u64(out, metadata.stream_sequence().value());
    put_u64(out, metadata.device_timestamp().time().value());
    out.push(match metadata.device_timestamp().provenance() {
        DeviceTimestampProvenance::SoftwareReceive => 0,
        DeviceTimestampProvenance::HardwareCapture => 1,
    });
    put_u64(out, metadata.host_received_at().value());
}
fn decode_gateway_metadata(
    read: &mut Reader<'_>,
) -> Result<PhysicalEventMetadata, PhysicalRecordingReadError> {
    let adapter = AdapterId::new(read.u64()?);
    let channel = PhysicalChannelId::new(read.u16()?);
    let boot = GatewayBootId::new(read.u64()?);
    let config = PhysicalConfigEpoch::new(read.u64()?);
    let seq = GatewayStreamSequence::new(read.u64()?);
    let time = PhysicalTimeUs::new(read.u64()?);
    let provenance = match read.u8()? {
        0 => DeviceTimestampProvenance::SoftwareReceive,
        1 => DeviceTimestampProvenance::HardwareCapture,
        _ => return Err(PhysicalRecordingReadError::InvalidChunk),
    };
    let host = HostReceiptTimeUs::new(read.u64()?);
    Ok(PhysicalEventMetadata::new(
        adapter,
        channel,
        boot,
        config,
        seq,
        DeviceTimestamp::new(time, provenance),
        host,
    ))
}
fn encode_host_metadata(out: &mut Vec<u8>, metadata: HostEventMetadata) {
    match metadata.last_known_scope() {
        Some(scope) => {
            out.push(1);
            encode_scope(out, scope);
        }
        None => out.push(0),
    };
    put_u64(out, metadata.host_observed_at().value());
}
fn decode_host_metadata(
    read: &mut Reader<'_>,
) -> Result<HostEventMetadata, PhysicalRecordingReadError> {
    let scope = match read.u8()? {
        0 => None,
        1 => Some(decode_scope(read)?),
        _ => return Err(PhysicalRecordingReadError::InvalidChunk),
    };
    Ok(HostEventMetadata::new(
        scope,
        HostReceiptTimeUs::new(read.u64()?),
    ))
}
fn encode_scope(out: &mut Vec<u8>, scope: PhysicalEventScope) {
    put_u64(out, scope.adapter().value());
    put_u16(out, scope.channel().value());
    put_u64(out, scope.boot().value());
    put_u64(out, scope.configuration().value());
}
fn decode_scope(read: &mut Reader<'_>) -> Result<PhysicalEventScope, PhysicalRecordingReadError> {
    Ok(PhysicalEventScope::new(
        AdapterId::new(read.u64()?),
        PhysicalChannelId::new(read.u16()?),
        GatewayBootId::new(read.u64()?),
        PhysicalConfigEpoch::new(read.u64()?),
    ))
}

fn encode_frame(out: &mut Vec<u8>, frame: &CanFrame) {
    out.push(match frame.identifier().format() {
        CanIdentifierFormat::Standard => 0,
        CanIdentifierFormat::Extended => 1,
    });
    put_u32(out, frame.identifier().raw());
    match frame {
        CanFrame::ClassicData(_) => {
            out.push(0);
            let payload = frame.payload().expect("data");
            out.push(payload.len() as u8);
            out.extend_from_slice(payload);
        }
        CanFrame::ClassicRemote(_) => {
            out.push(1);
            out.push(frame.requested_dlc().expect("remote").value());
        }
        CanFrame::FdData(_) => {
            out.push(2);
            let flags = frame.fd_flags().expect("fd");
            out.push(u8::from(flags.bit_rate_switch()));
            out.push(match flags.error_state_indicator() {
                ErrorStateIndicator::ErrorActive => 0,
                ErrorStateIndicator::ErrorPassive => 1,
            });
            let payload = frame.payload().expect("fd");
            out.push(payload.len() as u8);
            out.extend_from_slice(payload);
        }
    }
}
fn decode_frame(read: &mut Reader<'_>) -> Result<CanFrame, PhysicalRecordingReadError> {
    let id = match read.u8()? {
        0 => CanIdentifier::standard(read.u32()?),
        1 => CanIdentifier::extended(read.u32()?),
        _ => return Err(PhysicalRecordingReadError::InvalidChunk),
    }
    .map_err(|_| PhysicalRecordingReadError::InvalidChunk)?;
    match read.u8()? {
        0 => {
            let len = read.u8()? as usize;
            if len > 8 {
                return Err(PhysicalRecordingReadError::InvalidChunk);
            }
            CanFrame::classic_data(id, read.bytes(len)?)
                .map_err(|_| PhysicalRecordingReadError::InvalidChunk)
        }
        1 => Ok(CanFrame::classic_remote(
            id,
            ClassicDlc::new(read.u8()?).map_err(|_| PhysicalRecordingReadError::InvalidChunk)?,
        )),
        2 => {
            let brs = read.bool()?;
            let esi = match read.u8()? {
                0 => ErrorStateIndicator::ErrorActive,
                1 => ErrorStateIndicator::ErrorPassive,
                _ => return Err(PhysicalRecordingReadError::InvalidChunk),
            };
            let len = read.u8()? as usize;
            if len > 64 {
                return Err(PhysicalRecordingReadError::InvalidChunk);
            }
            CanFrame::fd_data(id, read.bytes(len)?, CanFdFlags::new(brs, esi))
                .map_err(|_| PhysicalRecordingReadError::InvalidChunk)
        }
        _ => Err(PhysicalRecordingReadError::InvalidChunk),
    }
}

fn capture_code(value: CanCapturePoint) -> u8 {
    match value {
        CanCapturePoint::AdapterBusCapture => 1,
        CanCapturePoint::AdapterLocalTxEcho => 2,
        CanCapturePoint::VirtualBusMonitor => 0,
    }
}
fn decode_capture(value: u8) -> Result<CanCapturePoint, PhysicalRecordingReadError> {
    match value {
        1 => Ok(CanCapturePoint::AdapterBusCapture),
        2 => Ok(CanCapturePoint::AdapterLocalTxEcho),
        _ => Err(PhysicalRecordingReadError::InvalidChunk),
    }
}
fn encode_terminal(out: &mut Vec<u8>, outcome: PhysicalTxTerminalOutcome) {
    match outcome {
        PhysicalTxTerminalOutcome::ControllerReportedSuccess => out.push(0),
        PhysicalTxTerminalOutcome::Unknown => out.push(1),
        PhysicalTxTerminalOutcome::ControllerReportedFailure(failure) => {
            out.push(2);
            out.push(match failure {
                PhysicalTxControllerFailure::ArbitrationLost => 0,
                PhysicalTxControllerFailure::NoAcknowledgement => 1,
                PhysicalTxControllerFailure::BusOff => 2,
                PhysicalTxControllerFailure::ControllerError => 3,
            });
        }
    }
}
fn decode_terminal(
    read: &mut Reader<'_>,
) -> Result<PhysicalTxTerminalOutcome, PhysicalRecordingReadError> {
    match read.u8()? {
        0 => Ok(PhysicalTxTerminalOutcome::ControllerReportedSuccess),
        1 => Ok(PhysicalTxTerminalOutcome::Unknown),
        2 => Ok(PhysicalTxTerminalOutcome::ControllerReportedFailure(
            match read.u8()? {
                0 => PhysicalTxControllerFailure::ArbitrationLost,
                1 => PhysicalTxControllerFailure::NoAcknowledgement,
                2 => PhysicalTxControllerFailure::BusOff,
                3 => PhysicalTxControllerFailure::ControllerError,
                _ => return Err(PhysicalRecordingReadError::InvalidChunk),
            },
        )),
        _ => Err(PhysicalRecordingReadError::InvalidChunk),
    }
}
fn controller_code(value: CanControllerState) -> u8 {
    match value {
        CanControllerState::Stopped => 0,
        CanControllerState::Running => 1,
        CanControllerState::ErrorPassive => 2,
        CanControllerState::BusOff => 3,
    }
}
fn decode_controller(value: u8) -> Result<CanControllerState, PhysicalRecordingReadError> {
    match value {
        0 => Ok(CanControllerState::Stopped),
        1 => Ok(CanControllerState::Running),
        2 => Ok(CanControllerState::ErrorPassive),
        3 => Ok(CanControllerState::BusOff),
        _ => Err(PhysicalRecordingReadError::InvalidChunk),
    }
}
fn encode_quantity(out: &mut Vec<u8>, value: PhysicalDataLossQuantity) {
    match value {
        PhysicalDataLossQuantity::Exact(count) => {
            out.push(0);
            put_u32(out, count);
        }
        PhysicalDataLossQuantity::Unknown => out.push(1),
    }
}
fn decode_quantity(
    read: &mut Reader<'_>,
) -> Result<PhysicalDataLossQuantity, PhysicalRecordingReadError> {
    match read.u8()? {
        0 => Ok(PhysicalDataLossQuantity::Exact(read.u32()?)),
        1 => Ok(PhysicalDataLossQuantity::Unknown),
        _ => Err(PhysicalRecordingReadError::InvalidChunk),
    }
}
fn gateway_fault_code(value: GatewayProtocolFaultKind) -> u8 {
    match value {
        GatewayProtocolFaultKind::CrcMismatch => 0,
        GatewayProtocolFaultKind::UnsupportedVersion => 1,
        GatewayProtocolFaultKind::OversizePacket => 2,
        GatewayProtocolFaultKind::MalformedPacket => 3,
    }
}
fn decode_gateway_fault(value: u8) -> Result<GatewayProtocolFaultKind, PhysicalRecordingReadError> {
    match value {
        0 => Ok(GatewayProtocolFaultKind::CrcMismatch),
        1 => Ok(GatewayProtocolFaultKind::UnsupportedVersion),
        2 => Ok(GatewayProtocolFaultKind::OversizePacket),
        3 => Ok(GatewayProtocolFaultKind::MalformedPacket),
        _ => Err(PhysicalRecordingReadError::InvalidChunk),
    }
}
fn health_code(value: GatewayHealthState) -> u8 {
    match value {
        GatewayHealthState::Ready => 0,
        GatewayHealthState::Degraded => 1,
        GatewayHealthState::Faulted => 2,
    }
}
fn decode_health(value: u8) -> Result<GatewayHealthState, PhysicalRecordingReadError> {
    match value {
        0 => Ok(GatewayHealthState::Ready),
        1 => Ok(GatewayHealthState::Degraded),
        2 => Ok(GatewayHealthState::Faulted),
        _ => Err(PhysicalRecordingReadError::InvalidChunk),
    }
}
// Private v1 reason tags are additive. Preserve historical tag 1 as opaque;
// older readers reject new tags rather than silently rewriting their meaning.
fn host_fault_code(value: HostProtocolFaultKind) -> u8 {
    match value {
        HostProtocolFaultKind::CorruptPacket => 1,
        HostProtocolFaultKind::PacketFramingInvalid => 2,
        HostProtocolFaultKind::PacketCrcMismatch => 3,
        HostProtocolFaultKind::PacketTooLarge => 4,
        HostProtocolFaultKind::PacketLengthInvalid => 5,
        HostProtocolFaultKind::UnsupportedPacketEnvelope => 6,
        HostProtocolFaultKind::EventBeforeCapabilities => 7,
        HostProtocolFaultKind::UnexpectedPacketType => 8,
        HostProtocolFaultKind::UnexpectedCapabilities => 9,
        HostProtocolFaultKind::CapabilityRequestMismatch => 10,
        HostProtocolFaultKind::InvalidCapabilityPayload => 11,
        HostProtocolFaultKind::InvalidEventPayload => 12,
        HostProtocolFaultKind::ScopeMismatch => 13,
        HostProtocolFaultKind::NonAdvancingSequence => 14,
    }
}

fn decode_host_fault(value: u8) -> Result<HostProtocolFaultKind, PhysicalRecordingReadError> {
    Ok(match value {
        1 => HostProtocolFaultKind::CorruptPacket,
        2 => HostProtocolFaultKind::PacketFramingInvalid,
        3 => HostProtocolFaultKind::PacketCrcMismatch,
        4 => HostProtocolFaultKind::PacketTooLarge,
        5 => HostProtocolFaultKind::PacketLengthInvalid,
        6 => HostProtocolFaultKind::UnsupportedPacketEnvelope,
        7 => HostProtocolFaultKind::EventBeforeCapabilities,
        8 => HostProtocolFaultKind::UnexpectedPacketType,
        9 => HostProtocolFaultKind::UnexpectedCapabilities,
        10 => HostProtocolFaultKind::CapabilityRequestMismatch,
        11 => HostProtocolFaultKind::InvalidCapabilityPayload,
        12 => HostProtocolFaultKind::InvalidEventPayload,
        13 => HostProtocolFaultKind::ScopeMismatch,
        14 => HostProtocolFaultKind::NonAdvancingSequence,
        _ => return Err(PhysicalRecordingReadError::InvalidChunk),
    })
}

fn host_loss_code(value: HostDataLossReason) -> u8 {
    match value {
        HostDataLossReason::HostBackpressure => 0,
        HostDataLossReason::GatewaySequenceGap => 1,
    }
}
fn decode_host_loss(value: u8) -> Result<HostDataLossReason, PhysicalRecordingReadError> {
    match value {
        0 => Ok(HostDataLossReason::HostBackpressure),
        1 => Ok(HostDataLossReason::GatewaySequenceGap),
        _ => Err(PhysicalRecordingReadError::InvalidChunk),
    }
}

fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn put_option_u64(out: &mut Vec<u8>, value: Option<u64>) {
    match value {
        Some(value) => {
            out.push(1);
            put_u64(out, value);
        }
        None => out.push(0),
    }
}
fn append_crc(out: &mut Vec<u8>) {
    let checksum = crc32c(out);
    put_u32(out, checksum);
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }
    fn bytes(&mut self, count: usize) -> Result<&'a [u8], PhysicalRecordingReadError> {
        let end = self
            .at
            .checked_add(count)
            .ok_or(PhysicalRecordingReadError::BoundsExceeded)?;
        let result = self
            .bytes
            .get(self.at..end)
            .ok_or(PhysicalRecordingReadError::InvalidChunk)?;
        self.at = end;
        Ok(result)
    }
    fn u8(&mut self) -> Result<u8, PhysicalRecordingReadError> {
        Ok(self.bytes(1)?[0])
    }
    fn bool(&mut self) -> Result<bool, PhysicalRecordingReadError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(PhysicalRecordingReadError::InvalidChunk),
        }
    }
    fn u16(&mut self) -> Result<u16, PhysicalRecordingReadError> {
        Ok(u16::from_le_bytes(
            self.bytes(2)?.try_into().expect("fixed"),
        ))
    }
    fn u32(&mut self) -> Result<u32, PhysicalRecordingReadError> {
        Ok(u32::from_le_bytes(
            self.bytes(4)?.try_into().expect("fixed"),
        ))
    }
    fn u64(&mut self) -> Result<u64, PhysicalRecordingReadError> {
        Ok(u64::from_le_bytes(
            self.bytes(8)?.try_into().expect("fixed"),
        ))
    }
    fn option_u64(&mut self) -> Result<Option<u64>, PhysicalRecordingReadError> {
        match self.u8()? {
            0 => Ok(None),
            1 => Ok(Some(self.u64()?)),
            _ => Err(PhysicalRecordingReadError::InvalidManifest),
        }
    }
    fn done(&self) -> bool {
        self.at == self.bytes.len()
    }
}
fn read_magic(
    read: &mut Reader<'_>,
    magic: &[u8; 8],
    error: PhysicalRecordingReadError,
) -> Result<(), PhysicalRecordingReadError> {
    if read.bytes(8)? != magic {
        return Err(error);
    }
    Ok(())
}
fn read_version(
    read: &mut Reader<'_>,
    error: PhysicalRecordingReadError,
) -> Result<(), PhysicalRecordingReadError> {
    if read.u16()? != VERSION {
        return Err(error);
    }
    Ok(())
}
fn read_crc_end(
    read: &mut Reader<'_>,
    bytes: &[u8],
    error: PhysicalRecordingReadError,
) -> Result<(), PhysicalRecordingReadError> {
    let Some(checksum_start) = bytes.len().checked_sub(4) else {
        return Err(error);
    };
    if read.at != checksum_start {
        return Err(error);
    }
    let expected = u32::from_le_bytes(bytes[checksum_start..].try_into().expect("crc"));
    if crc32c(&bytes[..checksum_start]) != expected {
        return Err(error);
    }
    read.at = bytes.len();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ADAPTER: AdapterId = AdapterId::new(7);
    const CHANNEL: PhysicalChannelId = PhysicalChannelId::new(1);

    fn temp(label: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("cansim-physical-snapshot-{label}-{nonce}"))
    }

    fn metadata(sequence: u64) -> PhysicalEventMetadata {
        PhysicalEventMetadata::new(
            ADAPTER,
            CHANNEL,
            GatewayBootId::new(8),
            PhysicalConfigEpoch::new(9),
            GatewayStreamSequence::new(sequence),
            DeviceTimestamp::new(
                PhysicalTimeUs::new(100 + sequence),
                DeviceTimestampProvenance::HardwareCapture,
            ),
            HostReceiptTimeUs::new(1_000 + sequence),
        )
    }

    fn host_metadata() -> HostEventMetadata {
        HostEventMetadata::new(Some(metadata(1).scope()), HostReceiptTimeUs::new(2_000))
    }

    fn all_events() -> Vec<PhysicalGatewayEvent> {
        let classic =
            CanFrame::classic_data(CanIdentifier::standard(0x101).unwrap(), &[1, 2, 3]).unwrap();
        vec![
            PhysicalGatewayEvent::Capabilities(
                PhysicalAdapterCapabilities::new(metadata(1), 500_000, true, true).unwrap(),
            ),
            PhysicalGatewayEvent::CanFrameObserved(
                PhysicalCanFrameObserved::new(
                    metadata(2),
                    CanCapturePoint::AdapterBusCapture,
                    classic,
                )
                .unwrap(),
            ),
            PhysicalGatewayEvent::TxAccepted(PhysicalTxAccepted::new(
                metadata(3),
                CanTxId::new(10),
            )),
            PhysicalGatewayEvent::TxTerminalResult(PhysicalTxTerminalResult::new(
                metadata(4),
                CanTxId::new(10),
                PhysicalTxTerminalOutcome::ControllerReportedFailure(
                    PhysicalTxControllerFailure::NoAcknowledgement,
                ),
            )),
            PhysicalGatewayEvent::ControllerStateChanged(PhysicalControllerStateChanged::new(
                metadata(5),
                CanControllerState::ErrorPassive,
            )),
            PhysicalGatewayEvent::DataLoss(
                PhysicalDataLoss::new(
                    metadata(6),
                    PhysicalDataLossQuantity::Exact(2),
                    PhysicalDataLossReason::ReceiveOverflow,
                )
                .unwrap(),
            ),
            PhysicalGatewayEvent::ProtocolFault(GatewayProtocolFault::new(
                metadata(7),
                GatewayProtocolFaultKind::MalformedPacket,
            )),
            PhysicalGatewayEvent::Health(PhysicalGatewayHealth::new(
                metadata(8),
                GatewayHealthState::Degraded,
            )),
            PhysicalGatewayEvent::HostDataLoss(
                HostDataLoss::new(
                    host_metadata(),
                    PhysicalDataLossQuantity::Unknown,
                    HostDataLossReason::GatewaySequenceGap,
                )
                .unwrap(),
            ),
            PhysicalGatewayEvent::HostProtocolFault(HostProtocolFault::new(
                HostEventMetadata::new(None, HostReceiptTimeUs::new(2_001)),
                HostProtocolFaultKind::CorruptPacket,
            )),
            PhysicalGatewayEvent::HostTxTerminalResultUnknown(HostTxTerminalResultUnknown::new(
                host_metadata(),
                CanTxId::new(11),
            )),
            PhysicalGatewayEvent::HostGatewayDisconnected(HostGatewayDisconnected::new(
                host_metadata(),
            )),
        ]
    }

    fn snapshot(events: Vec<PhysicalGatewayEvent>, exhausted: bool) -> PhysicalHistorySnapshot {
        let facts = events
            .into_iter()
            .enumerate()
            .map(|(index, event)| {
                PhysicalHistoryFact::new(
                    PhysicalHistorySequence::from_recorded(index as u64 + 1).unwrap(),
                    event,
                )
            })
            .collect();
        PhysicalHistorySnapshot::new(
            PhysicalHistorySource::FakeGatewayTest {
                adapter: ADAPTER,
                channel: CHANNEL,
            },
            facts,
            exhausted,
        )
    }

    #[test]
    fn exhaustive_current_event_variants_round_trip_without_inventing_gateway_metadata() {
        let snapshot = snapshot(all_events(), false);
        let directory = temp("all-events");
        save_physical_snapshot(&directory, RecordingId::new(41), &snapshot).unwrap();
        let reader = PhysicalRecordingReader::open(&directory).unwrap();
        assert_eq!(reader.snapshot(), &snapshot);
        assert!(matches!(
            reader.recovery().disposition(),
            PhysicalRecordingDisposition::Finalized { fact_count: 12, .. }
        ));
        assert!(
            reader.snapshot().facts()[9]
                .event()
                .gateway_metadata()
                .is_none()
        );
        assert!(
            reader.snapshot().facts()[9]
                .event()
                .host_metadata()
                .unwrap()
                .last_known_scope()
                .is_none()
        );
        fs::remove_dir_all(directory).unwrap();
    }

    fn host_fault_reasons() -> Vec<PhysicalGatewayEvent> {
        use HostProtocolFaultKind::*;
        [
            CorruptPacket,
            PacketFramingInvalid,
            PacketCrcMismatch,
            PacketTooLarge,
            PacketLengthInvalid,
            UnsupportedPacketEnvelope,
            EventBeforeCapabilities,
            UnexpectedPacketType,
            UnexpectedCapabilities,
            CapabilityRequestMismatch,
            InvalidCapabilityPayload,
            InvalidEventPayload,
            ScopeMismatch,
            NonAdvancingSequence,
        ]
        .into_iter()
        .enumerate()
        .map(|(index, kind)| {
            PhysicalGatewayEvent::HostProtocolFault(HostProtocolFault::new(
                HostEventMetadata::new(None, HostReceiptTimeUs::new(index as u64)),
                kind,
            ))
        })
        .collect()
    }

    #[test]
    fn host_fault_reasons_round_trip_snapshot_without_reclassifying_legacy_tag() {
        let snapshot = snapshot(host_fault_reasons(), false);
        let directory = temp("fault-reasons");
        save_physical_snapshot(&directory, RecordingId::new(42), &snapshot).unwrap();
        let reader = PhysicalRecordingReader::open(&directory).unwrap();
        assert_eq!(reader.snapshot(), &snapshot);
        // Tag 1 remains the old opaque cause, not one of the new explanations.
        let mut encoded = Vec::new();
        encode_event(&mut encoded, snapshot.facts()[0].event());
        assert_eq!(encoded.last(), Some(&1));
        *encoded.last_mut().unwrap() = 255;
        assert!(matches!(
            decode_event(&encoded),
            Err(PhysicalRecordingReadError::InvalidChunk)
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn host_fault_reasons_round_trip_incremental_stream_with_stable_tags() {
        use cansim_physical::recording::{
            PhysicalRecordingContext, PhysicalRecordingSink, PhysicalRecordingSinkResult,
        };
        let snapshot = snapshot(host_fault_reasons(), false);
        let directory = temp("stream-fault-reasons");
        let context = PhysicalRecordingContext {
            recording_id: RecordingId::new(43),
            source: snapshot.source(),
        };
        let mut writer = PhysicalStreamWriter::create(&directory, context).unwrap();
        for (index, fact) in snapshot.facts().iter().enumerate() {
            let mut encoded = Vec::new();
            encode_event(&mut encoded, fact.event());
            assert_eq!(encoded.last(), Some(&(index as u8 + 1)));
            assert!(matches!(
                writer.append(context, fact),
                PhysicalRecordingSinkResult::Accepted
            ));
        }
        assert!(matches!(
            writer.finish(context, snapshot.facts().len() as u64),
            PhysicalRecordingSinkResult::Accepted
        ));
        let reader = PhysicalStreamRecordingReader::open(&directory).unwrap();
        assert_eq!(reader.context(), context);
        assert_eq!(reader.facts(), snapshot.facts());
        assert!(matches!(
            reader.disposition(),
            PhysicalRecordingDisposition::Finalized { fact_count: 14, .. }
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn live_esp32_source_round_trips_without_becoming_fake_evidence() {
        let snapshot = PhysicalHistorySnapshot::new(
            PhysicalHistorySource::LiveEsp32Gateway {
                adapter: ADAPTER,
                channel: CHANNEL,
            },
            Vec::new(),
            false,
        );
        let directory = temp("live-source");
        save_physical_snapshot(&directory, RecordingId::new(42), &snapshot).unwrap();
        let reader = PhysicalRecordingReader::open(&directory).unwrap();
        assert_eq!(reader.snapshot(), &snapshot);
    }

    #[test]
    fn source_exhaustion_is_preserved_even_when_artifact_finalizes() {
        let directory = temp("exhausted");
        save_physical_snapshot(
            &directory,
            RecordingId::new(42),
            &snapshot(all_events(), true),
        )
        .unwrap();
        let reader = PhysicalRecordingReader::open(&directory).unwrap();
        assert!(matches!(
            reader.recovery().disposition(),
            PhysicalRecordingDisposition::Finalized { .. }
        ));
        assert!(reader.recovery().source_history_exhausted());
        assert!(reader.snapshot().history_exhausted());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn foreign_same_sequence_chunk_is_rejected_instead_of_becoming_a_prefix_or_loss_claim() {
        let first = temp("first");
        let second = temp("second");
        save_physical_snapshot(&first, RecordingId::new(51), &snapshot(all_events(), false))
            .unwrap();
        save_physical_snapshot(
            &second,
            RecordingId::new(52),
            &snapshot(all_events(), false),
        )
        .unwrap();
        fs::copy(
            second.join(CHUNKS_DIRECTORY).join(chunk_name(2)),
            first.join(CHUNKS_DIRECTORY).join(chunk_name(2)),
        )
        .unwrap();
        assert!(matches!(
            PhysicalRecordingReader::open(&first),
            Err(PhysicalRecordingReadError::RecordingIdentityMismatch)
        ));
        fs::remove_dir_all(first).unwrap();
        fs::remove_dir_all(second).unwrap();
    }

    #[test]
    fn missing_middle_chunk_exposes_only_prior_verified_prefix_and_never_finalizes() {
        let directory = temp("prefix");
        save_physical_snapshot(
            &directory,
            RecordingId::new(61),
            &snapshot(all_events(), false),
        )
        .unwrap();
        fs::remove_file(directory.join(CHUNKS_DIRECTORY).join(chunk_name(5))).unwrap();
        let reader = PhysicalRecordingReader::open(&directory).unwrap();
        assert!(matches!(
            reader.recovery().disposition(),
            PhysicalRecordingDisposition::RecoverableUncleanPrefix {
                verified_through: Some(4),
                fact_count: 4
            }
        ));
        assert_eq!(reader.snapshot().facts().len(), 4);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn changed_valid_chunk_breaks_manifest_finalization() {
        let first = temp("integrity-first");
        let second = temp("integrity-second");
        save_physical_snapshot(&first, RecordingId::new(71), &snapshot(all_events(), false))
            .unwrap();
        let mut changed = all_events();
        changed[0] = PhysicalGatewayEvent::Capabilities(
            PhysicalAdapterCapabilities::new(metadata(1), 250_000, true, false).unwrap(),
        );
        save_physical_snapshot(&second, RecordingId::new(71), &snapshot(changed, false)).unwrap();
        fs::copy(
            second.join(CHUNKS_DIRECTORY).join(chunk_name(1)),
            first.join(CHUNKS_DIRECTORY).join(chunk_name(1)),
        )
        .unwrap();
        let reader = PhysicalRecordingReader::open(&first).unwrap();
        assert!(matches!(
            reader.recovery().disposition(),
            PhysicalRecordingDisposition::RecoverableUncleanPrefix { .. }
        ));
        fs::remove_dir_all(first).unwrap();
        fs::remove_dir_all(second).unwrap();
    }

    #[test]
    fn writer_rejects_foreign_source_and_reader_pages_after_removal() {
        let directory = temp("source-and-memory");
        let mut events = all_events();
        events[0] = PhysicalGatewayEvent::Capabilities(
            PhysicalAdapterCapabilities::new(
                PhysicalEventMetadata::new(
                    AdapterId::new(99),
                    CHANNEL,
                    GatewayBootId::new(8),
                    PhysicalConfigEpoch::new(9),
                    GatewayStreamSequence::new(1),
                    DeviceTimestamp::new(
                        PhysicalTimeUs::new(101),
                        DeviceTimestampProvenance::HardwareCapture,
                    ),
                    HostReceiptTimeUs::new(1001),
                ),
                500_000,
                true,
                false,
            )
            .unwrap(),
        );
        assert!(matches!(
            save_physical_snapshot(&directory, RecordingId::new(72), &snapshot(events, false)),
            Err(PhysicalSnapshotWriterError::SourceMismatch)
        ));
        let valid = temp("memory-page");
        save_physical_snapshot(&valid, RecordingId::new(73), &snapshot(all_events(), false))
            .unwrap();
        let reader = PhysicalRecordingReader::open(&valid).unwrap();
        fs::remove_dir_all(&valid).unwrap();
        assert_eq!(reader.page_from(1, 1).unwrap().len(), 1);
    }

    #[test]
    fn oversized_header_is_rejected_before_reading() {
        let directory = temp("oversized");
        fs::create_dir(&directory).unwrap();
        fs::write(directory.join(HEADER_NAME), vec![0_u8; 129]).unwrap();
        assert!(matches!(
            PhysicalRecordingReader::open(&directory),
            Err(PhysicalRecordingReadError::BoundsExceeded)
        ));
        fs::remove_dir_all(directory).unwrap();
    }
}
