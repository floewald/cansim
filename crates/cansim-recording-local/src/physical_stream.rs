//! Private incremental physical container, sharing snapshot-v1's chunk codec.
//! File sync is not a promise of directory-entry persistence or bus completeness.

use std::error::Error;
use std::fmt;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use super::{
    MAX_EVENT_BYTES, PhysicalHistoryFact, PhysicalRecordingDisposition, PhysicalRecordingReadError,
    PhysicalSnapshotWriterError, Reader, RecordingId, VERSION, append_crc, chunk_name,
    content_bytes, crc32c, crc32c_pair, decode_source, encode_chunk, encode_source,
    event_matches_source, parse_chunk, put_u16, put_u32, put_u64, read_crc_end, read_magic,
    read_version, write_verify_sync,
};
use cansim_physical::recording::{
    PhysicalRecordingContext, PhysicalRecordingSink, PhysicalRecordingSinkResult,
};

const HEADER_NAME: &str = "physical_stream_header.v1";
const CHUNKS_DIRECTORY: &str = "physical_stream_chunks";
const MANIFEST_NAME: &str = "physical_stream_manifest.v1";
const PENDING_NAME: &str = "physical_stream_pending.v1";
const HEADER_MAGIC: &[u8; 8] = b"CSPSH001";
const MANIFEST_MAGIC: &[u8; 8] = b"CSPSM001";

/// Low-rate artifact bound, not an unlimited/high-throughput recorder claim.
pub const MAX_PHYSICAL_STREAM_FACTS: usize = 4096;

#[derive(Debug)]
pub enum PhysicalStreamWriterError {
    DirectoryAlreadyExists(PathBuf),
    InvalidState,
    ContextMismatch,
    SourceMismatch,
    NonContiguousSequence,
    FactLimitReached,
    FinishCountMismatch,
    Io(std::io::Error),
    ArtifactWrite(PhysicalSnapshotWriterError),
}

impl fmt::Display for PhysicalStreamWriterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DirectoryAlreadyExists(path) => write!(
                f,
                "physical stream output already exists: {}",
                path.display()
            ),
            Self::InvalidState => write!(f, "physical stream writer is no longer open"),
            Self::ContextMismatch => write!(f, "physical stream recording context mismatch"),
            Self::SourceMismatch => write!(f, "physical stream fact source mismatch"),
            Self::NonContiguousSequence => {
                write!(f, "physical stream append order is not contiguous")
            }
            Self::FactLimitReached => write!(f, "physical stream artifact fact limit reached"),
            Self::FinishCountMismatch => write!(
                f,
                "physical stream finish count differs from acknowledged facts"
            ),
            Self::Io(error) => write!(f, "physical stream filesystem error: {error}"),
            Self::ArtifactWrite(error) => {
                write!(f, "physical stream artifact write failed: {error}")
            }
        }
    }
}
impl Error for PhysicalStreamWriterError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::ArtifactWrite(error) => Some(error),
            _ => None,
        }
    }
}

/// Single-owner append-only sink. Drop deliberately leaves an unclean artifact.
pub struct PhysicalStreamWriter {
    directory: PathBuf,
    context: PhysicalRecordingContext,
    count: u64,
    header_integrity: u32,
    integrity: u32,
    open: bool,
}

impl PhysicalStreamWriter {
    /// Creates new files only; callers must create/select the parent directory.
    /// A creation failure may leave a partial artifact, never a clean manifest.
    pub fn create(
        directory: impl Into<PathBuf>,
        context: PhysicalRecordingContext,
    ) -> Result<Self, PhysicalStreamWriterError> {
        let directory = directory.into();
        fs::create_dir(&directory).map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                PhysicalStreamWriterError::DirectoryAlreadyExists(directory.clone())
            } else {
                PhysicalStreamWriterError::Io(error)
            }
        })?;
        fs::create_dir(directory.join(CHUNKS_DIRECTORY)).map_err(PhysicalStreamWriterError::Io)?;
        let header = encode_header(context);
        write_verify_sync(&directory.join(HEADER_NAME), &header, true)
            .map_err(PhysicalStreamWriterError::ArtifactWrite)?;
        // Presence alone is protective: a damaged marker must not make an
        // interrupted attempt appear clean. It is removed only after finish.
        write_verify_sync(&directory.join(PENDING_NAME), &header, true)
            .map_err(PhysicalStreamWriterError::ArtifactWrite)?;
        let integrity = crc32c(content_bytes(&header));
        Ok(Self {
            directory,
            context,
            count: 0,
            header_integrity: integrity,
            integrity,
            open: true,
        })
    }

    fn reject(
        &mut self,
        error: PhysicalStreamWriterError,
    ) -> PhysicalRecordingSinkResult<PhysicalStreamWriterError> {
        self.open = false;
        PhysicalRecordingSinkResult::Rejected(error)
    }

    fn uncertain(
        &mut self,
        error: PhysicalStreamWriterError,
    ) -> PhysicalRecordingSinkResult<PhysicalStreamWriterError> {
        // Even a failed create-new is conservatively terminal here. A partial
        // write/read-back/sync can have left bytes; never retry or overwrite.
        self.open = false;
        PhysicalRecordingSinkResult::Indeterminate(error)
    }
}

impl PhysicalRecordingSink for PhysicalStreamWriter {
    type Error = PhysicalStreamWriterError;

    fn append(
        &mut self,
        context: PhysicalRecordingContext,
        fact: &PhysicalHistoryFact,
    ) -> PhysicalRecordingSinkResult<Self::Error> {
        if !self.open {
            return self.reject(PhysicalStreamWriterError::InvalidState);
        }
        if context != self.context {
            return self.reject(PhysicalStreamWriterError::ContextMismatch);
        }
        if !event_matches_source(fact.event(), context.source) {
            return self.reject(PhysicalStreamWriterError::SourceMismatch);
        }
        if self.count == MAX_PHYSICAL_STREAM_FACTS as u64 {
            return self.reject(PhysicalStreamWriterError::FactLimitReached);
        }
        let sequence = self.count + 1;
        if fact.append_sequence().value() != sequence {
            return self.reject(PhysicalStreamWriterError::NonContiguousSequence);
        }
        let bytes = match encode_chunk(context.recording_id, fact) {
            Ok(bytes) => bytes,
            Err(error) => return self.reject(PhysicalStreamWriterError::ArtifactWrite(error)),
        };
        let path = self
            .directory
            .join(CHUNKS_DIRECTORY)
            .join(chunk_name(sequence));
        if let Err(error) = write_verify_sync(&path, &bytes, true) {
            return self.uncertain(PhysicalStreamWriterError::ArtifactWrite(error));
        }
        self.integrity = crc32c_pair(self.integrity, crc32c(content_bytes(&bytes)));
        self.count = sequence;
        PhysicalRecordingSinkResult::Accepted
    }

    fn finish(
        &mut self,
        context: PhysicalRecordingContext,
        fact_count: u64,
    ) -> PhysicalRecordingSinkResult<Self::Error> {
        if !self.open {
            return self.reject(PhysicalStreamWriterError::InvalidState);
        }
        if context != self.context {
            return self.reject(PhysicalStreamWriterError::ContextMismatch);
        }
        if fact_count != self.count {
            return self.reject(PhysicalStreamWriterError::FinishCountMismatch);
        }
        let manifest = encode_manifest(
            context.recording_id,
            self.header_integrity,
            self.count,
            self.integrity,
        );
        if let Err(error) = write_verify_sync(&self.directory.join(MANIFEST_NAME), &manifest, true)
        {
            return self.uncertain(PhysicalStreamWriterError::ArtifactWrite(error));
        }
        if let Err(error) = fs::remove_file(self.directory.join(PENDING_NAME)) {
            return self.uncertain(PhysicalStreamWriterError::Io(error));
        }
        self.open = false;
        PhysicalRecordingSinkResult::Accepted
    }
}

/// Bounded immutable offline evidence, not live freshness or a replay capability.
#[derive(Debug, Clone)]
pub struct PhysicalStreamRecordingReader {
    context: PhysicalRecordingContext,
    disposition: PhysicalRecordingDisposition,
    facts: Vec<PhysicalHistoryFact>,
}

impl PhysicalStreamRecordingReader {
    pub fn open(directory: impl AsRef<Path>) -> Result<Self, PhysicalRecordingReadError> {
        let directory = directory.as_ref();
        let header = read_file_bounded(&directory.join(HEADER_NAME), 64)?;
        let context = parse_header(&header)?;
        let header_integrity = crc32c(content_bytes(&header));
        let (entry_count, valid_inventory) = inventory(&directory.join(CHUNKS_DIRECTORY))?;
        let mut facts = Vec::new();
        let mut integrity = header_integrity;
        // Local order is authoritative; never splice a later chunk over a gap.
        for sequence in 1..=MAX_PHYSICAL_STREAM_FACTS as u64 {
            let path = directory.join(CHUNKS_DIRECTORY).join(chunk_name(sequence));
            let Ok(bytes) = read_file_bounded(&path, MAX_EVENT_BYTES + 64) else {
                break;
            };
            let Ok(fact) = parse_chunk(&bytes, context.recording_id) else {
                break;
            };
            if fact.append_sequence().value() != sequence
                || !event_matches_source(fact.event(), context.source)
            {
                break;
            }
            integrity = crc32c_pair(integrity, crc32c(content_bytes(&bytes)));
            facts.push(fact);
        }
        let count = facts.len() as u64;
        let manifest_matches = read_file_bounded(&directory.join(MANIFEST_NAME), 64)
            .ok()
            .and_then(|bytes| parse_manifest(&bytes).ok())
            == Some((context.recording_id, header_integrity, count, integrity));
        // Check all entries, not only the scanned prefix. Otherwise a valid
        // manifest for N facts could hide additional chunks after a missing N+1.
        let pending = fs::symlink_metadata(directory.join(PENDING_NAME));
        let pending_absent = match pending {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
            Err(error) => return Err(PhysicalRecordingReadError::Io(error)),
            Ok(_) => false,
        };
        let final_sequence = facts.last().map(|f| f.append_sequence().value());
        let disposition = if valid_inventory
            && entry_count == facts.len()
            && manifest_matches
            && pending_absent
        {
            PhysicalRecordingDisposition::Finalized {
                final_sequence,
                fact_count: count,
            }
        } else {
            PhysicalRecordingDisposition::RecoverableUncleanPrefix {
                verified_through: final_sequence,
                fact_count: count,
            }
        };
        Ok(Self {
            context,
            disposition,
            facts,
        })
    }

    #[must_use]
    pub const fn context(&self) -> PhysicalRecordingContext {
        self.context
    }
    #[must_use]
    pub const fn disposition(&self) -> PhysicalRecordingDisposition {
        self.disposition
    }
    #[must_use]
    pub fn facts(&self) -> &[PhysicalHistoryFact] {
        &self.facts
    }

    pub fn page_from(
        &self,
        first_sequence: u64,
        limit: usize,
    ) -> Result<&[PhysicalHistoryFact], PhysicalRecordingReadError> {
        if !(1..=256).contains(&limit) {
            return Err(PhysicalRecordingReadError::InvalidLimit);
        }
        if first_sequence == 0 || first_sequence > self.facts.len() as u64 + 1 {
            return Err(PhysicalRecordingReadError::SequenceOutsideSnapshot);
        }
        let start = (first_sequence - 1) as usize;
        Ok(&self.facts[start..start.saturating_add(limit).min(self.facts.len())])
    }
}

fn encode_header(context: PhysicalRecordingContext) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(HEADER_MAGIC);
    put_u16(&mut out, VERSION);
    put_u64(&mut out, context.recording_id.value());
    encode_source(&mut out, context.source);
    put_u32(&mut out, MAX_PHYSICAL_STREAM_FACTS as u32);
    append_crc(&mut out);
    out
}

fn parse_header(bytes: &[u8]) -> Result<PhysicalRecordingContext, PhysicalRecordingReadError> {
    let mut read = Reader::new(bytes);
    read_magic(
        &mut read,
        HEADER_MAGIC,
        PhysicalRecordingReadError::InvalidHeader,
    )?;
    read_version(&mut read, PhysicalRecordingReadError::InvalidHeader)?;
    let context = PhysicalRecordingContext {
        recording_id: RecordingId::new(read.u64()?),
        source: decode_source(&mut read)?,
    };
    if read.u32()? != MAX_PHYSICAL_STREAM_FACTS as u32 {
        return Err(PhysicalRecordingReadError::BoundsExceeded);
    }
    read_crc_end(&mut read, bytes, PhysicalRecordingReadError::InvalidHeader)?;
    Ok(context)
}

fn encode_manifest(id: RecordingId, header_integrity: u32, count: u64, integrity: u32) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MANIFEST_MAGIC);
    put_u16(&mut out, VERSION);
    put_u64(&mut out, id.value());
    put_u32(&mut out, header_integrity);
    put_u64(&mut out, count);
    put_u32(&mut out, integrity);
    append_crc(&mut out);
    out
}

fn parse_manifest(
    bytes: &[u8],
) -> Result<(RecordingId, u32, u64, u32), PhysicalRecordingReadError> {
    let mut read = Reader::new(bytes);
    read_magic(
        &mut read,
        MANIFEST_MAGIC,
        PhysicalRecordingReadError::InvalidManifest,
    )?;
    read_version(&mut read, PhysicalRecordingReadError::InvalidManifest)?;
    let result = (
        RecordingId::new(read.u64()?),
        read.u32()?,
        read.u64()?,
        read.u32()?,
    );
    read_crc_end(
        &mut read,
        bytes,
        PhysicalRecordingReadError::InvalidManifest,
    )?;
    Ok(result)
}

fn read_file_bounded(path: &Path, maximum: usize) -> Result<Vec<u8>, PhysicalRecordingReadError> {
    if !fs::symlink_metadata(path)
        .map_err(PhysicalRecordingReadError::Io)?
        .is_file()
    {
        return Err(PhysicalRecordingReadError::InvalidChunk);
    }
    let mut bytes = Vec::new();
    // Bound the read itself, not just a preceding stat: size can change between
    // metadata inspection and reading. This is not protection against all races.
    File::open(path)
        .map_err(PhysicalRecordingReadError::Io)?
        .take(maximum as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(PhysicalRecordingReadError::Io)?;
    if bytes.len() > maximum {
        return Err(PhysicalRecordingReadError::BoundsExceeded);
    }
    Ok(bytes)
}

fn inventory(directory: &Path) -> Result<(usize, bool), PhysicalRecordingReadError> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok((0, false)),
        Err(error) => return Err(PhysicalRecordingReadError::Io(error)),
    };
    let mut count = 0;
    let mut valid = true;
    for entry in entries {
        count += 1;
        if count > MAX_PHYSICAL_STREAM_FACTS {
            return Err(PhysicalRecordingReadError::BoundsExceeded);
        }
        let entry = entry.map_err(PhysicalRecordingReadError::Io)?;
        let name = entry.file_name();
        let sequence = name
            .to_str()
            .and_then(|n| n.strip_suffix(".chunk.v1"))
            .and_then(|n| n.parse::<u64>().ok());
        valid &= sequence.is_some_and(|s| {
            s > 0
                && s <= MAX_PHYSICAL_STREAM_FACTS as u64
                && name == std::ffi::OsStr::new(&chunk_name(s))
        }) && entry
            .file_type()
            .map_err(PhysicalRecordingReadError::Io)?
            .is_file();
    }
    Ok((count, valid))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_core::AdapterId;
    use cansim_physical::{
        HostEventMetadata, HostGatewayDisconnected, HostReceiptTimeUs, PhysicalChannelId,
        PhysicalGatewayEvent, PhysicalHistorySequence, PhysicalHistorySource,
    };

    fn context() -> PhysicalRecordingContext {
        PhysicalRecordingContext {
            recording_id: RecordingId::new(1),
            source: PhysicalHistorySource::FakeGatewayTest {
                adapter: AdapterId::new(1),
                channel: PhysicalChannelId::new(0),
            },
        }
    }

    #[test]
    fn artifact_count_limit_rejects_before_any_filesystem_call() {
        // Inject the already-full counter instead of writing/syncing thousands
        // of chunks merely to exercise this deterministic pre-write guard.
        let mut writer = PhysicalStreamWriter {
            directory: PathBuf::new(),
            context: context(),
            count: MAX_PHYSICAL_STREAM_FACTS as u64,
            header_integrity: 0,
            integrity: 0,
            open: true,
        };
        let fact = PhysicalHistoryFact::new(
            PhysicalHistorySequence::from_recorded(MAX_PHYSICAL_STREAM_FACTS as u64 + 1).unwrap(),
            PhysicalGatewayEvent::HostGatewayDisconnected(HostGatewayDisconnected::new(
                HostEventMetadata::new(None, HostReceiptTimeUs::new(1)),
            )),
        );
        assert!(matches!(
            writer.append(context(), &fact),
            PhysicalRecordingSinkResult::Rejected(PhysicalStreamWriterError::FactLimitReached)
        ));
        assert!(!writer.open);
    }

    #[test]
    fn valid_crc_cannot_admit_an_unsupported_header_bound() {
        let mut header = encode_header(context());
        let bound_offset = header.len() - 8;
        header[bound_offset..bound_offset + 4]
            .copy_from_slice(&(MAX_PHYSICAL_STREAM_FACTS as u32 + 1).to_le_bytes());
        header.truncate(header.len() - 4);
        append_crc(&mut header);
        assert!(matches!(
            parse_header(&header),
            Err(PhysicalRecordingReadError::BoundsExceeded)
        ));
    }
}
