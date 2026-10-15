//! Offline post-close RX evidence. A historical Ready cannot own a connection.
use crate::RxSessionV2Receipt;
pub use cansim_physical::session_v2_recording::{
    RxSessionV2Archive, RxSessionV2ArchiveOrigin, RxSessionV2ArchiveRecovery,
    RxSessionV2ArchiveSource, RxSessionV2Summary,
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
