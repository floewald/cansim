//! Pure receive-only v3 admission. See docs/plans/c5-fd-receive-admission.md.
//! No serial, retry, deadline, bounded store, canonical mapping or TX authority.
//! Caller retains records and original ingress bytes at the I/O boundary.
use crate::gateway_capabilities_v3::GatewayCapabilitiesV3;
use crate::gateway_evidence_payload_v2::{
    EvidenceControllerV2, EvidenceHealthV2, EvidenceMetadataV2,
};
use crate::gateway_evidence_payload_v3::{EvidenceBodyV3, EvidencePayloadV3};
use crate::gateway_packet_v3::{GatewayPacketV3, GatewayPacketV3Type as Kind};
use crate::gateway_session_payload_v2::{
    CaptureIdentityV2, CaptureProposalV2, CaptureStateV2, RefusalContextV2,
};
use crate::gateway_session_payload_v3::{ReadyV3, SessionPayloadV3};
use crate::{GatewayPacketDecodeError, GatewayRequestId, HostReceiptTimeUs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureAdmissionStateV3 {
    AwaitingReady,
    Capturing,
    Stopping,
    Stopped,
    Failed,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureAdmissionFaultV3 {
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
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureAdmissionKindV3 {
    Bootstrap {
        concern: Option<CaptureAdmissionFaultV3>,
    },
    Ready {
        value: ReadyV3,
        duplicate: bool,
    },
    Control(SessionPayloadV3),
    Evidence {
        value: EvidencePayloadV3,
        concern: Option<CaptureAdmissionFaultV3>,
    },
    Stopped {
        next_sequence: u64,
        clean: bool,
    },
    Fault(CaptureAdmissionFaultV3),
}
/// Complete decoded packet plus independent supplied host clock. This is not
/// original serial bytes, a bounded retention store or a canonical CAN journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureAdmissionRecordV3 {
    pub packet: GatewayPacketV3,
    pub received_at: HostReceiptTimeUs,
    pub classification: CaptureAdmissionKindV3,
}
/// Retain alongside packet records: no invented packet/device metadata for
/// bytes the framing layer rejected. Original ingress bytes remain caller-owned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureIngressFaultV3 {
    pub error: GatewayPacketDecodeError,
    pub received_at: HostReceiptTimeUs,
    pub bootstrap: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureAdmissionErrorV3 {
    InvalidStart,
    InvalidProfile,
    StopUnavailable,
}
#[derive(Debug)]
pub struct CaptureAdmissionV3 {
    request_id: GatewayRequestId,
    proposal: CaptureProposalV2,
    profile: GatewayCapabilitiesV3,
    ready: Option<ReadyV3>,
    next: u64,
    last_device_time: u64,
    first_fault: Option<CaptureAdmissionFaultV3>,
    stop_request: Option<GatewayRequestId>,
    stopped: Option<SessionPayloadV3>,
}
impl CaptureAdmissionV3 {
    pub fn new(
        request_id: GatewayRequestId,
        proposal: CaptureProposalV2,
        profile: GatewayCapabilitiesV3,
    ) -> Result<Self, CaptureAdmissionErrorV3> {
        SessionPayloadV3::Start(proposal)
            .to_packet(request_id)
            .map_err(|_| CaptureAdmissionErrorV3::InvalidStart)?;
        if profile.validate().is_err() {
            return Err(CaptureAdmissionErrorV3::InvalidProfile);
        }
        Ok(Self {
            request_id,
            proposal,
            profile,
            ready: None,
            next: 0,
            last_device_time: 0,
            first_fault: None,
            stop_request: None,
            stopped: None,
        })
    }
    #[must_use]
    pub fn state(&self) -> CaptureAdmissionStateV3 {
        if self.first_fault.is_some() {
            CaptureAdmissionStateV3::Failed
        } else if self.stopped.is_some() {
            CaptureAdmissionStateV3::Stopped
        } else if self.stop_request.is_some() {
            CaptureAdmissionStateV3::Stopping
        } else if self.ready.is_some() {
            CaptureAdmissionStateV3::Capturing
        } else {
            CaptureAdmissionStateV3::AwaitingReady
        }
    }
    #[must_use]
    pub fn next_sequence(&self) -> Option<u64> {
        self.ready.map(|_| self.next)
    }
    #[must_use]
    pub const fn first_fault(&self) -> Option<CaptureAdmissionFaultV3> {
        self.first_fault
    }
    fn identity(ready: ReadyV3) -> CaptureIdentityV2 {
        CaptureIdentityV2 {
            boot: ready.proposal.boot,
            capture_epoch: ready.capture_epoch,
            nonce: ready.proposal.nonce,
        }
    }
    fn fault(&mut self, reason: CaptureAdmissionFaultV3) -> CaptureAdmissionKindV3 {
        self.first_fault.get_or_insert(reason);
        CaptureAdmissionKindV3::Fault(reason)
    }
    /// Prepares data for a deliberate Stop, not a write, retry or Disarm. A
    /// failed intake may request Stop, but its first fault cannot be cleared.
    pub fn begin_stop(
        &mut self,
        request_id: GatewayRequestId,
    ) -> Result<GatewayPacketV3, CaptureAdmissionErrorV3> {
        let ready = self.ready.ok_or(CaptureAdmissionErrorV3::StopUnavailable)?;
        if self.stop_request.is_some() || self.stopped.is_some() {
            return Err(CaptureAdmissionErrorV3::StopUnavailable);
        }
        let packet = SessionPayloadV3::Stop(Self::identity(ready))
            .to_packet(request_id)
            .map_err(|_| CaptureAdmissionErrorV3::StopUnavailable)?;
        self.stop_request = Some(request_id);
        Ok(packet)
    }
    pub fn ingest(
        &mut self,
        packet: GatewayPacketV3,
        received_at: HostReceiptTimeUs,
    ) -> CaptureAdmissionRecordV3 {
        let classification = self.classify(&packet);
        CaptureAdmissionRecordV3 {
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
        decoded: Result<GatewayPacketV3, GatewayPacketDecodeError>,
        received_at: HostReceiptTimeUs,
    ) -> Result<CaptureAdmissionRecordV3, CaptureIngressFaultV3> {
        match decoded {
            Ok(packet) => Ok(self.ingest(packet, received_at)),
            Err(error) => {
                let bootstrap = self.ready.is_none();
                if !bootstrap {
                    self.first_fault
                        .get_or_insert(CaptureAdmissionFaultV3::EnvelopeFault);
                }
                Err(CaptureIngressFaultV3 {
                    error,
                    received_at,
                    bootstrap,
                })
            }
        }
    }
    fn stopped_reply(
        &mut self,
        packet: &GatewayPacketV3,
        payload: SessionPayloadV3,
    ) -> CaptureAdmissionKindV3 {
        let SessionPayloadV3::Stopped {
            identity,
            next_sequence,
            device_time_us,
        } = payload
        else {
            return self.fault(CaptureAdmissionFaultV3::StopBoundary);
        };
        let Some(ready) = self.ready else {
            return CaptureAdmissionKindV3::Bootstrap {
                concern: Some(CaptureAdmissionFaultV3::StopBoundary),
            };
        };
        if self.stop_request != Some(packet.request_id())
            || identity != Self::identity(ready)
            || next_sequence != self.next
            || device_time_us < self.last_device_time
            || self.stopped.is_some_and(|old| old != payload)
        {
            return self.fault(CaptureAdmissionFaultV3::StopBoundary);
        }
        self.stopped = Some(payload);
        CaptureAdmissionKindV3::Stopped {
            next_sequence,
            clean: self.first_fault.is_none(),
        }
    }
    fn admit_metadata(
        &mut self,
        m: EvidenceMetadataV2,
        ready: ReadyV3,
    ) -> Result<(), CaptureAdmissionFaultV3> {
        if m.identity != Self::identity(ready) || m.configuration != ready.configuration {
            return Err(CaptureAdmissionFaultV3::ForeignScope);
        }
        if m.stream_sequence > self.next {
            return Err(CaptureAdmissionFaultV3::SequenceGap {
                expected: self.next,
                observed: m.stream_sequence,
            });
        }
        if m.stream_sequence < self.next {
            return Err(CaptureAdmissionFaultV3::SequenceOrder {
                expected: self.next,
                observed: m.stream_sequence,
            });
        }
        let next = self
            .next
            .checked_add(1)
            .ok_or(CaptureAdmissionFaultV3::CounterExhausted)?;
        if m.device_time_us < self.last_device_time {
            return Err(CaptureAdmissionFaultV3::DeviceClock);
        }
        self.next = next;
        self.last_device_time = m.device_time_us;
        Ok(())
    }
    fn classify(&mut self, packet: &GatewayPacketV3) -> CaptureAdmissionKindV3 {
        // Stop can confirm a boundary even on a faulted attempt, never a clean
        // recovery. All other healthy tails leave the first fault/horizon intact.
        if packet.packet_type() == Kind::Stopped {
            return match SessionPayloadV3::decode(packet) {
                Ok(p) => self.stopped_reply(packet, p),
                Err(_) => {
                    if self.ready.is_some() {
                        self.fault(CaptureAdmissionFaultV3::InvalidPayload)
                    } else {
                        CaptureAdmissionKindV3::Bootstrap {
                            concern: Some(CaptureAdmissionFaultV3::InvalidPayload),
                        }
                    }
                }
            };
        }
        if let Some(fault) = self.first_fault {
            return CaptureAdmissionKindV3::Fault(fault);
        }
        if packet.packet_type() == Kind::Ready {
            let Ok(SessionPayloadV3::Ready(value)) = SessionPayloadV3::decode(packet) else {
                return if self.ready.is_some() {
                    self.fault(CaptureAdmissionFaultV3::InvalidPayload)
                } else {
                    CaptureAdmissionKindV3::Bootstrap {
                        concern: Some(CaptureAdmissionFaultV3::InvalidPayload),
                    }
                };
            };
            if let Some(old) = self.ready {
                // An earlier Start retry may finish while Stop is pending.
                // Its immutable receipt changes neither the horizon nor Stop;
                // it cannot reopen a closed capture or clear a latched fault.
                if value == old && packet.request_id() == self.request_id && self.stopped.is_none()
                {
                    return CaptureAdmissionKindV3::Ready {
                        value,
                        duplicate: true,
                    };
                }
                return self.fault(CaptureAdmissionFaultV3::MismatchedReady);
            }
            if packet.request_id() != self.request_id
                || value.proposal != self.proposal
                || value.capabilities != self.profile
                || value.next_sequence == u64::MAX
            {
                return CaptureAdmissionKindV3::Bootstrap {
                    concern: Some(CaptureAdmissionFaultV3::MismatchedReady),
                };
            }
            self.ready = Some(value);
            self.next = value.next_sequence;
            self.last_device_time = value.device_time_us;
            return CaptureAdmissionKindV3::Ready {
                value,
                duplicate: false,
            };
        }
        let Some(ready) = self.ready else {
            if let Ok(SessionPayloadV3::Refused {
                context: RefusalContextV2::Proposal(p),
                ..
            }) = SessionPayloadV3::decode(packet)
                && p == self.proposal
                && packet.request_id() == self.request_id
            {
                return self.fault(CaptureAdmissionFaultV3::StartRefused);
            }
            let valid = if packet.packet_type() == Kind::Evidence {
                EvidencePayloadV3::decode(packet).is_ok()
            } else {
                SessionPayloadV3::decode(packet).is_ok()
            };
            return CaptureAdmissionKindV3::Bootstrap {
                concern: if valid {
                    None
                } else {
                    Some(CaptureAdmissionFaultV3::InvalidPayload)
                },
            };
        };
        if self.stopped.is_some() {
            return self.fault(CaptureAdmissionFaultV3::UnexpectedPacket);
        }
        if packet.packet_type() == Kind::DiscoveryReport {
            return match SessionPayloadV3::decode(packet) {
                Ok(SessionPayloadV3::DiscoveryReport(report)) => {
                    // Passive reporting cannot establish scope, but a report
                    // contradicting admitted scope cannot leave it healthy.
                    if report.boot != ready.proposal.boot
                        || report.configuration != ready.configuration
                        || report.capture_epoch != ready.capture_epoch
                    {
                        self.fault(CaptureAdmissionFaultV3::ForeignScope)
                    } else if report.capabilities != self.profile {
                        self.fault(CaptureAdmissionFaultV3::ProfileChanged)
                    } else if report.state != CaptureStateV2::Capturing
                        && !(self.stop_request.is_some()
                            && report.state == CaptureStateV2::Stopping)
                    {
                        self.fault(CaptureAdmissionFaultV3::SourceFault)
                    } else {
                        CaptureAdmissionKindV3::Control(SessionPayloadV3::DiscoveryReport(report))
                    }
                }
                Ok(_) => self.fault(CaptureAdmissionFaultV3::UnexpectedPacket),
                Err(_) => self.fault(CaptureAdmissionFaultV3::InvalidPayload),
            };
        }
        if packet.packet_type() != Kind::Evidence {
            return self.fault(CaptureAdmissionFaultV3::UnexpectedPacket);
        }
        let Ok(value) = EvidencePayloadV3::decode(packet) else {
            return self.fault(CaptureAdmissionFaultV3::InvalidPayload);
        };
        if let Err(fault) = self.admit_metadata(value.metadata, ready) {
            return self.fault(fault);
        }
        // A scoped source concern is still an observed event: consume its sequence
        // and retain the value/concern. Bad metadata above consumes nothing.
        let concern = match value.body {
            EvidenceBodyV3::Loss { .. } => Some(CaptureAdmissionFaultV3::SourceLoss),
            EvidenceBodyV3::Health(EvidenceHealthV2::Faulted)
            | EvidenceBodyV3::Controller(EvidenceControllerV2::BusOff) => {
                Some(CaptureAdmissionFaultV3::SourceFault)
            }
            EvidenceBodyV3::Capabilities {
                nominal_bitrate_bps,
                supports_classic_can,
                supports_can_fd,
                data_bitrate_bps,
            } if (GatewayCapabilitiesV3 {
                nominal_bitrate_bps,
                supports_classic_can,
                supports_can_fd,
                data_bitrate_bps,
            }) != self.profile =>
            {
                Some(CaptureAdmissionFaultV3::ProfileChanged)
            }
            EvidenceBodyV3::Frame { ref frame, .. }
                if frame.fd_flags().is_some() && !self.profile.supports_can_fd =>
            {
                Some(CaptureAdmissionFaultV3::ProfileChanged)
            }
            _ => None,
        };
        if let Some(fault) = concern {
            self.first_fault = Some(fault);
        }
        CaptureAdmissionKindV3::Evidence { value, concern }
    }
}
