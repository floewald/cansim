//! Application-owned facade; synchronous finite storage only, never dispatch.
pub use cansim_physical::guarded_audit_v1::*;
pub use cansim_recording_local::{GuardedAuditAckV1, GuardedAuditWriterIdV1};
use std::{io, path::Path};

pub struct GuardedAuditRecordingV1(cansim_recording_local::GuardedAuditWriterV1);
impl GuardedAuditRecordingV1 {
    pub fn context(&self) -> GuardedAuditContextV1 {
        self.0.context()
    }
    pub fn writer_id(&self) -> GuardedAuditWriterIdV1 {
        self.0.writer_id()
    }
    pub fn is_fresh(&self) -> bool {
        self.0.is_fresh()
    }
    /// Preflight storage before any future source/control readiness. This does
    /// not attach audit to a session or replace its permission/fault policy.
    pub fn create(path: impl AsRef<Path>, context: GuardedAuditContextV1) -> io::Result<Self> {
        Ok(Self(cansim_recording_local::GuardedAuditWriterV1::create(
            path, context,
        )?))
    }
    pub fn append(&mut self, entry: &GuardedAuditEntryV1) -> io::Result<GuardedAuditAckV1> {
        self.0.append(entry)
    }
    pub fn finish(&mut self, close: GuardedAuditCloseV1) -> io::Result<()> {
        self.0.finish(close)
    }
    pub fn acknowledged_entries(&self) -> usize {
        self.0.acknowledged_entries()
    }
    pub fn first_failure(&self) -> Option<&str> {
        self.0.first_failure()
    }
}
/// Historical prefix, not a resumed writer, persistence ACK or live grant.
pub fn open_guarded_audit_v1(path: impl AsRef<Path>) -> io::Result<GuardedAuditArchiveV1> {
    cansim_recording_local::read_guarded_audit_v1(path)
}
