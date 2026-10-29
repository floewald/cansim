#![forbid(unsafe_code)]

//! Experimental single-owner RX runtime. Not the guarded product gateway.

use cansim_core::{CanCapturePoint, CanFrame, CanIdentifier, ClassicDlc};
use cansim_physical::{
    GatewayRequestId,
    gateway_evidence_payload_v2::{EvidenceBodyV2, EvidenceMetadataV2, EvidencePayloadV2},
    gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Codec, GatewayPacketV2StreamDecoder},
    gateway_session_payload_v2::{
        CaptureIdentityV2, CaptureProposalV2, CaptureStateV2, DiscoveryReportV2, ReadyV2,
        RefusalContextV2, RefusalReasonV2, SessionPayloadV2, TxDispositionV2,
    },
};
use std::collections::VecDeque;

mod guarded;
pub use guarded::Guarded;
pub mod breadcrumbs;
pub mod diagnostics;

/// The HAL reports ordinary idle as an error code. Do not turn every empty
/// UART/CAN poll into a fatal source fault, or hide a different SDK failure.
pub fn sdk_idle<T>(result: Result<T, i32>, timeout_code: i32) -> Result<Option<T>, i32> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(code) if code == timeout_code => Ok(None),
        Err(code) => Err(code),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Write,
    Capacity,
    Source,
    Clock,
    Exhausted,
}

/// Validate driver scalars before creating protocol evidence; same-number
/// standard/extended and remote/data forms must remain distinguishable.
pub fn capture_frame(
    id: u32,
    extended: bool,
    remote: bool,
    dlc: usize,
    data: &[u8],
) -> Result<CanFrame, Fault> {
    let id = if extended {
        CanIdentifier::extended(id)
    } else {
        CanIdentifier::standard(id)
    }
    .map_err(|_| Fault::Source)?;
    let dlc = ClassicDlc::new(u8::try_from(dlc).map_err(|_| Fault::Source)?)
        .map_err(|_| Fault::Source)?;
    if remote {
        if !data.is_empty() {
            return Err(Fault::Source);
        }
        Ok(CanFrame::classic_remote(id, dlc))
    } else {
        if data.len() != usize::from(dlc.value()) {
            return Err(Fault::Source);
        }
        CanFrame::classic_data(id, data).map_err(|_| Fault::Source)
    }
}
#[derive(Clone, Copy)]
enum Completion {
    None,
    Ready,
    Stopped,
}
#[derive(Clone)]
struct Pending {
    packet: GatewayPacketV2,
    completion: Completion,
}

/// Only this owner assigns identities/sequences and commits local writes.
/// There is deliberately no CAN writer, grant or motor-control operation.
pub struct Runtime {
    boot: u64,
    configuration: u64,
    epoch: u64,
    sequence: u64,
    last_time: u64,
    state: CaptureStateV2,
    failure: Option<Fault>,
    identity: Option<CaptureIdentityV2>,
    ready: Option<(GatewayRequestId, ReadyV2)>,
    stopped: Option<(GatewayRequestId, CaptureIdentityV2, GatewayPacketV2)>,
    decoder: GatewayPacketV2StreamDecoder,
    output: VecDeque<Pending>,
}
impl Runtime {
    pub fn new(boot: u64, configuration: u64) -> Self {
        Self {
            boot,
            configuration,
            epoch: 0,
            sequence: 0,
            last_time: 0,
            state: CaptureStateV2::Idle,
            failure: None,
            identity: None,
            ready: None,
            stopped: None,
            decoder: GatewayPacketV2StreamDecoder::new(),
            output: VecDeque::with_capacity(5),
        }
    }
    pub fn state(&self) -> CaptureStateV2 {
        self.state
    }
    pub fn queued(&self) -> usize {
        self.output.len()
    }
    pub fn failure(&self) -> Option<Fault> {
        self.failure
    }
    pub fn fail(&mut self, fault: Fault) {
        self.failure.get_or_insert(fault);
        self.state = CaptureStateV2::Failed;
        // Retain the uncertain prefix for diagnostics; never clear and retry it.
    }
    fn fault<T>(&mut self, fault: Fault) -> Result<T, Fault> {
        self.fail(fault);
        Err(self.failure.unwrap())
    }
    fn clock(&mut self, now: u64) -> Result<(), Fault> {
        if let Some(fault) = self.failure {
            return Err(fault);
        }
        if now < self.last_time {
            return self.fault(Fault::Clock);
        }
        self.last_time = now;
        Ok(())
    }
    fn enqueue(&mut self, packet: GatewayPacketV2, completion: Completion) -> Result<(), Fault> {
        let limit = if matches!(completion, Completion::None) {
            4
        } else {
            5
        };
        if self.output.len() >= limit {
            return self.fault(Fault::Capacity);
        }
        self.output.push_back(Pending { packet, completion });
        Ok(())
    }
    fn refuse(
        &mut self,
        request: &GatewayPacketV2,
        reason: RefusalReasonV2,
        context: RefusalContextV2,
    ) -> Result<(), Fault> {
        let response = SessionPayloadV2::Refused {
            operation: request.packet_type(),
            reason,
            context,
        }
        .to_packet(request.request_id())
        .expect("validated refusal shape");
        self.enqueue(response, Completion::None)
    }
    /// Feed one byte so decoder output allocation is input-bounded even if the
    /// caller mistakenly supplies an arbitrarily long read elsewhere.
    pub fn receive_byte(&mut self, byte: u8, now: u64) -> Result<(), Fault> {
        self.clock(now)?;
        for packet in self.decoder.push(&[byte]).into_iter().flatten() {
            self.receive_packet(&packet, now)?;
        }
        Ok(())
    }
    // The guarded owner preflights the actual RX reducer on bounded state, not
    // a second set of transition rules. The input parser is deliberately fresh.
    fn transition_preview(&self) -> Self {
        Self {
            boot: self.boot,
            configuration: self.configuration,
            epoch: self.epoch,
            sequence: self.sequence,
            last_time: self.last_time,
            state: self.state,
            failure: self.failure,
            identity: self.identity,
            ready: self.ready,
            stopped: self.stopped.clone(),
            decoder: GatewayPacketV2StreamDecoder::new(),
            output: self.output.clone(),
        }
    }
    fn receive_packet(&mut self, packet: &GatewayPacketV2, now: u64) -> Result<(), Fault> {
        // Unsupported TX/server replies and malformed bodies have no
        // state-changing interpretation in this receive-only profile.
        let Ok(message) = SessionPayloadV2::decode(packet) else {
            return Ok(());
        };
        match message {
            SessionPayloadV2::Discover => {
                let reply = SessionPayloadV2::DiscoveryReport(DiscoveryReportV2 {
                    boot: self.boot,
                    configuration: self.configuration,
                    capture_epoch: self.epoch,
                    state: self.state,
                    nominal_bitrate_bps: 500_000,
                })
                .to_packet(packet.request_id())
                .expect("valid discovery snapshot");
                self.enqueue(reply, Completion::None)?;
            }
            SessionPayloadV2::Start(proposal) => self.start(packet, proposal, now)?,
            SessionPayloadV2::Stop(identity) => self.stop(packet, identity, now)?,
            _ => {}
        }
        Ok(())
    }
    fn start(
        &mut self,
        request: &GatewayPacketV2,
        proposal: CaptureProposalV2,
        now: u64,
    ) -> Result<(), Fault> {
        let context = RefusalContextV2::Proposal(proposal);
        if let Some((id, cached)) = self.ready
            && (cached.proposal.boot, cached.proposal.nonce, id)
                == (proposal.boot, proposal.nonce, request.request_id())
        {
            if cached.proposal == proposal {
                if self.state == CaptureStateV2::Starting {
                    return Ok(());
                }
                if self.state == CaptureStateV2::Capturing {
                    return self.enqueue(
                        SessionPayloadV2::Ready(cached).to_packet(id).unwrap(),
                        Completion::None,
                    );
                }
            }
            return self.refuse(request, RefusalReasonV2::StaleIdentity, context);
        }
        if matches!(
            self.state,
            CaptureStateV2::Starting | CaptureStateV2::Stopping
        ) {
            return self.refuse(request, RefusalReasonV2::Busy, context);
        }
        if proposal.boot != self.boot || proposal.predecessor_epoch != self.epoch {
            return self.refuse(request, RefusalReasonV2::StaleIdentity, context);
        }
        if self.sequence == u64::MAX {
            return self.refuse(request, RefusalReasonV2::Exhausted, context);
        }
        let Some(epoch) = self.epoch.checked_add(1) else {
            return self.refuse(request, RefusalReasonV2::Exhausted, context);
        };
        let ready = ReadyV2 {
            proposal,
            capture_epoch: epoch,
            configuration: self.configuration,
            next_sequence: self.sequence,
            device_time_us: now,
            nominal_bitrate_bps: 500_000,
        };
        // Reserve the control slot before fencing; old queued packets already
        // carry their old identities, and stay ahead of this immutable Ready.
        self.enqueue(
            SessionPayloadV2::Ready(ready)
                .to_packet(request.request_id())
                .unwrap(),
            Completion::Ready,
        )?;
        self.ready = Some((request.request_id(), ready));
        self.epoch = epoch;
        self.identity = Some(CaptureIdentityV2 {
            boot: self.boot,
            capture_epoch: epoch,
            nonce: proposal.nonce,
        });
        self.state = CaptureStateV2::Starting;
        Ok(())
    }
    fn stop(
        &mut self,
        request: &GatewayPacketV2,
        identity: CaptureIdentityV2,
        now: u64,
    ) -> Result<(), Fault> {
        let context = RefusalContextV2::Identity(identity);
        if self.identity != Some(identity) {
            return self.refuse(request, RefusalReasonV2::StaleIdentity, context);
        }
        if let Some((id, closed, reply)) = &self.stopped
            && *id == request.request_id()
            && *closed == identity
        {
            if self.state == CaptureStateV2::Stopping {
                return Ok(());
            }
            if self.state == CaptureStateV2::Stopped {
                return self.enqueue(reply.clone(), Completion::None);
            }
        }
        if self.state != CaptureStateV2::Capturing {
            return self.refuse(request, RefusalReasonV2::Busy, context);
        }
        let reply = SessionPayloadV2::Stopped {
            identity,
            next_sequence: self.sequence,
            device_time_us: now,
            disposition: TxDispositionV2::None,
        }
        .to_packet(request.request_id())
        .expect("valid stop snapshot");
        self.enqueue(reply.clone(), Completion::Stopped)?;
        self.stopped = Some((request.request_id(), identity, reply));
        self.state = CaptureStateV2::Stopping;
        Ok(())
    }
    pub fn observe(&mut self, frame: CanFrame, now: u64) -> Result<bool, Fault> {
        self.clock(now)?;
        if self.state != CaptureStateV2::Capturing {
            return Ok(false);
        }
        let Some(next) = self.sequence.checked_add(1) else {
            return self.fault(Fault::Exhausted);
        };
        let evidence = EvidencePayloadV2 {
            metadata: EvidenceMetadataV2 {
                identity: self.identity.unwrap(),
                configuration: self.configuration,
                stream_sequence: self.sequence,
                device_time_us: now,
            },
            body: EvidenceBodyV2::Frame {
                capture_point: CanCapturePoint::AdapterBusCapture,
                frame,
            },
        };
        let Ok(packet) = evidence.to_packet() else {
            return self.fault(Fault::Source);
        };
        self.enqueue(packet, Completion::None)?;
        self.sequence = next;
        Ok(true)
    }
    /// A returned buffer is not a completed write or permission to activate.
    pub fn output(&self) -> Option<Vec<u8>> {
        if self.failure.is_some() {
            return None;
        }
        self.output
            .front()
            .map(|p| GatewayPacketV2Codec::encode(&p.packet))
    }
    pub fn complete_write(&mut self, bytes: usize) -> Result<(), Fault> {
        if let Some(fault) = self.failure {
            return Err(fault);
        }
        let Some(pending) = self.output.front() else {
            return self.fault(Fault::Write);
        };
        if GatewayPacketV2Codec::encode(&pending.packet).len() != bytes {
            return self.fault(Fault::Write);
        }
        let pending = self.output.pop_front().unwrap();
        match pending.completion {
            Completion::Ready => self.state = CaptureStateV2::Capturing,
            Completion::Stopped => self.state = CaptureStateV2::Stopped,
            Completion::None => {}
        }
        Ok(())
    }
}

/// A completed-loop witness, not an independent heartbeat or scheduler.
pub struct Witness {
    last: u64,
    last_sample: u64,
    level: bool,
    enabled: bool,
}
impl Witness {
    pub fn new(now: u64) -> Self {
        Self {
            last: now,
            last_sample: now,
            level: false,
            enabled: true,
        }
    }
    pub fn disable(&mut self) {
        self.enabled = false;
    }
    pub fn after_step(&mut self, now: u64) -> Option<bool> {
        if !self.enabled {
            return None;
        }
        if now < self.last_sample {
            self.disable();
            return None;
        }
        self.last_sample = now;
        if now - self.last < 100_000 {
            return None;
        }
        self.last = now;
        self.level = !self.level;
        Some(self.level)
    }
}

#[cfg(test)]
mod counter_tests {
    use super::*;
    #[test]
    fn exhausted_event_horizon_refuses_start_before_mutating_or_publishing_ready() {
        let mut r = Runtime::new(7, 11);
        r.sequence = u64::MAX;
        let proposal = CaptureProposalV2 {
            boot: 7,
            predecessor_epoch: 0,
            nonce: [1; 16],
        };
        let p = SessionPayloadV2::Start(proposal)
            .to_packet(GatewayRequestId::new(1))
            .unwrap();
        for byte in GatewayPacketV2Codec::encode(&p) {
            r.receive_byte(byte, 0).unwrap();
        }
        let reply = GatewayPacketV2Codec::decode_framed(&r.output().unwrap()).unwrap();
        assert!(matches!(
            SessionPayloadV2::decode(&reply),
            Ok(SessionPayloadV2::Refused {
                reason: RefusalReasonV2::Exhausted,
                ..
            })
        ));
        assert_eq!(r.state(), CaptureStateV2::Idle);
        assert_eq!(r.epoch, 0);
    }
}
pub mod uart_read_substages;
