//! Finite RX persistence and offline history. A recorded Ready owns no connection.
use crate::{RxSessionV2Receipt, RxSessionV2Record};
pub use cansim_physical::session_v2_recording::{
    RxSessionV2Archive, RxSessionV2ArchiveOrigin, RxSessionV2ArchivePage,
    RxSessionV2ArchiveRecovery, RxSessionV2ArchiveSource, RxSessionV2Summary,
};
use std::{io, path::Path};

/// Post-close export only; does not extend the finite owner's retention or
/// provide durability while it is running.
pub fn save_rx_session_v2_archive(
    path: impl AsRef<Path>,
    source: RxSessionV2ArchiveSource,
    receipt: &RxSessionV2Receipt,
) -> io::Result<()> {
    cansim_recording_local::save_rx_v2_archive(path, source, receipt)
}
/// Returns immutable historical data, never a live session or authority token.
pub fn open_rx_session_v2_archive(path: impl AsRef<Path>) -> io::Result<RxSessionV2Archive> {
    cansim_recording_local::read_rx_v2_archive(path)
}

/// Bounded offline records with full-prefix integrity metadata. This scans the
/// finite file; it neither opens a source nor provides an indexed time query.
pub fn open_rx_session_v2_archive_page(
    path: impl AsRef<Path>,
    start_record: usize,
    limit: usize,
) -> io::Result<RxSessionV2ArchivePage> {
    cansim_recording_local::read_rx_v2_archive_page(path, start_record, limit)
}

/// Finite recording only; the caller still owns capture, polling and Stop.
/// Create before opening a source, append settled evidence after each owner
/// operation, and cease composition on the first storage refusal. This is a
/// synchronous low-rate seam, not a background/long-running recording worker.
#[derive(Debug)]
pub struct RxSessionV2Recording {
    writer: cansim_recording_local::RxSessionV2StreamWriter,
    source: RxSessionV2ArchiveSource,
    finished: bool,
}
impl RxSessionV2Recording {
    pub fn create(path: impl AsRef<Path>, source: RxSessionV2ArchiveSource) -> io::Result<Self> {
        Ok(Self {
            writer: cansim_recording_local::RxSessionV2StreamWriter::create(path, source)?,
            source,
            finished: false,
        })
    }
    #[must_use]
    pub const fn source(&self) -> RxSessionV2ArchiveSource {
        self.source
    }
    pub fn is_fresh(&self) -> bool {
        !self.finished && self.acknowledged_records() == 0 && self.first_failure().is_none()
    }
    pub fn append(&mut self, record: &RxSessionV2Record) -> io::Result<()> {
        self.writer.append(record)
    }
    pub fn finish(&mut self, receipt: &RxSessionV2Receipt) -> io::Result<()> {
        self.writer.finish(receipt)?;
        self.finished = true;
        Ok(())
    }
    #[must_use]
    pub const fn acknowledged_records(&self) -> usize {
        self.writer.acknowledged_records()
    }
    #[must_use]
    pub fn first_failure(&self) -> Option<&str> {
        self.writer.first_failure()
    }
}
