//! One guarded owner around the actual RX reducer/outbox. No generic sender.
use super::*;
use cansim_physical::{
    gateway_fault_payload_v2::{FaultReport, FirstFault, FirstFaultLatch, decode_fault_request},
    gateway_packet_v2::GatewayPacketV2Type,
    gateway_session_payload_v2::SessionTerminalV2,
    gateway_tx_payload_v2::{
        TxControlV2, TxOperationV2, TxRejectionReasonV2 as Reject, TxRequestContextV2,
        TxRequestPayloadV2, TxResultBodyV2, TxResultPayloadV2, TxScopeV2,
    },
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    Fresh,
    Pending,
    Consumed,
}

#[cfg(test)]
mod tests {
    use super::*;
    fn feed(r: &mut Guarded, p: GatewayPacketV2) {
        for byte in GatewayPacketV2Codec::encode(&p) {
            r.receive_byte(byte, 0).unwrap();
        }
    }
    fn drain(r: &mut Guarded) {
        while let Some(bytes) = r.output() {
            r.complete_write(bytes.len()).unwrap();
        }
    }
    #[test]
    fn cancellation_needs_a_new_ready_floor_and_tx_counter_never_wraps() {
        let mut r = Guarded::new(7, 11);
        let proposal = CaptureProposalV2 {
            boot: 7,
            predecessor_epoch: 0,
            nonce: [1; 16],
        };
        feed(
            &mut r,
            SessionPayloadV2::Start(proposal)
                .to_packet(GatewayRequestId::new(1))
                .unwrap(),
        );
        drain(&mut r);
        let scope = r.scope().unwrap();
        feed(
            &mut r,
            TxRequestPayloadV2 {
                scope,
                control: TxControlV2::Arm,
            }
            .to_packet(GatewayRequestId::new(10))
            .unwrap(),
        );
        drain(&mut r);
        let token = r.grant.unwrap().token;
        feed(
            &mut r,
            TxRequestPayloadV2 {
                scope,
                control: TxControlV2::MoveTo {
                    grant_id: token,
                    target_ticks: 500,
                },
            }
            .to_packet(GatewayRequestId::new(11))
            .unwrap(),
        );
        r.rx.sequence = u64::MAX - 1;
        feed(
            &mut r,
            SessionPayloadV2::Start(CaptureProposalV2 {
                predecessor_epoch: 1,
                nonce: [2; 16],
                ..proposal
            })
            .to_packet(GatewayRequestId::new(20))
            .unwrap(),
        );
        assert_eq!(r.rx.epoch, 1);
        assert!(r.intent.is_some());
        assert!(r.grant.is_some());
        assert_eq!(r.rx.sequence, u64::MAX - 1);
        drain(&mut r);
        r.rx.sequence = 1;
        r.next_tx = u64::MAX;
        assert_eq!(
            r.dispatch(0, |_| panic!("counter exhaustion before enqueue")),
            Err(Fault::Exhausted)
        );
        assert_eq!(r.controller_tx_id(), None);
    }
}
#[derive(Clone, Copy)]
struct Grant {
    token: [u8; 16],
    expires: u64,
    used: Use,
}
#[derive(Clone, Copy)]
struct Intent {
    id: GatewayRequestId,
    request: TxRequestPayloadV2,
}
#[derive(Clone, Copy)]
struct Live {
    id: u64,
    intent: Intent,
}

pub struct Guarded {
    rx: Runtime,
    grant: Option<Grant>,
    intent: Option<Intent>,
    live: Option<Live>,
    uncertain: bool,
    next_grant: u64,
    next_tx: u64,
    disposition: TxDispositionV2,
    pending_stop: Option<(GatewayRequestId, CaptureIdentityV2)>,
    decoder: GatewayPacketV2StreamDecoder,
    partial: bool,
    discard: bool,
    diagnostic_enabled: bool,
    output_uncertain: bool,
    diagnostic: Option<GatewayPacketV2>,
    first_fault: FirstFaultLatch,
    restart: Option<cansim_physical::gateway_restart_payload_v2::RestartDiagnostics>,
    raw_reset: Option<(u8, u8)>,
}
impl Guarded {
    pub fn new(boot: u64, configuration: u64) -> Self {
        Self {
            rx: Runtime::new(boot, configuration),
            grant: None,
            intent: None,
            live: None,
            uncertain: false,
            next_grant: 1,
            next_tx: 1,
            disposition: TxDispositionV2::None,
            pending_stop: None,
            decoder: GatewayPacketV2StreamDecoder::new(),
            partial: false,
            discard: false,
            diagnostic_enabled: false,
            output_uncertain: false,
            diagnostic: None,
            first_fault: FirstFaultLatch::default(),
            restart: None,
            raw_reset: None,
        }
    }
    pub fn state(&self) -> CaptureStateV2 {
        self.rx.state()
    }
    pub fn failure(&self) -> Option<Fault> {
        self.rx.failure()
    }
    /// Record before continuing the passive loop; later faults cannot overwrite
    /// the cause. This changes diagnostics only, never source state or authority.
    pub fn record_first_fault(&mut self, fault: FirstFault) {
        self.first_fault.record(fault);
    }
    pub fn has_first_fault(&self) -> bool {
        self.first_fault.get().is_some()
    }
    pub fn set_restart_diagnostics(
        &mut self,
        value: cansim_physical::gateway_restart_payload_v2::RestartDiagnostics,
    ) {
        self.restart = Some(value);
    }
    pub fn set_raw_reset_reasons(&mut self, cpu0: u8, cpu1: u8) {
        self.raw_reset = Some((cpu0, cpu1));
    }
    fn fault_report(&self, id: GatewayRequestId, schema: u8) -> Result<GatewayPacketV2, Fault> {
        let fault = FaultReport {
            boot: self.rx.boot,
            configuration: self.rx.configuration,
            capture_epoch: self.rx.epoch,
            first: self.first_fault.get(),
        };
        if schema == 3 {
            let (cpu0_raw, cpu1_raw) = self.raw_reset.ok_or(Fault::Source)?;
            cansim_physical::gateway_raw_restart_v3::RawRestartReport {
                restart: cansim_physical::gateway_restart_payload_v2::RestartReport {
                    fault,
                    restart: self.restart.ok_or(Fault::Source)?,
                },
                cpu0_raw,
                cpu1_raw,
            }
            .to_packet(id)
        } else if schema == 2 {
            let mut restart = self.restart.ok_or(Fault::Source)?;
            // R5 consumers understand stage10, not the schema3 substages.
            if let Some(b) = restart.previous.as_mut()
                && matches!(b.stage, 11 | 12)
            {
                b.stage = 10;
            }
            cansim_physical::gateway_restart_payload_v2::RestartReport { fault, restart }
                .to_packet(id)
        } else {
            fault.to_packet(id)
        }
        .map_err(|_| Fault::Source)
    }
    pub fn controller_tx_id(&self) -> Option<u64> {
        self.live.map(|v| v.id)
    }
    /// An uncertain ordinary write must never enable failed-source diagnostics.
    pub fn write_failed(&mut self) {
        // Even if Source was first, an uncertain diagnostic write permanently
        // closes this separate lane; preserving Source must not replay bytes.
        self.diagnostic_enabled = false;
        self.output_uncertain = true;
        let _: Result<(), Fault> = self.fault(Fault::Write);
    }
    fn fault<T>(&mut self, fault: Fault) -> Result<T, Fault> {
        self.grant = None;
        self.rx.fault(fault)
    }
    fn clock(&mut self, now: u64) -> Result<(), Fault> {
        if let Err(e) = self.rx.clock(now) {
            return self.fault(e);
        }
        Ok(())
    }
    fn reserve(&mut self, count: usize, now: u64) -> Result<(), Fault> {
        self.clock(now)?;
        if self.rx.output.len() + count > 4 {
            return self.fault(Fault::Capacity);
        }
        if self.rx.sequence.checked_add(count as u64).is_none() {
            return self.fault(Fault::Exhausted);
        }
        Ok(())
    }
    fn result(
        &mut self,
        id: GatewayRequestId,
        body: TxResultBodyV2,
        now: u64,
    ) -> Result<(), Fault> {
        self.reserve(1, now)?;
        let metadata = EvidenceMetadataV2 {
            identity: self.rx.identity.ok_or(Fault::Source)?,
            configuration: self.rx.configuration,
            stream_sequence: self.rx.sequence,
            device_time_us: now,
        };
        let packet = TxResultPayloadV2 { metadata, body }
            .to_packet(id)
            .map_err(|_| Fault::Source)?;
        self.rx.enqueue(packet, Completion::None)?;
        self.rx.sequence += 1;
        Ok(())
    }
    fn reject(&mut self, intent: Intent, reason: Reject, now: u64) -> Result<(), Fault> {
        let operation = match intent.request.control {
            TxControlV2::Arm => TxOperationV2::Arm,
            TxControlV2::MoveTo { .. } => TxOperationV2::MoveTo,
            TxControlV2::Disarm { .. } => TxOperationV2::Disarm,
        };
        self.result(
            intent.id,
            TxResultBodyV2::Rejected {
                reason,
                request: Some(TxRequestContextV2 {
                    scope: intent.request.scope,
                    operation,
                }),
            },
            now,
        )
    }
    fn retire(&mut self, reason: Reject, now: u64) -> Result<(), Fault> {
        if let Some(intent) = self.intent {
            self.reject(intent, reason, now)?;
            self.intent = None;
        }
        Ok(())
    }
    fn scope(&self) -> Option<TxScopeV2> {
        self.rx.identity.map(|identity| TxScopeV2 {
            identity,
            configuration: self.rx.configuration,
        })
    }
    fn request(&mut self, q: Intent, now: u64) -> Result<(), Fault> {
        if self.rx.state != CaptureStateV2::Capturing {
            return Ok(());
        }
        if self.scope() != Some(q.request.scope) {
            return self.reject(q, Reject::StaleScope, now);
        }
        if (self.uncertain && !matches!(q.request.control, TxControlV2::Disarm { .. }))
            || (self.live.is_some() && matches!(q.request.control, TxControlV2::Arm))
        {
            return self.reject(q, Reject::ControllerFault, now);
        }
        // Reserve cancellation space only when this request can cancel. An
        // unrelated token needs one rejection, not a spurious capacity fault.
        let retire = self.intent.is_some()
            && !matches!(q.request.control, TxControlV2::Arm)
            && (matches!(q.request.control, TxControlV2::Disarm { grant_id }
                    if self.grant.is_some_and(|g| g.token == grant_id))
                || matches!(q.request.control, TxControlV2::MoveTo { .. })
                    && self.grant.is_some_and(|g| now >= g.expires));
        self.reserve(if retire { 2 } else { 1 }, now)?;
        if let TxControlV2::Arm = q.request.control {
            if self.grant.is_some() {
                return self.reject(q, Reject::NotArmed, now);
            }
            if self.next_grant == u64::MAX {
                return self.fault(Fault::Exhausted);
            }
            let Some(expires) = now.checked_add(30_000_000) else {
                return self.fault(Fault::Exhausted);
            };
            let mut token = [0; 16];
            token[..8].copy_from_slice(&self.next_grant.to_le_bytes());
            token[8..].copy_from_slice(&self.rx.epoch.to_le_bytes());
            self.result(
                q.id,
                TxResultBodyV2::Grant {
                    grant_id: token,
                    expires_at_us: expires,
                },
                now,
            )?;
            self.grant = Some(Grant {
                token,
                expires,
                used: Use::Fresh,
            });
            self.next_grant += 1;
            return Ok(());
        }
        let token = match q.request.control {
            TxControlV2::MoveTo { grant_id, .. } | TxControlV2::Disarm { grant_id } => grant_id,
            _ => unreachable!(),
        };
        if self.uncertain {
            let expected = self.live.map(|v| match v.intent.request.control {
                TxControlV2::MoveTo { grant_id, .. } => grant_id,
                _ => unreachable!(),
            });
            return if expected == Some(token) {
                self.result(q.id, TxResultBodyV2::Disarmed { grant_id: token }, now)
            } else {
                self.reject(q, Reject::GrantMismatch, now)
            };
        }
        let Some(mut grant) = self.grant else {
            return self.reject(q, Reject::NotArmed, now);
        };
        if matches!(q.request.control, TxControlV2::Disarm { .. }) {
            // The lease limits sending, not revoking that exact retained token.
            // Check identity before mutation; never extend expiry or retire live
            // controller work merely because the operator disarmed late.
            if token != grant.token {
                return self.reject(q, Reject::GrantMismatch, now);
            }
            self.retire(
                if now >= grant.expires {
                    Reject::Expired
                } else {
                    Reject::SessionFenced
                },
                now,
            )?;
            self.grant = None;
            return self.result(q.id, TxResultBodyV2::Disarmed { grant_id: token }, now);
        }
        if now >= grant.expires {
            self.retire(Reject::Expired, now)?;
            self.grant = None;
            return self.reject(q, Reject::Expired, now);
        }
        if token != grant.token {
            return self.reject(q, Reject::GrantMismatch, now);
        }
        match q.request.control {
            TxControlV2::MoveTo { .. } => {
                if grant.used != Use::Fresh {
                    return self.reject(q, Reject::AlreadyConsumed, now);
                }
                grant.used = Use::Pending;
                self.grant = Some(grant);
                self.intent = Some(q);
                Ok(())
            }
            _ => unreachable!(),
        }
    }
    fn packet(&mut self, p: &GatewayPacketV2, now: u64) -> Result<(), Fault> {
        let raw = cansim_physical::gateway_raw_restart_v3::decode_raw_restart_request(p).is_ok()
            && self.restart.is_some()
            && self.raw_reset.is_some();
        let extended = cansim_physical::gateway_restart_payload_v2::decode_restart_request(p)
            .is_ok()
            && self.restart.is_some();
        if decode_fault_request(p).is_ok() || extended || raw {
            return self.rx.enqueue(
                self.fault_report(
                    p.request_id(),
                    if raw {
                        3
                    } else if extended {
                        2
                    } else {
                        1
                    },
                )?,
                Completion::None,
            );
        }
        if p.packet_type() == GatewayPacketV2Type::TxRequest {
            if let Ok(request) = TxRequestPayloadV2::decode(p) {
                return self.request(
                    Intent {
                        id: p.request_id(),
                        request,
                    },
                    now,
                );
            }
            return Ok(());
        }
        let Ok(message) = SessionPayloadV2::decode(p) else {
            return Ok(());
        };
        if self.pending_stop.is_some() {
            return Ok(());
        }
        if !matches!(
            message,
            SessionPayloadV2::Start(_) | SessionPayloadV2::Stop(_)
        ) {
            return self.rx.receive_packet(p, now);
        }
        let mut staged = self.rx.transition_preview();
        let preview = staged.receive_packet(p, now);
        // No inferred transition: duplicates/refusals use the same real RX
        // reducer and do not invalidate a grant or cancel a queued target.
        let fresh_start = staged.epoch != self.rx.epoch;
        let fresh_stop =
            self.rx.state == CaptureStateV2::Capturing && staged.state == CaptureStateV2::Stopping;
        if preview.is_err() || (!fresh_start && !fresh_stop) {
            return self.rx.receive_packet(p, now);
        }
        if fresh_start && self.live.is_some() {
            let SessionPayloadV2::Start(proposal) = message else {
                unreachable!()
            };
            return self.rx.refuse(
                p,
                RefusalReasonV2::Busy,
                RefusalContextV2::Proposal(proposal),
            );
        }
        if fresh_start && self.intent.is_some() {
            let SessionPayloadV2::Start(proposal) = message else {
                unreachable!()
            };
            if self.rx.sequence >= u64::MAX - 1 {
                return self.rx.refuse(
                    p,
                    RefusalReasonV2::Exhausted,
                    RefusalContextV2::Proposal(proposal),
                );
            }
            if self.rx.output.len() >= 4 {
                return self.rx.refuse(
                    p,
                    RefusalReasonV2::Capacity,
                    RefusalContextV2::Proposal(proposal),
                );
            }
        }
        self.retire(Reject::SessionFenced, now)?;
        self.grant = None;
        if fresh_stop && self.live.is_some() {
            let SessionPayloadV2::Stop(identity) = message else {
                unreachable!()
            };
            self.pending_stop = Some((p.request_id(), identity));
            self.rx.state = CaptureStateV2::Stopping;
            return Ok(());
        }
        self.rx.receive_packet(p, now)?;
        if fresh_start {
            self.disposition = TxDispositionV2::None;
            self.uncertain = false;
        }
        if fresh_stop {
            self.replace_stopped_disposition()?;
        }
        Ok(())
    }
    fn replace_stopped_disposition(&mut self) -> Result<(), Fault> {
        let Some((_, _, cached)) = self.rx.stopped.as_mut() else {
            return self.fault(Fault::Source);
        };
        let Ok(SessionPayloadV2::Stopped {
            identity,
            next_sequence,
            device_time_us,
            ..
        }) = SessionPayloadV2::decode(cached)
        else {
            return self.fault(Fault::Source);
        };
        let packet = SessionPayloadV2::Stopped {
            identity,
            next_sequence,
            device_time_us,
            disposition: self.disposition,
        }
        .to_packet(cached.request_id())
        .map_err(|_| Fault::Source)?;
        *cached = packet.clone();
        let Some(reply) = self.rx.output.back_mut() else {
            return self.fault(Fault::Source);
        };
        reply.packet = packet;
        Ok(())
    }
    pub fn receive_byte(&mut self, byte: u8, now: u64) -> Result<(), Fault> {
        if self.rx.failure.is_some() {
            if !self.diagnostic_enabled {
                return Ok(());
            }
            if self.discard {
                if byte == 0 {
                    self.discard = false
                }
                return Ok(());
            }
            for p in self.decoder.push(&[byte]).into_iter().flatten() {
                let raw = cansim_physical::gateway_raw_restart_v3::decode_raw_restart_request(&p)
                    .is_ok()
                    && self.restart.is_some()
                    && self.raw_reset.is_some();
                let extended =
                    cansim_physical::gateway_restart_payload_v2::decode_restart_request(&p).is_ok()
                        && self.restart.is_some();
                if self.diagnostic.is_none()
                    && (decode_fault_request(&p).is_ok() || extended || raw)
                {
                    match self.fault_report(
                        p.request_id(),
                        if raw {
                            3
                        } else if extended {
                            2
                        } else {
                            1
                        },
                    ) {
                        Ok(report) => self.diagnostic = Some(report),
                        Err(e) => {
                            self.diagnostic_enabled = false;
                            return Err(e);
                        }
                    }
                    continue;
                }
                if self.diagnostic.is_none()
                    && matches!(SessionPayloadV2::decode(&p), Ok(SessionPayloadV2::Discover))
                {
                    self.diagnostic = Some(
                        SessionPayloadV2::DiscoveryReport(DiscoveryReportV2 {
                            boot: self.rx.boot,
                            configuration: self.rx.configuration,
                            capture_epoch: self.rx.epoch,
                            state: CaptureStateV2::Failed,
                            nominal_bitrate_bps: 500_000,
                        })
                        .to_packet(p.request_id())
                        .unwrap(),
                    );
                }
            }
            return Ok(());
        }
        self.clock(now)?;
        self.partial = byte != 0;
        for p in self.decoder.push(&[byte]).into_iter().flatten() {
            if let Err(e) = self.packet(&p, now) {
                return self.fault(e);
            }
        }
        Ok(())
    }
    pub fn dispatch(
        &mut self,
        now: u64,
        mut enqueue: impl FnMut(&CanFrame) -> bool,
    ) -> Result<bool, Fault> {
        self.clock(now)?;
        let Some(intent) = self.intent else {
            return Ok(false);
        };
        if self.live.is_some() || self.rx.state != CaptureStateV2::Capturing {
            return Ok(false);
        }
        if self.scope() != Some(intent.request.scope) {
            return self.fault(Fault::Source);
        }
        // Reserve both Accepted and a terminal BEFORE irreversible admission.
        self.reserve(2, now)?;
        if self.next_tx == u64::MAX {
            return self.fault(Fault::Exhausted);
        }
        let Some(mut grant) = self.grant else {
            return self.fault(Fault::Source);
        };
        if now >= grant.expires {
            self.retire(Reject::Expired, now)?;
            self.grant = None;
            return Ok(false);
        }
        let TxControlV2::MoveTo {
            target_ticks,
            grant_id,
        } = intent.request.control
        else {
            return self.fault(Fault::Source);
        };
        if grant.used != Use::Pending || grant.token != grant_id || target_ticks > 1000 {
            return self.fault(Fault::Source);
        }
        let frame = CanFrame::classic_data(
            CanIdentifier::standard(0x100).unwrap(),
            &[target_ticks as u8, (target_ticks >> 8) as u8, 1],
        )
        .map_err(|_| Fault::Source)?;
        grant.used = Use::Consumed;
        self.grant = Some(grant);
        self.intent = None;
        if !enqueue(&frame) {
            self.reject(intent, Reject::ControllerQueueUnavailable, now)?;
            return Ok(false);
        }
        let id = self.next_tx;
        self.next_tx += 1;
        self.live = Some(Live { id, intent });
        self.result(intent.id, TxResultBodyV2::Accepted { tx_id: id }, now)?;
        Ok(true)
    }
    pub fn complete(
        &mut self,
        id: u64,
        outcome: Option<SessionTerminalV2>,
        now: u64,
    ) -> Result<bool, Fault> {
        self.clock(now)?;
        let Some(live) = self.live else {
            return Ok(false);
        };
        if live.id != id || (outcome.is_none() && self.uncertain) {
            return Ok(false);
        }
        let body = match outcome {
            Some(outcome) => TxResultBodyV2::Terminal { tx_id: id, outcome },
            None => TxResultBodyV2::Unknown { tx_id: id },
        };
        self.result(live.intent.id, body, now)?;
        let Some(outcome) = outcome else {
            self.uncertain = true;
            self.grant = None;
            return Ok(true);
        };
        self.live = None;
        self.disposition = TxDispositionV2::Terminal { tx_id: id, outcome };
        if let Some((request_id, identity)) = self.pending_stop {
            let packet = SessionPayloadV2::Stopped {
                identity,
                next_sequence: self.rx.sequence,
                device_time_us: now,
                disposition: self.disposition,
            }
            .to_packet(request_id)
            .map_err(|_| Fault::Source)?;
            self.rx.enqueue(packet.clone(), Completion::Stopped)?;
            self.rx.stopped = Some((request_id, identity, packet));
            self.pending_stop = None;
        }
        Ok(true)
    }
    pub fn source_failed(&mut self, now: u64) {
        if self.rx.failure.is_some() {
            self.grant = None;
            // A reducer may latch Clock/Capacity before the platform sees its
            // error. Keep only passive diagnostics alive without replacing that
            // cause. Write uncertainty is a separate permanent output fence,
            // even when an earlier non-write fault remains the first cause.
            if !self.diagnostic_enabled
                && !self.output_uncertain
                && self.rx.failure != Some(Fault::Write)
            {
                self.diagnostic_enabled = true;
                self.discard = self.partial;
                self.decoder.reset();
            }
            return;
        }
        if let Some(live) = self.live
            && !self.uncertain
        {
            let _ = self.complete(live.id, None, now);
        }
        if self.rx.failure.is_none() {
            self.diagnostic_enabled = true;
            self.discard = self.partial;
            self.decoder.reset();
        }
        self.grant = None;
        self.rx.fail(Fault::Source);
    }
    /// Each consumed alert snapshot belongs before the next dispatch, never to
    /// future controller work. Contradictory/unsafe evidence retains Unknown.
    pub fn controller_alerts(
        &mut self,
        unsafe_source: bool,
        success: bool,
        failed: bool,
        now: u64,
    ) -> Result<(), Fault> {
        self.clock(now)?;
        if unsafe_source || (success && failed) {
            self.source_failed(now);
            return Err(self.rx.failure.unwrap());
        }
        if let Some(live) = self.live
            && (success || failed)
        {
            self.complete(
                live.id,
                Some(if success {
                    SessionTerminalV2::ControllerSuccess
                } else {
                    SessionTerminalV2::ControllerError
                }),
                now,
            )?;
        }
        Ok(())
    }
    pub fn observe(&mut self, frame: CanFrame, now: u64) -> Result<bool, Fault> {
        match self.rx.observe(frame, now) {
            Ok(v) => Ok(v),
            Err(e) => self.fault(e),
        }
    }
    pub fn output(&self) -> Option<Vec<u8>> {
        if self.rx.failure.is_some() {
            return self
                .diagnostic
                .as_ref()
                .filter(|_| self.diagnostic_enabled)
                .map(GatewayPacketV2Codec::encode);
        }
        self.rx.output()
    }
    pub fn complete_write(&mut self, n: usize) -> Result<(), Fault> {
        if self.rx.failure.is_some() {
            if !self.diagnostic_enabled
                || self
                    .diagnostic
                    .as_ref()
                    .is_none_or(|p| GatewayPacketV2Codec::encode(p).len() != n)
            {
                self.diagnostic_enabled = false;
                self.output_uncertain = true;
                return Err(Fault::Write);
            }
            self.diagnostic = None;
            return Ok(());
        }
        match self.rx.complete_write(n) {
            Ok(()) => Ok(()),
            Err(e) => {
                if e == Fault::Write {
                    self.output_uncertain = true;
                }
                self.fault(e)
            }
        }
    }
}
