//! Passive imported evidence. External direction labels are not transport receipts.
use cansim_core::CanFrame;
use sha2::{Digest, Sha256};

pub const MAX_TRACE_SOURCE_BYTES: usize = 32768;
pub const MAX_TRACE_FRAMES: usize = 64;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceDirection {
    Rx,
    Tx,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceSource {
    Line(usize),
    BinaryHeader {
        byte_offset: usize,
    },
    ContainerObject {
        container_file_offset: usize,
        uncompressed_offset: usize,
        object_index: usize,
    },
}
impl TraceSource {
    pub fn text_line(&self) -> Option<usize> {
        if let Self::Line(line) = self {
            Some(*line)
        } else {
            None
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceRecord {
    pub source: TraceSource,
    pub at_ns: u64,
    pub channel: u16,
    pub direction: TraceDirection,
    pub frame: CanFrame,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceLoss {
    pub source: TraceSource,
    pub description: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCanTrace {
    pub records: Vec<TraceRecord>,
    pub losses: Vec<TraceLoss>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedCanTrace {
    pub profile: &'static str,
    pub source_digest: String,
    pub records: Vec<TraceRecord>,
    pub losses: Vec<TraceLoss>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanTraceExport {
    pub document: String,
    pub source_digest: String,
    pub losses: Vec<TraceLoss>,
    pub synthetic_metadata: bool,
}
/// Outward format adapters implement this inward port. No filesystem or live owner.
pub trait CanTraceCodec {
    fn profile(&self) -> &'static str;
    fn read(&self, source: &str) -> Result<ParsedCanTrace, String>;
    fn write_frames(&self, frames: &[TraceRecord]) -> Result<String, String>;
}
pub fn inspect_can_trace(
    codec: &dyn CanTraceCodec,
    source: &str,
) -> Result<ImportedCanTrace, String> {
    if source.len() > MAX_TRACE_SOURCE_BYTES {
        return Err("trace exceeds 32768 UTF-8 bytes".into());
    }
    let parsed = codec.read(source)?;
    if parsed.records.len() > MAX_TRACE_FRAMES {
        return Err("trace exceeds 64 frames".into());
    }
    Ok(ImportedCanTrace {
        profile: codec.profile(),
        source_digest: format!("{:x}", Sha256::digest(source.as_bytes())),
        records: parsed.records,
        losses: parsed.losses,
    })
}
pub fn export_can_trace(
    codec: &dyn CanTraceCodec,
    source: &str,
    accept_metadata_loss: bool,
) -> Result<CanTraceExport, String> {
    // Reparse the immutable source: an export cannot accidentally use a stale UI selection.
    let trace = inspect_can_trace(codec, source)?;
    if !accept_metadata_loss && !trace.losses.is_empty() {
        return Err(
            "frames-only export omits metadata; inspect losses and explicitly accept them".into(),
        );
    }
    let document = codec.write_frames(&trace.records)?;
    if document.len() > MAX_TRACE_SOURCE_BYTES {
        return Err("export exceeds bounded document size".into());
    }
    Ok(CanTraceExport {
        document,
        source_digest: trace.source_digest,
        losses: trace.losses,
        synthetic_metadata: true,
    })
}

pub trait BinaryCanTraceCodec {
    fn profile(&self) -> &'static str;
    fn read(&self, source: &[u8]) -> Result<ParsedCanTrace, String>;
    fn write_frames(&self, frames: &[TraceRecord]) -> Result<Vec<u8>, String>;
}
pub struct BinaryCanTraceExport {
    pub document: Vec<u8>,
    pub source_digest: String,
    pub losses: Vec<TraceLoss>,
    pub synthetic_metadata: bool,
}
pub fn inspect_binary_can_trace(
    codec: &dyn BinaryCanTraceCodec,
    source: &[u8],
) -> Result<ImportedCanTrace, String> {
    if source.len() > MAX_TRACE_SOURCE_BYTES {
        return Err("binary trace exceeds 32768 bytes".into());
    }
    let parsed = codec.read(source)?;
    if parsed.records.len() > MAX_TRACE_FRAMES {
        return Err("trace exceeds 64 frames".into());
    }
    Ok(ImportedCanTrace {
        profile: codec.profile(),
        source_digest: format!("{:x}", Sha256::digest(source)),
        records: parsed.records,
        losses: parsed.losses,
    })
}
pub fn export_binary_can_trace(
    codec: &dyn BinaryCanTraceCodec,
    source: &[u8],
    accept_metadata_loss: bool,
) -> Result<BinaryCanTraceExport, String> {
    let trace = inspect_binary_can_trace(codec, source)?;
    if !accept_metadata_loss && !trace.losses.is_empty() {
        return Err("inspect and explicitly accept frames-only metadata losses".into());
    }
    let document = codec.write_frames(&trace.records)?;
    if document.len() > MAX_TRACE_SOURCE_BYTES {
        return Err("binary export exceeds 32768 bytes".into());
    }
    Ok(BinaryCanTraceExport {
        document,
        source_digest: trace.source_digest,
        losses: trace.losses,
        synthetic_metadata: true,
    })
}
