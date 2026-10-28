//! Audited fixed-command cycles; see docs/plans/python-defined-motor-workspace.md.
//! The default finite owner remains one-cycle. Child module of
//! RX owner so the only new writer stays private, not a public raw-send bypass.
use super::*;
use crate::{
    GuardedAuditCloseV1, GuardedAuditClosureV1, GuardedAuditContextV1, GuardedAuditEntryV1,
    GuardedAuditReasonV1, GuardedAuditSubmissionV1, GuardedAuditWorkerSnapshotV1,
    GuardedAuditWorkerV1, GuardedCommandCorrelationV2, GuardedCommandPhaseV2,
    GuardedCommandSnapshotV2,
};
use cansim_core::CanCapturePoint;
use cansim_physical::gateway_tx_payload_v2::{
    TxControlV2, TxRequestPayloadV2, TxResultBodyV2, TxScopeV2,
};

const AUDIT_RESERVE: usize = 32;
const REPEATING_CYCLES: usize = 32;
const GROWING_CYCLE_RESERVE: usize = 40;
const GROWING_CYCLE_BYTES: u64 = GROWING_CYCLE_RESERVE as u64 * (512 + 12);
const PENDING_US: u64 = 1_500_000;

/// Target restrictions only, never a grant or a physical-preflight receipt.
/// ReducedRange records a correlated neutral controller success, not ECU/PWM
/// acceptance or measured neutral. ECU-only reset is not observable here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardedMotorTargetPolicyV2 {
    DisconnectedFixture,
    ServoNeutralRequired,
    ServoReducedRange,
}
impl GuardedMotorTargetPolicyV2 {
    fn admits(self, target: u16) -> bool {
        match self {
            Self::DisconnectedFixture => target <= 1000,
            Self::ServoNeutralRequired => target == 500,
            Self::ServoReducedRange => (400..=600).contains(&target),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardedMotorSessionV2Snapshot {
    pub target_policy: GuardedMotorTargetPolicyV2,
    pub source_state: Option<RxSessionV2State>,
    pub commands: Vec<GuardedCommandSnapshotV2>,
    pub cycles_started: usize,
    pub cycle_limit: usize,
    pub audit_growing: bool,
    pub audit_remaining_bytes: Option<u64>,
    pub control_budget_reached: bool,
    /// Historical display eviction only; full required audit remains on disk.
    pub commands_omitted: u64,
    /// Current application policy, never inferred from all historical rows.
    pub can_arm: bool,
    pub can_target: bool,
    pub can_disarm: bool,
    pub pending: Option<GatewayRequestId>,
    /// Unused target permission at the last sampled time. False does not mean
    /// Disarm was confirmed or an actuator stopped; the revoke token may remain.
    pub armed: bool,
    /// Matching gateway Disarmed evidence, historical after resource close.
    pub disarm_confirmed: bool,
    pub grant_host_deadline_us: Option<u64>,
    pub first_fault: Option<String>,
    pub audit_failure: Option<String>,
    pub audit_gap: bool,
    /// Compact-audit coalescing, not dropped CAN/source input. Original packet
    /// observations are separate from compact audit; rolling monitors may evict
    /// them unless optional traffic recording retains them.
    pub coalesced_audit_evidence: usize,
}
struct Command {
    intent: u32,
    write: RxSessionV2Record,
    correlation: GuardedCommandCorrelationV2,
    ticket: Option<GuardedAuditSubmissionV1>,
    evidence_mask: u8,
}
#[derive(Clone, Copy)]
struct Grant {
    id: [u8; 16],
    device_expiry: u64,
    host_deadline: u64,
    used: bool,
}
/// Explicitly consumes one healthy guarded observer and fresh matching audit.
/// Caller drives bounded poll independent of presentation; no native, serial
/// opener or automatic control action is provided by this software component.
pub struct GuardedMotorSessionV2Owner<P: RxSessionV2Port, C: FnMut() -> u64> {
    rx: Option<RxSessionV2Owner<P, C>>,
    audit: GuardedAuditWorkerV1,
    context: GuardedAuditContextV1,
    seen: usize,
    entries: Vec<GuardedAuditEntryV1>,
    commands: Vec<Command>,
    history: std::collections::VecDeque<GuardedCommandSnapshotV2>,
    commands_omitted: u64,
    growing: bool,
    next_entry: u32,
    retirement: Option<GuardedAuditSubmissionV1>,
    cycle_retired: bool,
    cycle_limit: usize,
    target_policy: GuardedMotorTargetPolicyV2,
    cycles_started: usize,
    cycle_start: usize,
    cycle_entry_start: usize,
    request_base: u32,
    pending: Option<usize>,
    grant: Option<Grant>,
    latest_device_time: u64,
    first_fault: Option<String>,
    audit_failure: Option<String>,
    audit_gap: bool,
    later_status: bool,
    unowned_recorded: bool,
    source_fault_recorded: bool,
    coalesced_audit_evidence: usize,
    closed_at: Option<HostReceiptTimeUs>,
}
impl<P: RxSessionV2Port, C: FnMut() -> u64> GuardedMotorSessionV2Owner<P, C> {
    /// Immutable captured identity for passive projections, not a control grant.
    pub(crate) fn presentation_scope(&self) -> TxScopeV2 {
        self.context.scope
    }
    /// Background ownership keeps this reservation until explicit worker join,
    /// including after the inner source closes or unwinds. Not a second port.
    pub(crate) fn reservation(&self) -> Option<Arc<ConnectionReservation>> {
        self.rx.as_ref().map(|rx| rx._lease.clone())
    }
    pub fn attach(rx: RxSessionV2Owner<P, C>, audit: GuardedAuditWorkerV1) -> Result<Self, String> {
        Self::attach_with_limit(
            rx,
            audit,
            1,
            false,
            GuardedMotorTargetPolicyV2::DisconnectedFixture,
        )
    }
    /// Explicit repeated-command policy. Finite required audit is preserved,
    /// not reset/reopened between movements; capture remains independent.
    pub fn attach_repeating(
        rx: RxSessionV2Owner<P, C>,
        audit: GuardedAuditWorkerV1,
    ) -> Result<Self, String> {
        Self::attach_with_limit(
            rx,
            audit,
            REPEATING_CYCLES,
            false,
            GuardedMotorTargetPolicyV2::DisconnectedFixture,
        )
    }
    pub fn attach_growing(
        rx: RxSessionV2Owner<P, C>,
        audit: GuardedAuditWorkerV1,
    ) -> Result<Self, String> {
        // Request/audit indexes are checked, finite wire identities. Growing
        // storage removes small lifetime budgets, not counter exhaustion.
        Self::attach_growing_with_policy(rx, audit, GuardedMotorTargetPolicyV2::DisconnectedFixture)
    }
    /// Narrow host preparation for the optional neutral-first ECU servo image.
    /// Does not open, arm, send neutral, attest wiring or authorize powered HIL.
    /// Native Connect deliberately does not select this API yet. The caller
    /// still needs explicit powered preflight; the ECU retains its own guard.
    pub fn attach_growing_servo_demo(
        rx: RxSessionV2Owner<P, C>,
        audit: GuardedAuditWorkerV1,
    ) -> Result<Self, String> {
        Self::attach_growing_with_policy(
            rx,
            audit,
            GuardedMotorTargetPolicyV2::ServoNeutralRequired,
        )
    }
    fn attach_growing_with_policy(
        rx: RxSessionV2Owner<P, C>,
        audit: GuardedAuditWorkerV1,
        policy: GuardedMotorTargetPolicyV2,
    ) -> Result<Self, String> {
        Self::attach_with_limit(rx, audit, (u32::MAX as usize - 16) / 3, true, policy)
    }
    fn attach_with_limit(
        rx: RxSessionV2Owner<P, C>,
        audit: GuardedAuditWorkerV1,
        cycle_limit: usize,
        growing: bool,
        target_policy: GuardedMotorTargetPolicyV2,
    ) -> Result<Self, String> {
        let (context, device_time) = match Self::validate_attachment(&rx, &audit, growing) {
            Ok(value) => value,
            Err(e) => {
                // Even a refused, already-used sink could be blocked. Release
                // source ownership before any sink destructor joins its worker.
                drop(rx);
                drop(audit);
                return Err(e);
            }
        };
        let seen = rx.records.len();
        Ok(Self {
            rx: Some(rx),
            audit,
            context,
            seen,
            entries: Vec::with_capacity(AUDIT_RESERVE),
            commands: Vec::with_capacity(3),
            history: std::collections::VecDeque::with_capacity(64),
            commands_omitted: 0,
            growing,
            next_entry: 0,
            retirement: None,
            cycle_retired: false,
            cycle_limit,
            target_policy,
            cycles_started: 0,
            cycle_start: 0,
            cycle_entry_start: 0,
            request_base: 10,
            pending: None,
            grant: None,
            latest_device_time: device_time,
            first_fault: None,
            audit_failure: None,
            audit_gap: false,
            later_status: false,
            unowned_recorded: false,
            source_fault_recorded: false,
            coalesced_audit_evidence: 0,
            closed_at: None,
        })
    }
    fn validate_attachment(
        rx: &RxSessionV2Owner<P, C>,
        audit: &GuardedAuditWorkerV1,
        growing: bool,
    ) -> Result<(GuardedAuditContextV1, u64), String> {
        let a = audit.handle().snapshot()?;
        if audit.capacity()
            < if growing {
                GROWING_CYCLE_RESERVE
            } else {
                AUDIT_RESERVE
            }
            || a.growing != growing
            || a.submitted != 0
            || !a.accepting
            || a.first_failure.is_some()
            || !rx.observe_guarded_results
            || rx.bitrate != 500000
            || rx.state != RxSessionV2State::Capturing
            || rx.first_fault.is_some()
        {
            return Err("healthy guarded capture and fresh >=32 audit reservation required".into());
        }
        let ready = rx
            .records
            .iter()
            .find_map(|r| match r {
                RxSessionV2Record::Admission(a) => match a.classification {
                    CaptureAdmissionKindV2::Ready {
                        value,
                        duplicate: false,
                    } => Some(value),
                    _ => None,
                },
                _ => None,
            })
            .ok_or("missing current Ready")?;
        let scope = TxScopeV2 {
            identity: cansim_physical::gateway_session_payload_v2::CaptureIdentityV2 {
                boot: ready.proposal.boot,
                capture_epoch: ready.capture_epoch,
                nonce: ready.proposal.nonce,
            },
            configuration: ready.configuration,
        };
        let report = rx.report.ok_or("missing retained discovery report")?;
        if report.boot != ready.proposal.boot
            || report.capture_epoch != ready.proposal.predecessor_epoch
            || report.configuration != ready.configuration
            || report.nominal_bitrate_bps != ready.nominal_bitrate_bps
        {
            return Err("discovery and Ready disagree on selected scope/profile".into());
        }
        if scope != a.context.scope || rx.records.iter().any(|r| matches!(r,
            RxSessionV2Record::Admission(a) if matches!(a.classification,CaptureAdmissionKindV2::TxEvidence{..}))) {
            return Err("audit scope mismatch or prior unowned control evidence".into());
        }
        Ok((a.context, ready.device_time_us))
    }
    fn now(&mut self) -> Result<u64, String> {
        self.rx
            .as_mut()
            .ok_or("source closed")?
            .now()
            .ok_or_else(|| "host clock fault".into())
    }
    fn source_healthy(&self) -> bool {
        self.rx
            .as_ref()
            .is_some_and(|r| r.state == RxSessionV2State::Capturing && r.first_fault.is_none())
    }
    fn audit_health(&mut self) {
        let failure = match self.audit.handle().snapshot() {
            Ok(s) if s.accepting && s.first_failure.is_none() => None,
            Ok(s) => Some(
                s.first_failure
                    .unwrap_or_else(|| "required audit closed".into()),
            ),
            Err(e) => Some(e),
        };
        if let Some(e) = failure {
            self.audit_failure.get_or_insert(detail(e));
            self.audit_gap = true;
        }
    }
    fn record(&mut self, e: GuardedAuditEntryV1) -> Option<GuardedAuditSubmissionV1> {
        // Reserve a whole cycle, not unbounded history. Repeated cycles share
        // the existing v1 store's <=1024 entries/96 intents/<1MiB envelope.
        // Ordinary periodic frames never consume required audit capacity.
        if self.next_entry == u32::MAX
            || self.entries.len()
                == if self.growing {
                    GROWING_CYCLE_RESERVE
                } else {
                    AUDIT_RESERVE * self.cycle_limit
                }
            || (!self.growing && self.entries.len() - self.cycle_entry_start == AUDIT_RESERVE)
        {
            self.audit_failure
                .get_or_insert("reserved audit budget exhausted".into());
            self.audit_gap = true;
            return None;
        }
        let ticket = if self.audit_failure.is_none() {
            match self.audit.submit(&e) {
                Ok(t) => Some(t),
                Err(e) => {
                    self.audit_failure.get_or_insert(detail(e));
                    None
                }
            }
        } else {
            None
        };
        self.audit_gap |= ticket.is_none();
        self.next_entry += 1;
        self.entries.push(e);
        ticket
    }
    fn cancel(&mut self, reason: GuardedAuditReasonV1, now: u64) {
        if let Some(i) = self.pending.take() {
            self.record(GuardedAuditEntryV1::HostDecision {
                intent: Some(self.commands[i].intent),
                at: HostReceiptTimeUs::new(now),
                reason,
                detail: "pending intent canceled before dispatch".into(),
            });
        }
    }
    fn fault(&mut self, reason: &str, now: u64) {
        if self.first_fault.is_none() {
            self.first_fault = Some(detail(reason));
            self.record(GuardedAuditEntryV1::HostDecision {
                intent: None,
                at: HostReceiptTimeUs::new(now),
                reason: GuardedAuditReasonV1::SourceFault,
                detail: detail(reason),
            });
        }
        self.cancel(GuardedAuditReasonV1::Canceled, now);
    }
    fn stage(&mut self, control: TxControlV2, id: u32, now: u64) -> Result<(), String> {
        if self.pending.is_some() || !self.source_healthy() {
            return Err("source unavailable or pending command".into());
        }
        let packet = TxRequestPayloadV2 {
            scope: self.context.scope,
            control,
        }
        .to_packet(GatewayRequestId::new(id))
        .map_err(|e| e.to_string())?;
        let write = RxSessionV2Record::Write {
            at: HostReceiptTimeUs::new(now),
            finished_at: None,
            bytes: GatewayPacketV2Codec::encode(&packet),
            outcome: RxSessionV2WriteOutcome::Pending,
        };
        let correlation =
            GuardedCommandCorrelationV2::prepare(&write).map_err(|e| e.to_string())?;
        let intent = self.next_entry;
        let ticket = self.record(GuardedAuditEntryV1::Intent {
            write: write.clone(),
        });
        self.pending = Some(self.commands.len());
        self.commands.push(Command {
            intent,
            write,
            correlation,
            ticket,
            evidence_mask: 0,
        });
        Ok(())
    }
    pub fn request_arm(&mut self) -> Result<(), String> {
        self.audit_health();
        let now = self.now()?;
        if !self.can_arm() {
            return Err(
                "Arm unavailable: cycle unsettled, audit pending, fault or cycle budget exhausted"
                    .into(),
            );
        }
        let base = 10 + self.cycles_started as u32 * 3;
        // Capture reserves IDs1/99/100. Do not reuse command identities or
        // allow a delayed previous-cycle result to correlate to a new move.
        let base = if base >= 97 { base + 4 } else { base };
        self.cycle_start = self.commands.len();
        self.cycle_entry_start = self.entries.len();
        self.request_base = base;
        self.cycle_retired = false;
        self.stage(TxControlV2::Arm, base, now)?;
        self.cycles_started += 1;
        Ok(())
    }
    fn current_commands(&self) -> &[Command] {
        &self.commands[self.cycle_start..]
    }
    fn current_disarm_confirmed(&self) -> bool {
        self.cycle_retired
            || self
                .current_commands()
                .iter()
                .any(|c| c.correlation.snapshot().phase == GuardedCommandPhaseV2::DisableObserved)
    }
    fn can_arm(&self) -> bool {
        self.source_healthy()
            && self.pending.is_none()
            && self.first_fault.is_none()
            && self.audit_failure.is_none()
            && self.cycles_started < self.cycle_limit
            && !self.control_budget_reached()
            && self.retirement.is_none()
            && self.audit.handle().snapshot().is_ok_and(|a| {
                a.accepting && a.first_failure.is_none() && a.acknowledged == a.submitted
            })
            && (self.cycles_started == 0
                || self.cycle_retired
                || (!self.growing && self.cycle_complete()))
    }
    fn control_budget_reached(&self) -> bool {
        self.cycles_started >= self.cycle_limit
            || (self.growing
                && self
                    .audit
                    .handle()
                    .snapshot()
                    .ok()
                    .and_then(|s| s.remaining_bytes)
                    .is_none_or(|n| n < GROWING_CYCLE_BYTES))
    }
    fn cycle_complete(&self) -> bool {
        self.current_disarm_confirmed()
            && self.current_commands().iter().all(|c| {
                // A deliberate Disarm can arrive before an in-flight
                // target's terminal. That does NOT permit replacement.
                let s = c.correlation.snapshot();
                s.dispatch_finished_at.is_none()
                    || matches!(
                        s.phase,
                        GuardedCommandPhaseV2::GrantObserved { .. }
                            | GuardedCommandPhaseV2::TerminalObserved { .. }
                            | GuardedCommandPhaseV2::Rejected { .. }
                            | GuardedCommandPhaseV2::DisableObserved
                    )
            })
    }
    fn advance_retirement(&mut self, now: u64) {
        if !self.growing
            || self.cycle_retired
            || self.first_fault.is_some()
            || self.audit_failure.is_some()
            || !self.source_healthy()
        {
            return;
        }
        if let Some(ticket) = &self.retirement {
            if self
                .audit
                .handle()
                .acknowledgement(ticket)
                .ok()
                .flatten()
                .is_some()
            {
                for c in self.commands.drain(..) {
                    if self.history.len() == 64 {
                        self.history.pop_front();
                        self.commands_omitted += 1;
                    }
                    self.history.push_back(c.correlation.snapshot());
                }
                self.entries.clear();
                self.cycle_start = 0;
                self.cycle_entry_start = 0;
                self.retirement = None;
                self.cycle_retired = true;
            }
            return;
        }
        if self.pending.is_none()
            && self.cycle_complete()
            && self.audit.handle().snapshot().is_ok_and(|s| {
                s.acknowledged == s.submitted && s.accepting && s.first_failure.is_none()
            })
        {
            let last_request_id = self
                .commands
                .last()
                .unwrap()
                .correlation
                .snapshot()
                .request_id
                .value();
            // From admission onward, old results are unlinked/faulted and
            // status is no longer linked. No post-boundary intent reference
            // may reach storage while its exact ACK is still outstanding.
            self.later_status = true;
            self.retirement = self.record(GuardedAuditEntryV1::CycleBoundary {
                at: HostReceiptTimeUs::new(now),
                last_request_id,
            });
        }
    }
    fn can_target(&self, now: u64) -> bool {
        self.source_healthy()
            && self.pending.is_none()
            && self.first_fault.is_none()
            && self.audit_failure.is_none()
            && self.grant_valid(now)
            && !self.current_commands().iter().any(|c| {
                matches!(
                    c.correlation.snapshot().request.control,
                    TxControlV2::MoveTo { .. } | TxControlV2::Disarm { .. }
                )
            })
    }
    fn can_disarm(&self) -> bool {
        self.source_healthy()
            && self.grant.is_some()
            && !self.current_commands().iter().any(|c| {
                matches!(
                    c.correlation.snapshot().request.control,
                    TxControlV2::Disarm { .. }
                )
            })
    }
    fn grant_valid(&self, now: u64) -> bool {
        self.grant.is_some_and(|g| {
            !g.used && now < g.host_deadline && self.latest_device_time < g.device_expiry
        })
    }
    pub fn request_target(&mut self, target_ticks: u16) -> Result<(), String> {
        self.audit_health();
        let now = self.now()?;
        if !self.target_policy.admits(target_ticks) {
            return Err(match self.target_policy {
                GuardedMotorTargetPolicyV2::DisconnectedFixture => "target must be 0..1000 ticks",
                GuardedMotorTargetPolicyV2::ServoNeutralRequired => {
                    "servo policy requires neutral target500 and matching controller success first"
                }
                GuardedMotorTargetPolicyV2::ServoReducedRange => {
                    "servo policy restricts targets to 400..600 ticks"
                }
            }
            .into());
        }
        if !self.can_target(now) {
            return Err("target unavailable: permission, expiry, one-use or audit".into());
        }
        self.stage(
            TxControlV2::MoveTo {
                grant_id: self.grant.unwrap().id,
                target_ticks,
            },
            self.request_base + 1,
            now,
        )
    }
    pub fn request_disarm(&mut self) -> Result<(), String> {
        let now = self.now()?;
        self.audit_health();
        let g = self.grant.ok_or("no correlated grant to revoke")?;
        if !self.can_disarm() {
            return Err("Disarm unavailable on this source/cycle".into());
        }
        self.cancel(GuardedAuditReasonV1::Canceled, now);
        self.stage(
            TxControlV2::Disarm { grant_id: g.id },
            self.request_base + 2,
            now,
        )
    }
    pub fn cancel_pending(&mut self) -> Result<(), String> {
        let now = self.now()?;
        if self.pending.is_none() {
            return Err("no pending intent".into());
        }
        self.cancel(GuardedAuditReasonV1::Canceled, now);
        Ok(())
    }
    fn consume(
        &mut self,
        record: cansim_physical::gateway_capture_admission_v2::CaptureAdmissionRecordV2,
    ) {
        let now = record.received_at.value();
        match &record.classification {
            CaptureAdmissionKindV2::TxEvidence { value, .. } => {
                self.latest_device_time = value.metadata.device_time_us;
                let command = if self.retirement.is_some() || self.cycle_retired {
                    None
                } else {
                    self.commands.iter().position(|c| {
                        c.correlation.snapshot().request_id == record.packet.request_id()
                    })
                };
                // Each of six result kinds has a reserved first-evidence
                // slot per command. A duplicate/refusal storm cannot consume
                // the Terminal/Unknown slot. Full raw input remains in RX.
                let bit = match value.body {
                    TxResultBodyV2::Grant { .. } => 1,
                    TxResultBodyV2::Accepted { .. } => 2,
                    TxResultBodyV2::Terminal { .. } => 4,
                    TxResultBodyV2::Disarmed { .. } => 8,
                    TxResultBodyV2::Rejected { .. } => 16,
                    TxResultBodyV2::Unknown { .. } => 32,
                };
                let keep = if let Some(i) = command {
                    let keep = self.commands[i].evidence_mask & bit == 0;
                    self.commands[i].evidence_mask |= bit;
                    keep
                } else {
                    let keep = !self.unowned_recorded;
                    self.unowned_recorded = true;
                    keep
                };
                if keep {
                    self.record(GuardedAuditEntryV1::GatewayEvidence {
                        intent: command.map(|i| self.commands[i].intent),
                        record: record.clone(),
                    });
                } else {
                    self.coalesced_audit_evidence += 1;
                }
                let Some(i) = command else {
                    self.fault("unowned TX result", now);
                    return;
                };
                let result = self.commands[i].correlation.observe(&record);
                if let Err(e) = result {
                    self.fault(&e.to_string(), now);
                    return;
                }
                let c = self.commands[i].correlation.snapshot();
                // Consult the existing reducer only AFTER it validates scope,
                // request identity, dispatch receipt and Accepted controller ID.
                // Keep this constant-size restriction through history retirement.
                if self.target_policy == GuardedMotorTargetPolicyV2::ServoNeutralRequired
                    && self.first_fault.is_none()
                    && self.audit_failure.is_none()
                    && self.source_healthy()
                    && matches!(c.request.control, TxControlV2::MoveTo { target_ticks: 500, .. })
                    && matches!(c.phase, GuardedCommandPhaseV2::TerminalObserved {
                        outcome: cansim_physical::gateway_session_payload_v2::SessionTerminalV2::ControllerSuccess,
                        ..
                    })
                {
                    self.target_policy = GuardedMotorTargetPolicyV2::ServoReducedRange;
                }
                match c.phase {
                    GuardedCommandPhaseV2::GrantObserved {
                        grant_id,
                        expires_at_us,
                    } => {
                        // Start the duration budget BEFORE the peer could issue
                        // the grant; no cross-clock-origin subtraction. Final
                        // arrival-time validity is still checked by the gateway.
                        let duration = expires_at_us - value.metadata.device_time_us;
                        if let Some(deadline) = c.prepared_at.value().checked_add(duration) {
                            self.grant = Some(Grant {
                                id: grant_id,
                                device_expiry: expires_at_us,
                                host_deadline: deadline,
                                used: false,
                            });
                        } else {
                            self.fault("grant host budget overflow", now);
                        }
                    }
                    GuardedCommandPhaseV2::DisableObserved => self.grant = None,
                    _ => (),
                }
            }
            CaptureAdmissionKindV2::Evidence { value, concern } => {
                self.latest_device_time = value.metadata.device_time_us;
                if concern.is_some() && !self.source_fault_recorded {
                    self.source_fault_recorded = true;
                    self.record(GuardedAuditEntryV1::GatewayEvidence {
                        intent: None,
                        record: record.clone(),
                    });
                }
                if !self.later_status
                    && let EvidenceBodyV2::Frame {
                        capture_point: CanCapturePoint::AdapterBusCapture,
                        frame,
                    } = &value.body
                    && cansim_motor_target_v1::decode_motor_status(frame).is_ok()
                    && let Some(i) = self.commands.iter().rposition(|c| {
                        matches!(
                            c.correlation.snapshot().request.control,
                            TxControlV2::MoveTo { .. }
                        ) && c.correlation.snapshot().dispatch_finished_at.is_some()
                    })
                {
                    self.record(GuardedAuditEntryV1::GatewayEvidence {
                        intent: Some(self.commands[i].intent),
                        record: record.clone(),
                    });
                    self.later_status = true;
                }
            }
            CaptureAdmissionKindV2::Fault(_) if !self.source_fault_recorded => {
                self.source_fault_recorded = true;
                self.record(GuardedAuditEntryV1::GatewayEvidence {
                    intent: None,
                    record,
                });
            }
            _ => (),
        }
    }
    /// Intake first, then ACK/current-policy revalidation, then the sole write.
    /// Never waits for storage, retries a control or reopens a failed attempt.
    pub fn poll(&mut self) {
        let Some(rx) = &mut self.rx else {
            return;
        };
        rx.poll();
        let records: Vec<_> = rx.records[self.seen..]
            .iter()
            .filter_map(|r| match r {
                RxSessionV2Record::Admission(a) => Some(a.clone()),
                _ => None,
            })
            .collect();
        self.seen = rx.records.len();
        for r in records {
            self.consume(r);
        }
        let now = match self.now() {
            Ok(n) => n,
            Err(_) => self.rx.as_ref().and_then(|r| r.last_clock).unwrap_or(0),
        };
        if !self.source_healthy() {
            if self
                .rx
                .as_ref()
                .is_some_and(|r| r.state == RxSessionV2State::Failed)
            {
                self.fault("source no longer healthy Capturing", now);
            } else {
                self.cancel(GuardedAuditReasonV1::Canceled, now);
            }
            return;
        }
        self.audit_health();
        self.advance_retirement(now);
        let Some(i) = self.pending else {
            return;
        };
        if self.invalidate_pending(i, now) {
            return;
        }
        let disarm = matches!(
            self.commands[i].correlation.snapshot().request.control,
            TxControlV2::Disarm { .. }
        );
        let ack = self.commands[i]
            .ticket
            .as_ref()
            .and_then(|t| self.audit.handle().acknowledgement(t).ok().flatten());
        if ack.is_none() && !(disarm && self.audit_failure.is_some()) {
            return;
        }
        let rx = self.rx.as_ref().unwrap();
        if !rx.last_read_idle || !rx.at_packet_boundary {
            return;
        }
        // Time is sampled AFTER receipt lookup, not reused from the intake or
        // a pre-ACK check. This final barrier must still refuse a just-expired
        // command. There is no I/O/await between this check and the sole write.
        let Ok(now) = self.now() else {
            self.fault("dispatch clock invalid", now);
            return;
        };
        self.audit_health();
        if !self.source_healthy() || self.invalidate_pending(i, now) {
            return;
        }
        self.dispatch(i);
    }
    fn invalidate_pending(&mut self, i: usize, now: u64) -> bool {
        let c = self.commands[i].correlation.snapshot();
        if matches!(c.request.control, TxControlV2::Disarm { .. }) {
            return false;
        }
        let reason = if self.audit_failure.is_some() {
            Some(GuardedAuditReasonV1::AuditUnavailable)
        } else if self.first_fault.is_some() {
            Some(GuardedAuditReasonV1::Canceled)
        } else if now.saturating_sub(c.prepared_at.value()) >= PENDING_US
            || matches!(c.request.control, TxControlV2::MoveTo { .. }) && !self.grant_valid(now)
        {
            self.first_fault = Some("pending command expired before dispatch".into());
            Some(GuardedAuditReasonV1::Expired)
        } else {
            None
        };
        if let Some(reason) = reason {
            self.cancel(reason, now);
            true
        } else {
            false
        }
    }
    fn dispatch(&mut self, i: usize) {
        let write = self.commands[i].write.clone();
        let RxSessionV2Record::Write { bytes, .. } = &write else {
            unreachable!()
        };
        let rx = self.rx.as_mut().unwrap();
        let index = rx.records.len();
        if !rx.retain(write.clone(), bytes.len()) {
            let now = rx.last_clock.unwrap_or(0);
            self.fault("required source evidence retention exhausted", now);
            return;
        }
        // From here the write may have reached the peer even on Err. A target
        // is consumed once and cannot become retryable through any late ACK.
        if matches!(
            self.commands[i].correlation.snapshot().request.control,
            TxControlV2::MoveTo { .. }
        ) {
            self.grant.as_mut().unwrap().used = true;
            self.later_status = false;
        }
        self.pending = None;
        let result = rx.port.as_mut().unwrap().write_frame(bytes);
        let end = rx.now();
        let mut settled = write;
        if let RxSessionV2Record::Write {
            finished_at,
            outcome,
            ..
        } = &mut settled
        {
            *finished_at = end.map(HostReceiptTimeUs::new);
            *outcome = result.as_ref().map_or_else(
                |e| RxSessionV2WriteOutcome::Uncertain(detail(e.clone())),
                |_| RxSessionV2WriteOutcome::LocallyAccepted,
            );
        }
        rx.records[index] = settled.clone();
        if let Err(e) = result {
            rx.fail(format!("uncertain guarded write: {e}"));
        }
        if let Some(end) = end {
            self.record(GuardedAuditEntryV1::Dispatch {
                intent: self.commands[i].intent,
                write: settled.clone(),
            });
            if let Err(e) = self.commands[i].correlation.settle_dispatch(&settled) {
                self.fault(&e.to_string(), end);
            }
        } else {
            self.audit_gap = true;
            self.fault(
                "write completion clock invalid; dispatch remains uncertain",
                self.rx.as_ref().unwrap().last_clock.unwrap_or(0),
            );
        }
    }
    pub fn request_stop(&mut self) {
        if let Ok(now) = self.now() {
            self.cancel(GuardedAuditReasonV1::Canceled, now);
        }
        if let Some(rx) = &mut self.rx {
            rx.request_stop();
        }
    }
    /// Resource closure, never implicit Disarm or confirmed capture Stop.
    pub fn close_source(&mut self) -> Option<RxSessionV2Receipt> {
        self.close_source_inner(false)
    }
    /// Only the worker's observed non-panic source-failure boundary selects
    /// inspection. The port decides whether its explicit profile permits it;
    /// ordinary close/Drop/unwind never perform diagnostic I/O.
    pub(crate) fn close_failed_source_with_diagnostics(&mut self) -> Option<RxSessionV2Receipt> {
        self.close_source_inner(true)
    }
    fn close_source_inner(&mut self, inspect: bool) -> Option<RxSessionV2Receipt> {
        // Take ownership before invoking the supplied clock. Unwind must drop
        // the port, not retain a live source inside a closed background result.
        let mut rx = self.rx.take()?;
        let now = rx.now().or(rx.last_clock).unwrap_or(0);
        self.cancel(GuardedAuditReasonV1::ConnectionClosed, now);
        if self.coalesced_audit_evidence > 0 {
            self.record(GuardedAuditEntryV1::HostDecision {intent:None,at:HostReceiptTimeUs::new(now),
                reason:GuardedAuditReasonV1::ConnectionClosed,
                detail:format!("compact audit coalesced {} repeated/unowned TX results; optional raw traffic recording/display is separate",self.coalesced_audit_evidence)});
        }
        self.closed_at = Some(HostReceiptTimeUs::new(now));
        Some(if inspect && rx.state == RxSessionV2State::Failed {
            rx.close_with_diagnostics(|port, original| port.inspect_first_fault(original))
                .0
        } else {
            rx.close()
        })
    }
    /// Resource-only fallback for failed construction/unwind. No clock, wire
    /// command, receipt, Disarm or audit-finalization claim is manufactured.
    pub(crate) fn release_source_resources(&mut self) {
        drop(self.rx.take());
    }
    pub fn finish_audit(&mut self) -> Result<GuardedAuditWorkerSnapshotV1, String> {
        let at = self
            .closed_at
            .ok_or("close source before finishing required audit")?;
        let result = self.audit.finish(GuardedAuditCloseV1 {
            at,
            reason: if self.audit_failure.is_some() {
                GuardedAuditClosureV1::AuditFault
            } else {
                GuardedAuditClosureV1::SourceClosed
            },
        });
        if let Err(e) = &result {
            self.audit_failure.get_or_insert(detail(e.clone()));
            self.audit_gap = true;
        }
        result
    }
    pub fn audit_entries(&self) -> &[GuardedAuditEntryV1] {
        &self.entries
    }
    pub fn audit_status(&self) -> Result<GuardedAuditWorkerSnapshotV1, String> {
        self.audit.handle().snapshot()
    }
    pub fn source_records(&self) -> &[RxSessionV2Record] {
        self.rx.as_ref().map_or(&[], |r| r.records())
    }
    /// Called only between complete owner operations by a rolling publisher.
    /// poll has consumed every Admission before this point; a dispatch may have
    /// appended a settled Write afterward. Command writes, correlations and audit
    /// tickets own their bounded evidence independently of these journal indices.
    pub(crate) fn drain_settled_records(&mut self) -> Vec<RxSessionV2Record> {
        self.seen = 0;
        self.rx
            .as_mut()
            .map_or_else(Vec::new, |r| r.drain_settled())
    }
    pub fn snapshot(&self) -> GuardedMotorSessionV2Snapshot {
        GuardedMotorSessionV2Snapshot {
            target_policy: self.target_policy,
            source_state: self.rx.as_ref().map(|r| r.state),
            commands: self
                .history
                .iter()
                .copied()
                .chain(self.commands.iter().map(|c| c.correlation.snapshot()))
                .collect(),
            cycles_started: self.cycles_started,
            cycle_limit: self.cycle_limit,
            audit_growing: self.growing,
            audit_remaining_bytes: self
                .audit
                .handle()
                .snapshot()
                .ok()
                .and_then(|s| s.remaining_bytes),
            control_budget_reached: self.control_budget_reached(),
            commands_omitted: self.commands_omitted,
            can_arm: self.can_arm(),
            can_target: self.can_target(self.rx.as_ref().and_then(|r| r.last_clock).unwrap_or(0)),
            can_disarm: self.can_disarm(),
            pending: self
                .pending
                .map(|i| self.commands[i].correlation.snapshot().request_id),
            armed: self.source_healthy()
                && self.first_fault.is_none()
                && self.audit_failure.is_none()
                && self.grant.is_some_and(|g| {
                    !g.used
                        && self.latest_device_time < g.device_expiry
                        && self
                            .rx
                            .as_ref()
                            .and_then(|r| r.last_clock)
                            .is_some_and(|t| t < g.host_deadline)
                }),
            disarm_confirmed: self.current_disarm_confirmed(),
            grant_host_deadline_us: self.grant.map(|g| g.host_deadline),
            first_fault: self.first_fault.clone(),
            audit_failure: self.audit_failure.clone(),
            audit_gap: self.audit_gap,
            coalesced_audit_evidence: self.coalesced_audit_evidence,
        }
    }
}
impl<P: RxSessionV2Port, C: FnMut() -> u64> Drop for GuardedMotorSessionV2Owner<P, C> {
    fn drop(&mut self) {
        // Source/reservation closes BEFORE audit's field destructor may join
        // a slow sink. Never finish or transmit from Drop.
        drop(self.rx.take());
    }
}
