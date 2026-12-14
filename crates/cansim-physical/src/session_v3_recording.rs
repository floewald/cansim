//! Historical wire3 owner evidence, not a live connection or permission.
use crate::gateway_capture_admission_v3::CaptureAdmissionRecordV3;
use crate::gateway_packet_v3::GatewayPacketV3;
use crate::{GatewayPacketDecodeError, HostReceiptTimeUs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RxSessionV3State {
    Settling,
    Discovering,
    AwaitingReady,
    Capturing,
    Stopping,
    Stopped,
    Failed,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RxSessionV3WriteOutcome {
    Pending,
    LocallyAccepted,
    Uncertain(String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RxSessionV3Record {
    Write {
        at: HostReceiptTimeUs,
        finished_at: Option<HostReceiptTimeUs>,
        bytes: Vec<u8>,
        outcome: RxSessionV3WriteOutcome,
    },
    Read {
        at: HostReceiptTimeUs,
        bytes: Vec<u8>,
    },
    ReadError {
        at: HostReceiptTimeUs,
        detail: String,
    },
    Unadmitted {
        at: HostReceiptTimeUs,
        packet: GatewayPacketV3,
    },
    Framing {
        at: HostReceiptTimeUs,
        error: GatewayPacketDecodeError,
        bootstrap: bool,
    },
    Admission(CaptureAdmissionRecordV3),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV3Receipt {
    pub state: RxSessionV3State,
    pub selected_profile: crate::gateway_capabilities_v3::GatewayCapabilitiesV3,
    pub stop_confirmed: bool,
    pub frames: u64,
    pub records: Vec<RxSessionV3Record>,
    pub first_fault: Option<String>,
}

/// Host labels, not device role discovery or physical acceptance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RxSessionV3ArchiveOrigin {
    SyntheticCFixture,
    LiveEsp32Gateway,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RxSessionV3ArchiveSource {
    pub origin: RxSessionV3ArchiveOrigin,
    pub adapter: u32,
    pub channel: u8,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV3Archive {
    pub source: RxSessionV3ArchiveSource,
    pub receipt: RxSessionV3Receipt,
}

/// Compact source-owned terminal facts; no record buffer or storage assertion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV3Summary {
    pub state: RxSessionV3State,
    pub selected_profile: crate::gateway_capabilities_v3::GatewayCapabilitiesV3,
    pub stop_confirmed: bool,
    pub frames: u64,
    pub first_fault: Option<String>,
}
