//! Pure v2 evidence admission; RX-only unless guarded evidence is selected.
//! See docs/plans/gateway-v2-rx-runtime.md. No serial, retry, canonical physical
//! mapping, storage or TX authority; caller must retain every returned record.
use crate::gateway_evidence_payload_v2::{
    EvidenceBodyV2, EvidenceControllerV2, EvidenceHealthV2, EvidenceMetadataV2, EvidencePayloadV2,
};
use crate::gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Type as Kind};
use crate::gateway_session_payload_v2::{
    CaptureIdentityV2, CaptureProposalV2, CaptureStateV2, ReadyV2, RefusalContextV2,
    SessionPayloadV2, SessionTerminalV2, TxDispositionV2,
};
use crate::gateway_tx_payload_v2::{TxResultBodyV2, TxResultPayloadV2};
use crate::{GatewayPacketDecodeError, GatewayRequestId, HostReceiptTimeUs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureAdmissionStateV2 {
    AwaitingReady,
    Capturing,
    Stopping,
    Stopped,
    Failed,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureAdmissionFaultV2 {
    InvalidPayload,
    EnvelopeFault,
    MismatchedReady,
    ForeignScope,
    UnexpectedPacket,
    StartRefused,
    SequenceGap { expected: u64, observed: u64 },
    SequenceOrder { expected: u64, observed: u64 },
    CounterExhausted,
    DeviceClock,
    SourceLoss,
    SourceFault,
    ProfileChanged,
    StopBoundary,
    TxBoundary,
    ControllerUnknown,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureAdmissionKindV2 {
    Bootstrap {
        concern: Option<CaptureAdmissionFaultV2>,
    },
    Ready {
        value: ReadyV2,
        duplicate: bool,
    },
    Control(SessionPayloadV2),
    Evidence {
        value: EvidencePayloadV2,
        concern: Option<CaptureAdmissionFaultV2>,
    },
    TxEvidence {
        value: TxResultPayloadV2,
        concern: Option<CaptureAdmissionFaultV2>,
    },
    Stopped {
        next_sequence: u64,
        clean: bool,
    },
    Fault(CaptureAdmissionFaultV2),
}
/// Complete decoded packet plus independent supplied host clock. This is not
/// original serial bytes, a bounded retention store or a canonical CAN journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureAdmissionRecordV2 {
    pub packet: GatewayPacketV2,
    pub received_at: HostReceiptTimeUs,
    pub classification: CaptureAdmissionKindV2,
}
/// Retain alongside packet records: no invented packet/device metadata for
/// bytes the framing layer rejected. Original ingress bytes remain caller-owned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureIngressFaultV2 {
    pub error: GatewayPacketDecodeError,
    pub received_at: HostReceiptTimeUs,
    pub bootstrap: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureAdmissionErrorV2 {
    InvalidStart,
    InvalidBitrate,
    StopUnavailable,
}
#[derive(Debug)]
pub struct CaptureAdmissionV2 {
    request_id: GatewayRequestId,
    proposal: CaptureProposalV2,
    bitrate: u32,
    ready: Option<ReadyV2>,
    next: u64,
    last_device_time: u64,
    first_fault: Option<CaptureAdmissionFaultV2>,
    stop_request: Option<GatewayRequestId>,
    stopped: Option<SessionPayloadV2>,
    guarded: bool,
    controller: Option<(GatewayRequestId, u64)>,
    terminal: Option<(u64, SessionTerminalV2)>,
    last_tx_id: u64,
}
impl CaptureAdmissionV2 {
    pub fn new(
        request_id: GatewayRequestId,
        proposal: CaptureProposalV2,
        expected_bitrate: u32,
    ) -> Result<Self, CaptureAdmissionErrorV2> {
        SessionPayloadV2::Start(proposal)
            .to_packet(request_id)
            .map_err(|_| CaptureAdmissionErrorV2::InvalidStart)?;
        if expected_bitrate == 0 {
            return Err(CaptureAdmissionErrorV2::InvalidBitrate);
        }
        Ok(Self {
            request_id,
            proposal,
            bitrate: expected_bitrate,
            ready: None,
            next: 0,
            last_device_time: 0,
            first_fault: None,
            stop_request: None,
            stopped: None,
            guarded: false,
            controller: None,
            terminal: None,
            last_tx_id: 0,
        })
    }
    /// Select TX *evidence*, not transmit permission. The future application
    /// owner must additionally correlate outbound intent/grants and audit it.
    pub fn new_guarded(
        request_id: GatewayRequestId,
        proposal: CaptureProposalV2,
        expected_bitrate: u32,
    ) -> Result<Self, CaptureAdmissionErrorV2> {
        let mut value = Self::new(request_id, proposal, expected_bitrate)?;
        value.guarded = true;
        Ok(value)
    }
    #[must_use]
    pub fn state(&self) -> CaptureAdmissionStateV2 {
        if self.first_fault.is_some() {
            CaptureAdmissionStateV2::Failed
        } else if self.stopped.is_some() {
            CaptureAdmissionStateV2::Stopped
        } else if self.stop_request.is_some() {
            CaptureAdmissionStateV2::Stopping
        } else if self.ready.is_some() {
            CaptureAdmissionStateV2::Capturing
        } else {
            CaptureAdmissionStateV2::AwaitingReady
        }
    }
    #[must_use]
    pub fn next_sequence(&self) -> Option<u64> {
        self.ready.map(|_| self.next)
    }
    #[must_use]
    pub const fn first_fault(&self) -> Option<CaptureAdmissionFaultV2> {
        self.first_fault
    }
    fn identity(ready: ReadyV2) -> CaptureIdentityV2 {
        CaptureIdentityV2 {
            boot: ready.proposal.boot,
            capture_epoch: ready.capture_epoch,
            nonce: ready.proposal.nonce,
        }
    }
    fn fault(&mut self, reason: CaptureAdmissionFaultV2) -> CaptureAdmissionKindV2 {
        self.first_fault.get_or_insert(reason);
        CaptureAdmissionKindV2::Fault(reason)
    }
    /// Prepares data for a deliberate Stop, not a write, retry or Disarm. A
    /// failed intake may request Stop, but its first fault cannot be cleared.
    pub fn begin_stop(
        &mut self,
        request_id: GatewayRequestId,
    ) -> Result<GatewayPacketV2, CaptureAdmissionErrorV2> {
        let ready = self.ready.ok_or(CaptureAdmissionErrorV2::StopUnavailable)?;
        if self.stop_request.is_some() || self.stopped.is_some() {
            return Err(CaptureAdmissionErrorV2::StopUnavailable);
        }
        let packet = SessionPayloadV2::Stop(Self::identity(ready))
            .to_packet(request_id)
            .map_err(|_| CaptureAdmissionErrorV2::StopUnavailable)?;
        self.stop_request = Some(request_id);
        Ok(packet)
    }
    pub fn ingest(
        &mut self,
        packet: GatewayPacketV2,
        received_at: HostReceiptTimeUs,
    ) -> CaptureAdmissionRecordV2 {
        let classification = self.classify(&packet);
        CaptureAdmissionRecordV2 {
            packet,
            received_at,
            classification,
        }
    }
    /// Forward every framing result, including Err; do not filter away errors
    /// or let a valid tail silently re-establish current admission. Both Ok and
    /// Err are evidence for the caller to retain, not an original-byte store.
    pub fn ingest_decoded(
        &mut self,
        decoded: Result<GatewayPacketV2, GatewayPacketDecodeError>,
        received_at: HostReceiptTimeUs,
    ) -> Result<CaptureAdmissionRecordV2, CaptureIngressFaultV2> {
        match decoded {
            Ok(packet) => Ok(self.ingest(packet, received_at)),
            Err(error) => {
                let bootstrap = self.ready.is_none();
                if !bootstrap {
                    self.first_fault
                        .get_or_insert(CaptureAdmissionFaultV2::EnvelopeFault);
                }
                Err(CaptureIngressFaultV2 {
                    error,
                    received_at,
                    bootstrap,
                })
            }
        }
    }
    fn stopped_reply(
        &mut self,
        packet: &GatewayPacketV2,
        payload: SessionPayloadV2,
    ) -> CaptureAdmissionKindV2 {
        let SessionPayloadV2::Stopped {
            identity,
            next_sequence,
            device_time_us,
            disposition,
        } = payload
        else {
            return self.fault(CaptureAdmissionFaultV2::StopBoundary);
        };
        let Some(ready) = self.ready else {
            return CaptureAdmissionKindV2::Bootstrap {
                concern: Some(CaptureAdmissionFaultV2::StopBoundary),
            };
        };
        if self.stop_request != Some(packet.request_id())
            || identity != Self::identity(ready)
            || next_sequence != self.next
            || !self.valid_disposition(disposition)
            || device_time_us < self.last_device_time
            || self.stopped.is_some_and(|old| old != payload)
        {
            return self.fault(CaptureAdmissionFaultV2::StopBoundary);
        }
        self.stopped = Some(payload);
        CaptureAdmissionKindV2::Stopped {
            next_sequence,
            clean: self.first_fault.is_none(),
        }
    }
    fn valid_disposition(&self, disposition: TxDispositionV2) -> bool {
        if !self.guarded {
            return disposition == TxDispositionV2::None;
        }
        self.controller.is_none()
            && match disposition {
                TxDispositionV2::None => self.terminal.is_none(),
                TxDispositionV2::Terminal { tx_id, outcome } => {
                    self.terminal == Some((tx_id, outcome))
                }
                TxDispositionV2::Unknown { .. } => false,
            }
    }
    fn admit_metadata(
        &mut self,
        m: EvidenceMetadataV2,
        ready: ReadyV2,
    ) -> Result<(), CaptureAdmissionFaultV2> {
        if m.identity != Self::identity(ready) || m.configuration != ready.configuration {
            return Err(CaptureAdmissionFaultV2::ForeignScope);
        }
        if m.stream_sequence > self.next {
            return Err(CaptureAdmissionFaultV2::SequenceGap {
                expected: self.next,
                observed: m.stream_sequence,
            });
        }
        if m.stream_sequence < self.next {
            return Err(CaptureAdmissionFaultV2::SequenceOrder {
                expected: self.next,
                observed: m.stream_sequence,
            });
        }
        let next = self
            .next
            .checked_add(1)
            .ok_or(CaptureAdmissionFaultV2::CounterExhausted)?;
        if m.device_time_us < self.last_device_time {
            return Err(CaptureAdmissionFaultV2::DeviceClock);
        }
        self.next = next;
        self.last_device_time = m.device_time_us;
        Ok(())
    }
    fn tx_evidence(&mut self, packet: &GatewayPacketV2, ready: ReadyV2) -> CaptureAdmissionKindV2 {
        let Ok(value) = TxResultPayloadV2::decode(packet) else {
            return self.fault(CaptureAdmissionFaultV2::InvalidPayload);
        };
        match value.body {
            TxResultBodyV2::Accepted { tx_id }
                if self.controller.is_some() || tx_id <= self.last_tx_id =>
            {
                return self.fault(CaptureAdmissionFaultV2::TxBoundary);
            }
            TxResultBodyV2::Terminal { tx_id, .. } | TxResultBodyV2::Unknown { tx_id }
                if self.controller != Some((packet.request_id(), tx_id)) =>
            {
                return self.fault(CaptureAdmissionFaultV2::TxBoundary);
            }
            _ => (),
        }
        if let Err(fault) = self.admit_metadata(value.metadata, ready) {
            return self.fault(fault);
        }
        let concern = match value.body {
            TxResultBodyV2::Accepted { tx_id } => {
                self.controller = Some((packet.request_id(), tx_id));
                self.last_tx_id = tx_id;
                None
            }
            TxResultBodyV2::Terminal { tx_id, outcome } => {
                self.controller = None;
                self.terminal = Some((tx_id, outcome));
                None
            }
            TxResultBodyV2::Unknown { .. } => Some(CaptureAdmissionFaultV2::ControllerUnknown),
            _ => None,
        };
        if let Some(fault) = concern {
            self.first_fault = Some(fault);
        }
        CaptureAdmissionKindV2::TxEvidence { value, concern }
    }
    fn classify(&mut self, packet: &GatewayPacketV2) -> CaptureAdmissionKindV2 {
        // Stop can confirm a boundary even on a faulted attempt, never a clean
        // recovery. All other healthy tails leave the first fault/horizon intact.
        if packet.packet_type() == Kind::Stopped {
            return match SessionPayloadV2::decode(packet) {
                Ok(p) => self.stopped_reply(packet, p),
                Err(_) => {
                    if self.ready.is_some() {
                        self.fault(CaptureAdmissionFaultV2::InvalidPayload)
                    } else {
                        CaptureAdmissionKindV2::Bootstrap {
                            concern: Some(CaptureAdmissionFaultV2::InvalidPayload),
                        }
                    }
                }
            };
        }
        if let Some(fault) = self.first_fault {
            return CaptureAdmissionKindV2::Fault(fault);
        }
        if packet.packet_type() == Kind::Ready {
            let Ok(SessionPayloadV2::Ready(value)) = SessionPayloadV2::decode(packet) else {
                return if self.ready.is_some() {
                    self.fault(CaptureAdmissionFaultV2::InvalidPayload)
                } else {
                    CaptureAdmissionKindV2::Bootstrap {
                        concern: Some(CaptureAdmissionFaultV2::InvalidPayload),
                    }
                };
            };
            if let Some(old) = self.ready {
                // An earlier Start retry may finish while Stop is pending.
                // Its immutable receipt changes neither the horizon nor Stop;
                // it cannot reopen a closed capture or clear a latched fault.
                if value == old && packet.request_id() == self.request_id && self.stopped.is_none()
                {
                    return CaptureAdmissionKindV2::Ready {
                        value,
                        duplicate: true,
                    };
                }
                return self.fault(CaptureAdmissionFaultV2::MismatchedReady);
            }
            if packet.request_id() != self.request_id
                || value.proposal != self.proposal
                || value.nominal_bitrate_bps != self.bitrate
                || value.next_sequence == u64::MAX
            {
                return CaptureAdmissionKindV2::Bootstrap {
                    concern: Some(CaptureAdmissionFaultV2::MismatchedReady),
                };
            }
            self.ready = Some(value);
            self.next = value.next_sequence;
            self.last_device_time = value.device_time_us;
            return CaptureAdmissionKindV2::Ready {
                value,
                duplicate: false,
            };
        }
        let Some(ready) = self.ready else {
            if let Ok(SessionPayloadV2::Refused {
                context: RefusalContextV2::Proposal(p),
                ..
            }) = SessionPayloadV2::decode(packet)
                && p == self.proposal
                && packet.request_id() == self.request_id
            {
                return self.fault(CaptureAdmissionFaultV2::StartRefused);
            }
            let valid = if packet.packet_type() == Kind::Evidence {
                EvidencePayloadV2::decode(packet).is_ok()
            } else if self.guarded && packet.packet_type() == Kind::TxResult {
                TxResultPayloadV2::decode(packet).is_ok()
            } else {
                SessionPayloadV2::decode(packet).is_ok()
            };
            return CaptureAdmissionKindV2::Bootstrap {
                concern: if valid {
                    None
                } else {
                    Some(CaptureAdmissionFaultV2::InvalidPayload)
                },
            };
        };
        if self.stopped.is_some() {
            return self.fault(CaptureAdmissionFaultV2::UnexpectedPacket);
        }
        if self.guarded && packet.packet_type() == Kind::TxResult {
            return self.tx_evidence(packet, ready);
        }
        if self.guarded
            && packet.packet_type() == Kind::Refused
            && let Ok(
                p @ SessionPayloadV2::Refused {
                    context: RefusalContextV2::Proposal(proposal),
                    ..
                },
            ) = SessionPayloadV2::decode(packet)
            && proposal != self.proposal
        {
            // A Busy reply for another proposed Start cannot replace this
            // capture or satisfy its pending Stop. It consumes no position.
            return CaptureAdmissionKindV2::Control(p);
        }
        if packet.packet_type() == Kind::DiscoveryReport {
            return match SessionPayloadV2::decode(packet) {
                Ok(SessionPayloadV2::DiscoveryReport(report)) => {
                    // Passive reporting cannot establish scope, but a report
                    // contradicting admitted scope cannot leave it healthy.
                    if report.boot != ready.proposal.boot
                        || report.configuration != ready.configuration
                        || report.capture_epoch != ready.capture_epoch
                    {
                        self.fault(CaptureAdmissionFaultV2::ForeignScope)
                    } else if report.nominal_bitrate_bps != self.bitrate {
                        self.fault(CaptureAdmissionFaultV2::ProfileChanged)
                    } else if report.state != CaptureStateV2::Capturing {
                        self.fault(CaptureAdmissionFaultV2::SourceFault)
                    } else {
                        CaptureAdmissionKindV2::Control(SessionPayloadV2::DiscoveryReport(report))
                    }
                }
                Ok(_) => self.fault(CaptureAdmissionFaultV2::UnexpectedPacket),
                Err(_) => self.fault(CaptureAdmissionFaultV2::InvalidPayload),
            };
        }
        if packet.packet_type() != Kind::Evidence {
            return self.fault(CaptureAdmissionFaultV2::UnexpectedPacket);
        }
        let Ok(value) = EvidencePayloadV2::decode(packet) else {
            return self.fault(CaptureAdmissionFaultV2::InvalidPayload);
        };
        if let Err(fault) = self.admit_metadata(value.metadata, ready) {
            return self.fault(fault);
        }
        let concern = match value.body {
            EvidenceBodyV2::Loss { .. } => Some(CaptureAdmissionFaultV2::SourceLoss),
            EvidenceBodyV2::Health(EvidenceHealthV2::Faulted)
            | EvidenceBodyV2::Controller(EvidenceControllerV2::BusOff) => {
                Some(CaptureAdmissionFaultV2::SourceFault)
            }
            EvidenceBodyV2::Capabilities {
                nominal_bitrate_bps,
            } if nominal_bitrate_bps != self.bitrate => {
                Some(CaptureAdmissionFaultV2::ProfileChanged)
            }
            _ => None,
        };
        if let Some(fault) = concern {
            self.first_fault = Some(fault);
        }
        CaptureAdmissionKindV2::Evidence { value, concern }
    }
}
