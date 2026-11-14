//! Offline wire3 receipts. Reopening never restores a live source or authority.
use cansim_physical::session_v3_recording::{
    RxSessionV3Archive, RxSessionV3ArchiveSource, RxSessionV3Receipt,
};
use std::{io, path::Path};
pub fn save_rx_session_v3_archive(
    path: impl AsRef<Path>,
    source: RxSessionV3ArchiveSource,
    receipt: &RxSessionV3Receipt,
) -> io::Result<()> {
    cansim_recording_local::save_rx_v3_archive(path, source, receipt)
}
pub fn open_rx_session_v3_archive(path: impl AsRef<Path>) -> io::Result<RxSessionV3Archive> {
    cansim_recording_local::read_rx_v3_archive(path)
}
