//! Compact command history, not a full traffic recording or a live grant.
//! See docs/plans/guarded-audit-companion.md for the private v1 storage contract.
use crate::HostReceiptTimeUs;
use crate::gateway_capture_admission_v2::CaptureAdmissionRecordV2;
use crate::gateway_tx_payload_v2::TxScopeV2;
use crate::session_v2_recording::{RxSessionV2ArchiveSource, RxSessionV2Record};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardedAuditContextV1 {
    pub run_id: [u8; 16],
    pub source: RxSessionV2ArchiveSource,
    pub scope: TxScopeV2,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GuardedAuditReasonV1 {
    Canceled = 0,
    SourceFault = 1,
    ScopeChanged = 2,
    Expired = 3,
    AuditUnavailable = 4,
    ConnectionClosed = 5,
}
/// References are earlier Intent entry indices within the enclosing audit run;
/// CSGAV002 retires those links at a CycleBoundary, never resets global indexes.
/// GatewayEvidence relates an observation to intent context, never proves an ACK.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardedAuditEntryV1 {
    Intent {
        write: RxSessionV2Record,
    },
    Dispatch {
        intent: u32,
        write: RxSessionV2Record,
    },
    GatewayEvidence {
        intent: Option<u32>,
        record: CaptureAdmissionRecordV2,
    },
    HostDecision {
        intent: Option<u32>,
        at: HostReceiptTimeUs,
        reason: GuardedAuditReasonV1,
        detail: String,
    },
    /// CSGAV002 only. Historical link retirement, never live permission or
    /// actuator-stop proof. V1 finite files reject this extension.
    CycleBoundary {
        at: HostReceiptTimeUs,
        last_request_id: u32,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GuardedAuditClosureV1 {
    SourceClosed = 0,
    AuditFault = 1,
    Abandoned = 2,
}
/// File closure only: neither capture Stop nor confirmed Disarm/motor stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardedAuditCloseV1 {
    pub at: HostReceiptTimeUs,
    pub reason: GuardedAuditClosureV1,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardedAuditRecoveryV1 {
    Finalized,
    Incomplete,
    Damaged,
}
/// Historical data deliberately contains no persistence ticket or live handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardedAuditArchiveV1 {
    pub context: GuardedAuditContextV1,
    pub entries: Vec<GuardedAuditEntryV1>,
    pub closed: Option<GuardedAuditCloseV1>,
    pub recovery: GuardedAuditRecoveryV1,
}

/// Bounded historical page after full-prefix verification; no append ACK.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardedAuditPageV2 {
    pub context: GuardedAuditContextV1,
    pub entries: Vec<GuardedAuditEntryV1>,
    pub first_entry: u64,
    pub total_entries: u64,
    pub next_entry: Option<u64>,
    pub growing: bool,
    pub closed: Option<GuardedAuditCloseV1>,
    pub recovery: GuardedAuditRecoveryV1,
}
