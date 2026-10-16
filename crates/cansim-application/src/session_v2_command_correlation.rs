//! Bounded correlation for one prepared guarded command, never a live authority.
//!
//! Admission owns session/sequence/device-clock validation. This layer adds the
//! original host intent and local write receipt; a controller result still does
//! not prove ECU effect, and Disable control does not prove an actuator stopped.
use crate::{RxSessionV2Record, RxSessionV2WriteOutcome};
use cansim_physical::gateway_capture_admission_v2::{
    CaptureAdmissionFaultV2, CaptureAdmissionKindV2, CaptureAdmissionRecordV2,
};
use cansim_physical::gateway_packet_v2::{GatewayPacketV2Codec, GatewayPacketV2Type};
use cansim_physical::gateway_session_payload_v2::SessionTerminalV2;
use cansim_physical::gateway_tx_payload_v2::{
    TxControlV2, TxOperationV2, TxRejectionReasonV2, TxRequestContextV2, TxRequestPayloadV2,
    TxResultBodyV2, TxResultPayloadV2,
};
use cansim_physical::{GatewayRequestId, HostReceiptTimeUs};

/// Historical command progress, not permission to write or retry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardedCommandPhaseV2 {
    Prepared,
    AwaitingGateway,
    DispatchUncertain,
    GrantObserved {
        grant_id: [u8; 16],
        expires_at_us: u64,
    },
    AwaitingController {
        tx_id: u64,
    },
    TerminalObserved {
        tx_id: u64,
        outcome: SessionTerminalV2,
    },
    ControllerUnknown {
        tx_id: u64,
    },
    DisableObserved,
    Rejected {
        reason: TxRejectionReasonV2,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardedCommandFaultV2 {
    InvalidPreparedWrite,
    InvalidDispatchReceipt,
    UncertainDispatch,
    ReplyBeforeDispatch,
    InconsistentEvidence,
    RequestMismatch,
    ScopeMismatch,
    UncorrelatedRejection,
    UnexpectedResult,
    HostClockRegression,
    Admission(CaptureAdmissionFaultV2),
    CaptureStopped,
}
impl std::fmt::Display for GuardedCommandFaultV2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "guarded-v2 command correlation fault: {self:?}")
    }
}
impl std::error::Error for GuardedCommandFaultV2 {}

/// Original result/device metadata and independent host receipt time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardedCommandObservationV2 {
    pub request_id: GatewayRequestId,
    pub result: TxResultPayloadV2,
    pub received_at: HostReceiptTimeUs,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardedCommandSnapshotV2 {
    pub request_id: GatewayRequestId,
    pub request: TxRequestPayloadV2,
    pub prepared_at: HostReceiptTimeUs,
    pub dispatch_finished_at: Option<HostReceiptTimeUs>,
    pub phase: GuardedCommandPhaseV2,
    pub last_result: Option<GuardedCommandObservationV2>,
    pub first_fault: Option<GuardedCommandFaultV2>,
}

/// Pure single-command reducer. It holds one bounded packet and one result,
/// does no I/O, and cannot establish audit persistence or clear a session fault.
#[derive(Debug)]
pub struct GuardedCommandCorrelationV2 {
    snapshot: GuardedCommandSnapshotV2,
    prepared_bytes: Vec<u8>,
    last_host_time: HostReceiptTimeUs,
}
impl GuardedCommandCorrelationV2 {
    /// Accept only an unattempted, codec-valid fixed-control write intent.
    pub fn prepare(record: &RxSessionV2Record) -> Result<Self, GuardedCommandFaultV2> {
        let RxSessionV2Record::Write {
            at,
            finished_at: None,
            bytes,
            outcome: RxSessionV2WriteOutcome::Pending,
        } = record
        else {
            return Err(GuardedCommandFaultV2::InvalidPreparedWrite);
        };
        let packet = GatewayPacketV2Codec::decode_framed(bytes)
            .map_err(|_| GuardedCommandFaultV2::InvalidPreparedWrite)?;
        let request = TxRequestPayloadV2::decode(&packet)
            .map_err(|_| GuardedCommandFaultV2::InvalidPreparedWrite)?;
        Ok(Self {
            snapshot: GuardedCommandSnapshotV2 {
                request_id: packet.request_id(),
                request,
                prepared_at: *at,
                dispatch_finished_at: None,
                phase: GuardedCommandPhaseV2::Prepared,
                last_result: None,
                first_fault: None,
            },
            // Copy contents only: caller-owned spare capacity must not inflate
            // the reducer's otherwise fixed packet-retention budget.
            prepared_bytes: bytes.as_slice().to_vec(),
            last_host_time: *at,
        })
    }

    /// Local acceptance only permits waiting for a reply. Any uncertainty is
    /// sticky; this reducer deliberately offers no resend or recovery method.
    pub fn settle_dispatch(
        &mut self,
        record: &RxSessionV2Record,
    ) -> Result<(), GuardedCommandFaultV2> {
        self.healthy()?;
        let RxSessionV2Record::Write {
            at,
            finished_at: Some(finished),
            bytes,
            outcome,
        } = record
        else {
            return self.fail(GuardedCommandFaultV2::InvalidDispatchReceipt);
        };
        if self.snapshot.phase != GuardedCommandPhaseV2::Prepared
            || *at != self.snapshot.prepared_at
            || *finished < self.last_host_time
            || *bytes != self.prepared_bytes
            || *outcome == RxSessionV2WriteOutcome::Pending
        {
            return self.fail(GuardedCommandFaultV2::InvalidDispatchReceipt);
        }
        self.snapshot.dispatch_finished_at = Some(*finished);
        self.last_host_time = *finished;
        if matches!(outcome, RxSessionV2WriteOutcome::Uncertain(_)) {
            self.snapshot.phase = GuardedCommandPhaseV2::DispatchUncertain;
            return self.fail(GuardedCommandFaultV2::UncertainDispatch);
        }
        self.snapshot.phase = GuardedCommandPhaseV2::AwaitingGateway;
        Ok(())
    }

    /// Consume evidence supplied by guarded capture admission. Normal receive
    /// traffic returns false; matching command evidence returns true. Source
    /// faults remain sticky even when there is no later result packet.
    pub fn observe(
        &mut self,
        record: &CaptureAdmissionRecordV2,
    ) -> Result<bool, GuardedCommandFaultV2> {
        self.healthy()?;
        if record.received_at < self.last_host_time {
            return self.fail(GuardedCommandFaultV2::HostClockRegression);
        }
        self.last_host_time = record.received_at;
        if let CaptureAdmissionKindV2::Fault(fault) = record.classification {
            return self.fail(GuardedCommandFaultV2::Admission(fault));
        }
        // Classification is public, including after archive reopening. Never
        // allow a re-labelled TX packet to bypass result/intent validation.
        let CaptureAdmissionKindV2::TxEvidence { value, concern } = &record.classification else {
            if record.packet.packet_type() == GatewayPacketV2Type::TxResult {
                return self.fail(GuardedCommandFaultV2::InconsistentEvidence);
            }
            match &record.classification {
                CaptureAdmissionKindV2::Bootstrap { concern: Some(f) }
                | CaptureAdmissionKindV2::Evidence {
                    concern: Some(f), ..
                } => return self.fail(GuardedCommandFaultV2::Admission(*f)),
                CaptureAdmissionKindV2::Stopped { .. } => {
                    return self.fail(GuardedCommandFaultV2::CaptureStopped);
                }
                _ => return Ok(false),
            }
        };
        if TxResultPayloadV2::decode(&record.packet).as_ref() != Ok(value) {
            return self.fail(GuardedCommandFaultV2::InconsistentEvidence);
        }
        if record.packet.request_id() != self.snapshot.request_id {
            return self.fail(GuardedCommandFaultV2::RequestMismatch);
        }
        let scope = self.snapshot.request.scope;
        if value.metadata.identity != scope.identity
            || value.metadata.configuration != scope.configuration
        {
            return self.fail(GuardedCommandFaultV2::ScopeMismatch);
        }
        if self.snapshot.dispatch_finished_at.is_none() {
            return self.fail(GuardedCommandFaultV2::ReplyBeforeDispatch);
        }
        // Preserve Unknown's admitted TX identity before propagating its
        // admission concern. Other concerned results must not advance phase.
        if let Some(fault) = concern
            && !(*fault == CaptureAdmissionFaultV2::ControllerUnknown
                && matches!(value.body, TxResultBodyV2::Unknown { .. }))
        {
            return self.fail(GuardedCommandFaultV2::Admission(*fault));
        }
        let phase = self.next_phase(value.body)?;
        self.snapshot.phase = phase;
        self.snapshot.last_result = Some(GuardedCommandObservationV2 {
            request_id: record.packet.request_id(),
            result: *value,
            received_at: record.received_at,
        });
        if matches!(phase, GuardedCommandPhaseV2::ControllerUnknown { .. }) {
            return self.fail(GuardedCommandFaultV2::Admission(
                CaptureAdmissionFaultV2::ControllerUnknown,
            ));
        }
        Ok(true)
    }

    fn next_phase(
        &mut self,
        body: TxResultBodyV2,
    ) -> Result<GuardedCommandPhaseV2, GuardedCommandFaultV2> {
        use GuardedCommandPhaseV2 as Phase;
        let operation = match self.snapshot.request.control {
            TxControlV2::Arm => TxOperationV2::Arm,
            TxControlV2::MoveTo { .. } => TxOperationV2::MoveTo,
            TxControlV2::Disarm { .. } => TxOperationV2::Disarm,
        };
        if let TxResultBodyV2::Rejected { reason, request } = body {
            if request
                != Some(TxRequestContextV2 {
                    scope: self.snapshot.request.scope,
                    operation,
                })
            {
                return self.fail(GuardedCommandFaultV2::UncorrelatedRejection);
            }
            return if self.snapshot.phase == Phase::AwaitingGateway {
                Ok(Phase::Rejected { reason })
            } else {
                self.fail(GuardedCommandFaultV2::UnexpectedResult)
            };
        }
        let next = match (self.snapshot.request.control, self.snapshot.phase, body) {
            (
                TxControlV2::Arm,
                Phase::AwaitingGateway,
                TxResultBodyV2::Grant {
                    grant_id,
                    expires_at_us,
                },
            ) => Phase::GrantObserved {
                grant_id,
                expires_at_us,
            },
            (
                TxControlV2::MoveTo { .. },
                Phase::AwaitingGateway,
                TxResultBodyV2::Accepted { tx_id },
            ) => Phase::AwaitingController { tx_id },
            (
                TxControlV2::MoveTo { .. },
                Phase::AwaitingController { tx_id: expected },
                TxResultBodyV2::Terminal { tx_id, outcome },
            ) if expected == tx_id => Phase::TerminalObserved { tx_id, outcome },
            (
                TxControlV2::MoveTo { .. },
                Phase::AwaitingController { tx_id: expected },
                TxResultBodyV2::Unknown { tx_id },
            ) if expected == tx_id => Phase::ControllerUnknown { tx_id },
            (
                TxControlV2::Disarm { grant_id: expected },
                Phase::AwaitingGateway,
                TxResultBodyV2::Disarmed { grant_id },
            ) if expected == grant_id => Phase::DisableObserved,
            _ => return self.fail(GuardedCommandFaultV2::UnexpectedResult),
        };
        Ok(next)
    }

    #[must_use]
    pub const fn snapshot(&self) -> GuardedCommandSnapshotV2 {
        self.snapshot
    }

    fn healthy(&self) -> Result<(), GuardedCommandFaultV2> {
        self.snapshot.first_fault.map_or(Ok(()), Err)
    }
    fn fail<T>(&mut self, fault: GuardedCommandFaultV2) -> Result<T, GuardedCommandFaultV2> {
        Err(*self.snapshot.first_fault.get_or_insert(fault))
    }
}
