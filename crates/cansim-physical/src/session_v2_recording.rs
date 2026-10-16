//! Immutable finite RX-v2 receipt vocabulary shared by owner and storage.
//! None of these historical values owns a port or grants current authority.
use crate::gateway_capture_admission_v2::CaptureAdmissionRecordV2;
use crate::gateway_packet_v2::GatewayPacketV2;
use crate::{GatewayPacketDecodeError, HostReceiptTimeUs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RxSessionV2State {
    Discovering,
    AwaitingReady,
    Capturing,
    Stopping,
    Stopped,
    Failed,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RxSessionV2WriteOutcome {
    Pending,
    LocallyAccepted,
    Uncertain(String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RxSessionV2Record {
    Write {
        at: HostReceiptTimeUs,
        finished_at: Option<HostReceiptTimeUs>,
        bytes: Vec<u8>,
        outcome: RxSessionV2WriteOutcome,
    },
    Read {
        at: HostReceiptTimeUs,
        bytes: Vec<u8>,
    },
    Unadmitted {
        at: HostReceiptTimeUs,
        packet: GatewayPacketV2,
    },
    Framing {
        at: HostReceiptTimeUs,
        error: GatewayPacketDecodeError,
        bootstrap: bool,
    },
    Admission(CaptureAdmissionRecordV2),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV2Receipt {
    pub state: RxSessionV2State,
    pub stop_confirmed: bool,
    pub frames: u64,
    pub records: Vec<RxSessionV2Record>,
    pub first_fault: Option<String>,
    pub omitted_records: usize,
    pub omitted_bytes: usize,
}
/// A source receipt is not a file finalization receipt. In particular, saved
/// Capturing/Stopping states must not be rewritten as successful capture Stop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV2Summary {
    pub state: RxSessionV2State,
    pub stop_confirmed: bool,
    pub frames: u64,
    pub first_fault: Option<String>,
    pub omitted_records: usize,
    pub omitted_bytes: usize,
}
impl RxSessionV2Receipt {
    #[must_use]
    pub fn summary(&self) -> RxSessionV2Summary {
        RxSessionV2Summary {
            state: self.state,
            stop_confirmed: self.stop_confirmed,
            frames: self.frames,
            first_fault: self.first_fault.clone(),
            omitted_records: self.omitted_records,
            omitted_bytes: self.omitted_bytes,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RxSessionV2ArchiveOrigin {
    SyntheticCFixture,
    LiveEsp32Gateway,
}
/// Operator/application labels, not device-reported identity or role discovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RxSessionV2ArchiveSource {
    pub origin: RxSessionV2ArchiveOrigin,
    pub adapter: u32,
    pub channel: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RxSessionV2ArchiveRecovery {
    Finalized,
    Incomplete,
    Damaged,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV2Archive {
    pub source: RxSessionV2ArchiveSource,
    pub records: Vec<RxSessionV2Record>,
    /// Available only when the entire artifact including its terminal entry
    /// verifies. Prefix recovery cannot reconstruct a lost terminal receipt.
    pub summary: Option<RxSessionV2Summary>,
    pub recovery: RxSessionV2ArchiveRecovery,
}

/// Historical record offsets, not CAN-frame numbers, device time or live cursors.
/// Metadata describes the whole verified prefix, not just the returned page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV2ArchivePage {
    pub source: RxSessionV2ArchiveSource,
    pub start_record: usize,
    pub records: Vec<RxSessionV2Record>,
    pub verified_records: usize,
    pub next_record: Option<usize>,
    pub summary: Option<RxSessionV2Summary>,
    pub recovery: RxSessionV2ArchiveRecovery,
}
