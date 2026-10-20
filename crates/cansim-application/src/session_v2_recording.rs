//! Finite RX persistence and offline history. A recorded Ready owns no connection.
use crate::{RxSessionV2Receipt, RxSessionV2Record};
use cansim_physical::recording_size::{RecordingSizePolicy, RecordingSizeStopReason};
pub use cansim_physical::session_v2_recording::{
    RxSessionV2Archive, RxSessionV2ArchiveOrigin, RxSessionV2ArchivePage,
    RxSessionV2ArchiveRecovery, RxSessionV2ArchiveSource, RxSessionV2Summary,
};
use cansim_recording_local::{
    RxSessionV2SegmentedWriter, SegmentedAppendOutcome, SegmentedRecordProducer,
    SegmentedTerminalCommitment,
};
use std::{io, path::Path};

/// Growing RX sink; attachment and lifetime still belong to the source owner.
pub struct GrowingRxSessionV2Recording {
    writer: RxSessionV2SegmentedWriter,
    source: RxSessionV2ArchiveSource,
}
impl GrowingRxSessionV2Recording {
    pub fn create(
        directory: impl AsRef<Path>,
        run_id: [u8; 16],
        source: RxSessionV2ArchiveSource,
        policy: RecordingSizePolicy,
    ) -> io::Result<Self> {
        Ok(Self {
            writer: RxSessionV2SegmentedWriter::create_growing(directory, run_id, source, policy)?,
            source,
        })
    }
}
impl crate::RxSessionV2RecordingSink for GrowingRxSessionV2Recording {
    fn source(&self) -> Option<RxSessionV2ArchiveSource> {
        Some(self.source)
    }
    fn is_fresh(&self) -> bool {
        self.writer.producer().is_ok()
    }
    fn growing_producer(&self) -> Result<Option<SegmentedRecordProducer>, String> {
        self.writer.producer().map(Some).map_err(|e| e.to_string())
    }
    fn append(&mut self, record: &RxSessionV2Record) -> Result<(), String> {
        match self.writer.append(record).map_err(|e| e.to_string())? {
            SegmentedAppendOutcome::Persisted { .. } => Ok(()),
            SegmentedAppendOutcome::LimitReached(_) => {
                self.writer.close_prefix().map_err(|e| e.to_string())?;
                Err("configured recording size limit reached".into())
            }
        }
    }
    fn recording_limit(&self) -> Option<RecordingSizeStopReason> {
        // A failed structural close is I/O uncertainty, not a healthy limit stop.
        self.writer
            .first_failure()
            .is_none()
            .then(|| self.writer.limit_reason())
            .flatten()
    }
    fn finish(&mut self, _receipt: &RxSessionV2Receipt) -> Result<(), String> {
        Err("growing sink requires producer commitment".into())
    }
    fn finish_growing(&mut self, terminal: SegmentedTerminalCommitment) -> Result<(), String> {
        self.writer.finish(terminal).map_err(|e| e.to_string())
    }
}

pub fn open_growing_rx_session_v2_page(
    directory: impl AsRef<Path>,
    start: u64,
    limit: usize,
) -> io::Result<cansim_recording_local::SegmentedPrefixPage> {
    cansim_recording_local::read_rx_v2_segmented_page(directory, start, limit)
}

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
