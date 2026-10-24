//! Actual C protocol vectors, real admission/correlation/storage; only I/O and
//! time are scripted. No port is opened and no physical CAN traffic exists.
use cansim_application::*;
use cansim_physical::gateway_session_payload_v2::SessionPayloadV2;
use cansim_physical::gateway_tx_payload_v2::{TxControlV2, TxRequestPayloadV2};
use cansim_physical::{GatewayRequestId, gateway_packet_v2::GatewayPacketV2Codec};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, VecDeque},
    path::PathBuf,
    rc::Rc,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
};

fn vectors(text: &str) -> BTreeMap<String, Vec<u8>> {
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (key, hex) = l.split_once(' ').unwrap();
            (
                key.into(),
                hex.as_bytes()
                    .chunks_exact(2)
                    .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
                    .collect(),
            )
        })
        .collect()
}
fn g() -> BTreeMap<String, Vec<u8>> {
    vectors(include_str!(
        "../../../hil/fixtures/gateway-guarded-runtime-v2.hex"
    ))
}
#[derive(Clone, Default)]
struct Io {
    clock_calls: Rc<Cell<u64>>,
    jump_after_call: Rc<Cell<Option<(u64, u64)>>>,
    incoming: Rc<RefCell<VecDeque<u8>>>,
    writes: Rc<RefCell<Vec<Vec<u8>>>>,
    path: Rc<RefCell<Option<PathBuf>>>,
    gap_disarm: Rc<Cell<bool>>,
    hold_terminal: Rc<Cell<bool>>,
    fail_write: Rc<Cell<bool>>,
    tx_attempts: Rc<Cell<usize>>,
    ready_mismatch: Rc<Cell<bool>>,
    closed: Rc<Cell<bool>>,
    width: Rc<Cell<usize>>,
    repeating: Rc<Cell<bool>>,
    cycle: Rc<Cell<u64>>,
    next_sequence: Rc<Cell<u64>>,
    expected_target: Rc<Cell<u16>>,
    terminal_unknown: Rc<Cell<bool>>,
    terminal_outcome:
        Rc<Cell<Option<cansim_physical::gateway_session_payload_v2::SessionTerminalV2>>>,
    block_disarmed_audit: std::sync::Arc<std::sync::atomic::AtomicBool>,
    block_boundary_audit: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
struct Port {
    io: Io,
}
impl RxSessionV2Port for Port {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        let p = GatewayPacketV2Codec::decode_framed(bytes).unwrap();
        let v = g();
        let reply = if let Ok(request) = TxRequestPayloadV2::decode(&p) {
            self.io.tx_attempts.set(self.io.tx_attempts.get() + 1);
            if !(matches!(request.control, TxControlV2::Disarm { .. }) && self.io.gap_disarm.get())
            {
                let path = self.io.path.borrow();
                let path = path.as_ref().unwrap();
                let total = open_guarded_audit_page(path, 0, 1).unwrap().total_entries;
                let archive =
                    open_guarded_audit_page(path, total.saturating_sub(128), 128).unwrap();
                assert!(archive.entries.iter().any(|e| matches!(e,
                    GuardedAuditEntryV1::Intent { write: RxSessionV2Record::Write {bytes: b, ..} } if b == bytes)),
                    "real persisted intent must precede the only port writer");
            }
            let reply = match request.control {
                TxControlV2::Arm => v["mixed.1"].clone(),
                TxControlV2::MoveTo { target_ticks, .. } => {
                    assert_eq!(target_ticks, self.io.expected_target.get());
                    if self.io.fail_write.get() {
                        return Err("injected uncertain write".into());
                    }
                    (2..if self.io.hold_terminal.get() { 4 } else { 6 })
                        .flat_map(|i| v[&format!("mixed.{i}")].clone())
                        .collect()
                }
                TxControlV2::Disarm { .. } => v["mixed.6"].clone(),
            };
            if self.io.repeating.get() {
                use cansim_physical::gateway_evidence_payload_v2::EvidencePayloadV2;
                use cansim_physical::gateway_tx_payload_v2::{TxResultBodyV2, TxResultPayloadV2};
                if request.control == TxControlV2::Arm {
                    self.io.cycle.set(self.io.cycle.get() + 1);
                }
                // Re-encode actual C bodies with fresh evidence/request/grant
                // identities. This is a synthetic repeated peer, not a new C
                // firmware behavior or physical timing claim.
                let cycle = self.io.cycle.get();
                let offset = (cycle - 1) * 6;
                let mut token = [0u8; 16];
                token[0] = cycle as u8;
                return {
                    let fresh: Vec<u8> = reply
                        .split_inclusive(|b| *b == 0)
                        .flat_map(|frame| {
                            let packet = GatewayPacketV2Codec::decode_framed(frame).unwrap();
                            let packet = if let Ok(mut result) = TxResultPayloadV2::decode(&packet)
                            {
                                result.metadata.stream_sequence = self.io.next_sequence.get();
                                result.metadata.device_time_us += offset * 100;
                                match &mut result.body {
                                    TxResultBodyV2::Grant {
                                        grant_id,
                                        expires_at_us,
                                    } => {
                                        *grant_id = token;
                                        *expires_at_us += offset * 100;
                                    }
                                    TxResultBodyV2::Disarmed { grant_id } => *grant_id = token,
                                    TxResultBodyV2::Accepted { tx_id } => *tx_id = cycle,
                                    TxResultBodyV2::Terminal { tx_id, outcome } => {
                                        *tx_id = cycle;
                                        if let Some(injected) = self.io.terminal_outcome.get() {
                                            *outcome = injected;
                                        }
                                    }
                                    _ => (),
                                }
                                if self.io.terminal_unknown.get()
                                    && let TxResultBodyV2::Terminal { tx_id, .. } = result.body
                                {
                                    result.body = TxResultBodyV2::Unknown { tx_id };
                                }
                                result.to_packet(p.request_id()).unwrap()
                            } else {
                                let mut evidence = EvidencePayloadV2::decode(&packet).unwrap();
                                evidence.metadata.stream_sequence = self.io.next_sequence.get();
                                evidence.metadata.device_time_us += offset * 100;
                                evidence.to_packet().unwrap()
                            };
                            self.io.next_sequence.set(self.io.next_sequence.get() + 1);
                            GatewayPacketV2Codec::encode(&packet)
                        })
                        .collect();
                    self.io.writes.borrow_mut().push(bytes.to_vec());
                    self.io.incoming.borrow_mut().extend(fresh);
                    Ok(())
                };
            }
            reply
        } else {
            match SessionPayloadV2::decode(&p).unwrap() {
                SessionPayloadV2::Discover => {
                    vectors(include_str!("../../../hil/fixtures/session-v2-rx-cli.hex"))["read.0"]
                        .clone()
                }
                SessionPayloadV2::Start(_) => {
                    if !self.io.ready_mismatch.get() {
                        v["mixed.0"].clone()
                    } else {
                        let packet = GatewayPacketV2Codec::decode_framed(&v["mixed.0"]).unwrap();
                        let SessionPayloadV2::Ready(mut ready) =
                            SessionPayloadV2::decode(&packet).unwrap()
                        else {
                            panic!()
                        };
                        ready.configuration ^= 1;
                        GatewayPacketV2Codec::encode(
                            &SessionPayloadV2::Ready(ready)
                                .to_packet(packet.request_id())
                                .unwrap(),
                        )
                    }
                }
                SessionPayloadV2::Stop(_) => v["mixed.7"].clone(),
                _ => panic!("unexpected write"),
            }
        };
        self.io.writes.borrow_mut().push(bytes.to_vec());
        self.io.incoming.borrow_mut().extend(reply);
        Ok(())
    }
    fn read(&mut self, out: &mut [u8]) -> Result<usize, String> {
        let mut input = self.io.incoming.borrow_mut();
        let n = out.len().min(self.io.width.get()).min(input.len());
        for b in &mut out[..n] {
            *b = input.pop_front().unwrap();
        }
        Ok(n)
    }
}
impl Drop for Port {
    fn drop(&mut self) {
        self.io.closed.set(true);
    }
}
struct Sink {
    inner: GuardedAuditRecordingV1,
    block: Option<(bool, Sender<()>, Receiver<()>)>,
    fail_accepted: bool,
    block_disarmed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    block_boundary: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl GuardedAuditSinkV1 for Sink {
    fn is_growing(&self) -> bool {
        self.inner.is_growing()
    }
    fn remaining_bytes(&self) -> Option<u64> {
        Some(self.inner.remaining_bytes())
    }
    fn context(&self) -> GuardedAuditContextV1 {
        self.inner.context()
    }
    fn writer_id(&self) -> GuardedAuditWriterIdV1 {
        self.inner.writer_id()
    }
    fn is_fresh(&self) -> bool {
        self.inner.is_fresh()
    }
    fn append(&mut self, e: &GuardedAuditEntryV1) -> Result<GuardedAuditAckV1, String> {
        if let Some((target_only, _, _)) = &self.block {
            let blocks = if self.block_boundary.load(Ordering::SeqCst) {
                matches!(e, GuardedAuditEntryV1::CycleBoundary { .. })
            } else if self.block_disarmed.load(Ordering::SeqCst) {
                matches!(e, GuardedAuditEntryV1::GatewayEvidence { record, .. }
                    if matches!(record.classification, cansim_physical::gateway_capture_admission_v2::CaptureAdmissionKindV2::TxEvidence { value, .. }
                        if matches!(value.body, cansim_physical::gateway_tx_payload_v2::TxResultBodyV2::Disarmed { .. })))
            } else {
                match e {
                    GuardedAuditEntryV1::Intent {
                        write: RxSessionV2Record::Write { bytes, .. },
                    } => {
                        let p = GatewayPacketV2Codec::decode_framed(bytes).unwrap();
                        !target_only
                            || matches!(
                                TxRequestPayloadV2::decode(&p).unwrap().control,
                                TxControlV2::MoveTo { .. }
                            )
                    }
                    _ => false,
                }
            };
            if blocks {
                let (_, entered, release) = self.block.take().unwrap();
                entered.send(()).unwrap();
                release.recv().unwrap();
            }
        }
        if self.fail_accepted
            && matches!(e, GuardedAuditEntryV1::GatewayEvidence { record, .. }
            if matches!(record.classification, cansim_physical::gateway_capture_admission_v2::CaptureAdmissionKindV2::TxEvidence { value, .. }
                if matches!(value.body, cansim_physical::gateway_tx_payload_v2::TxResultBodyV2::Accepted { .. })))
        {
            return Err("injected audit failure after controller admission".into());
        }
        self.inner.append(e).map_err(|e| e.to_string())
    }
    fn finish(&mut self, c: GuardedAuditCloseV1) -> Result<(), String> {
        self.inner.finish(c).map_err(|e| e.to_string())
    }
}
type Owner = GuardedMotorSessionV2Owner<Port, Box<dyn FnMut() -> u64>>;
type Setup = (Owner, Io, Rc<Cell<u64>>, Receiver<()>, Sender<()>, PathBuf);
type Parts = (
    RxSessionV2Owner<Port, Box<dyn FnMut() -> u64>>,
    GuardedAuditWorkerV1,
    Io,
    Rc<Cell<u64>>,
    Receiver<()>,
    Sender<()>,
    PathBuf,
);
struct Release(Sender<()>);
impl Drop for Release {
    fn drop(&mut self) {
        let _ = self.0.send(());
    }
}
fn setup(block: Option<bool>, fail_accepted: bool) -> Setup {
    let (rx, worker, io, time, entered, release, path) =
        parts(block, fail_accepted, 32, false, false);
    (
        Owner::attach(rx, worker).unwrap(),
        io,
        time,
        entered,
        release,
        path,
    )
}
fn parts(
    block: Option<bool>,
    fail_accepted: bool,
    capacity: usize,
    wrong_scope: bool,
    wrong_ready: bool,
) -> Parts {
    parts_with_audit(
        block,
        fail_accepted,
        capacity,
        wrong_scope,
        wrong_ready,
        None,
    )
}
fn parts_with_audit(
    block: Option<bool>,
    fail_accepted: bool,
    capacity: usize,
    wrong_scope: bool,
    wrong_ready: bool,
    growing_bytes: Option<usize>,
) -> Parts {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "cansim-guarded-owner-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("commands.csga");
    let io = Io::default();
    io.expected_target.set(725);
    io.ready_mismatch.set(wrong_ready);
    io.width.set(256);
    *io.path.borrow_mut() = Some(path.clone());
    let time = Rc::new(Cell::new(100));
    let clock = time.clone();
    let clock_io = io.clone();
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let port = Port { io: io.clone() };
    let mut rx = RxSessionV2Owner::open_guarded_observer(
        &registry,
        [0x11; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(port),
        Box::new(move || {
            let calls = clock_io.clock_calls.get() + 1;
            clock_io.clock_calls.set(calls);
            let now = clock.get();
            if let Some((at, value)) = clock_io.jump_after_call.get()
                && calls == at
            {
                clock.set(value);
            }
            now
        }) as Box<dyn FnMut() -> u64>,
    )
    .unwrap();
    for _ in 0..10 {
        rx.poll();
        if rx.state() == RxSessionV2State::Capturing {
            break;
        }
    }
    assert_eq!(rx.state(), RxSessionV2State::Capturing);
    let v = g();
    let p = GatewayPacketV2Codec::decode_framed(&v["mixed.1"]).unwrap();
    let result = cansim_physical::gateway_tx_payload_v2::TxResultPayloadV2::decode(&p).unwrap();
    let mut context = GuardedAuditContextV1 {
        run_id: [0x42; 16],
        source: RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        scope: cansim_physical::gateway_tx_payload_v2::TxScopeV2 {
            identity: result.metadata.identity,
            configuration: result.metadata.configuration,
        },
    };
    if wrong_scope || wrong_ready {
        context.scope.configuration ^= 1;
    }
    let sink = if let Some(max_bytes) = growing_bytes {
        GuardedAuditRecordingV1::create_growing(&path, context, max_bytes).unwrap()
    } else {
        GuardedAuditRecordingV1::create(&path, context).unwrap()
    };
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let sink = Sink {
        inner: sink,
        block: block.map(|target| (target, entered_tx, release_rx)),
        fail_accepted,
        block_disarmed: io.block_disarmed_audit.clone(),
        block_boundary: io.block_boundary_audit.clone(),
    };
    let worker = GuardedAuditWorkerV1::start(capacity, sink).unwrap();
    (rx, worker, io, time, entered_rx, release_tx, path)
}
fn advance(owner: &mut Owner, done: impl Fn(&GuardedMotorSessionV2Snapshot) -> bool) {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        owner.poll();
        let s = owner.snapshot();
        if done(&s) {
            return;
        }
        assert!(
            std::time::Instant::now() < end,
            "watchdog, not timing assertion: {s:?}"
        );
        std::thread::yield_now();
    }
}
fn arm(owner: &mut Owner) {
    owner.request_arm().unwrap();
    advance(owner, |s| s.armed);
}
fn tx_count(io: &Io) -> usize {
    io.writes
        .borrow()
        .iter()
        .filter(|b| {
            TxRequestPayloadV2::decode(&GatewayPacketV2Codec::decode_framed(b).unwrap()).is_ok()
        })
        .count()
}
fn wait_for_audit(owner: &Owner) {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let status = owner.audit_status().unwrap();
        if status.acknowledged == status.submitted {
            return;
        }
        assert!(
            std::time::Instant::now() < end,
            "audit ACK watchdog: {status:?}"
        );
        std::thread::yield_now();
    }
}

#[test]
fn servo_restriction_needs_correlated_neutral_success_and_survives_compaction() {
    use cansim_physical::gateway_tx_payload_v2::TxResultPayloadV2;
    let (rx, audit, io, _time, entered, release, path) =
        parts_with_audit(Some(true), false, 64, false, false, Some(1024 * 1024));
    io.repeating.set(true);
    io.hold_terminal.set(true);
    io.block_boundary_audit.store(true, Ordering::SeqCst);
    let mut owner = Owner::attach_growing_servo_demo(rx, audit).unwrap();
    let unblock = Release(release);
    assert_eq!(
        owner.snapshot().target_policy,
        GuardedMotorTargetPolicyV2::ServoNeutralRequired
    );
    arm(&mut owner);
    wait_for_audit(&owner);
    let submitted = owner.audit_status().unwrap().submitted;
    for target in [0, 399, 400, 499, 501, 600, 601, 1000, 1001] {
        assert!(owner.request_target(target).is_err());
        assert_eq!(owner.audit_status().unwrap().submitted, submitted);
        assert_eq!(tx_count(&io), 1, "refusal precedes audit intent and writer");
        assert!(
            owner.snapshot().can_target,
            "no grant consumption on refusal"
        );
    }
    io.expected_target.set(500);
    owner.request_target(500).unwrap();
    assert_eq!(
        owner.snapshot().target_policy,
        GuardedMotorTargetPolicyV2::ServoNeutralRequired
    );
    advance(&mut owner, |s| {
        matches!(
            s.commands.last().unwrap().phase,
            GuardedCommandPhaseV2::AwaitingController { .. }
        )
    });
    assert_eq!(
        owner.snapshot().target_policy,
        GuardedMotorTargetPolicyV2::ServoNeutralRequired,
        "write/Accepted and unrelated status are not neutral success"
    );
    assert!(owner.request_target(400).is_err());
    let mut terminal =
        TxResultPayloadV2::decode(&GatewayPacketV2Codec::decode_framed(&g()["mixed.5"]).unwrap())
            .unwrap();
    terminal.metadata.stream_sequence = io.next_sequence.get();
    io.next_sequence.set(io.next_sequence.get() + 1);
    io.incoming
        .borrow_mut()
        .extend(GatewayPacketV2Codec::encode(
            &terminal.to_packet(GatewayRequestId::new(11)).unwrap(),
        ));
    advance(&mut owner, |s| {
        s.target_policy == GuardedMotorTargetPolicyV2::ServoReducedRange
    });
    assert!(
        !owner.snapshot().can_target && !owner.snapshot().can_arm,
        "neutral success does not renew permission or replace Disarm/audit barriers"
    );
    owner.request_disarm().unwrap();
    advance(&mut owner, |s| s.disarm_confirmed);
    // Disarmed can precede its disk ACK. Keep driving the owner until it
    // actually submits the boundary; blocking here would starve that step.
    advance(&mut owner, |_| entered.try_recv().is_ok());
    assert!(
        !owner.snapshot().can_arm,
        "neutral success cannot bypass boundary persistence"
    );
    assert!(owner.request_arm().is_err());
    unblock.0.send(()).unwrap();
    advance(&mut owner, |s| s.can_arm);
    io.hold_terminal.set(false);
    for cycle in 2..=40 {
        arm(&mut owner);
        wait_for_audit(&owner);
        let before = owner.audit_status().unwrap().submitted;
        for outside in [399, 601, 725] {
            assert!(owner.request_target(outside).is_err());
        }
        assert_eq!(owner.audit_status().unwrap().submitted, before);
        let target = if cycle % 2 == 0 { 400 } else { 600 };
        io.expected_target.set(target);
        owner.request_target(target).unwrap();
        advance(&mut owner, |s| {
            matches!(
                s.commands.last().unwrap().phase,
                GuardedCommandPhaseV2::TerminalObserved { .. }
            )
        });
        owner.request_disarm().unwrap();
        advance(&mut owner, |s| s.can_arm);
        assert_eq!(
            owner.snapshot().target_policy,
            GuardedMotorTargetPolicyV2::ServoReducedRange
        );
    }
    assert_eq!(tx_count(&io), 120);
    assert_eq!(owner.snapshot().commands_omitted, 56);
    assert!(!io.closed.get());
    owner.close_source().unwrap();
    owner.finish_audit().unwrap();
    assert_eq!(
        open_guarded_audit_page(&path, 0, 128).unwrap().recovery,
        GuardedAuditRecoveryV1::Finalized
    );

    // Fresh host state never inherits neutral from another owner/archive.
    let (rx, audit, _, _, _, _, _) = parts_with_audit(None, false, 64, false, false, Some(65536));
    let fresh = Owner::attach_growing_servo_demo(rx, audit).unwrap();
    assert_eq!(
        fresh.snapshot().target_policy,
        GuardedMotorTargetPolicyV2::ServoNeutralRequired
    );
}

#[test]
fn unsuccessful_or_uncertain_neutral_never_unlocks_servo_range() {
    use cansim_physical::gateway_session_payload_v2::SessionTerminalV2;
    for (outcome, uncertain, unknown) in [
        (SessionTerminalV2::ArbitrationLost, false, false),
        (SessionTerminalV2::NoAcknowledgement, false, false),
        (SessionTerminalV2::BusOff, false, false),
        (SessionTerminalV2::ControllerError, false, false),
        (SessionTerminalV2::ControllerSuccess, true, false),
        (SessionTerminalV2::ControllerSuccess, false, true),
    ] {
        let (rx, audit, io, _, _, _, _) =
            parts_with_audit(None, false, 64, false, false, Some(65536));
        io.repeating.set(true);
        io.expected_target.set(500);
        io.terminal_outcome.set(Some(outcome));
        io.terminal_unknown.set(unknown);
        let mut owner = Owner::attach_growing_servo_demo(rx, audit).unwrap();
        arm(&mut owner);
        io.fail_write.set(uncertain);
        owner.request_target(500).unwrap();
        advance(&mut owner, |s| {
            s.first_fault.is_some()
                || matches!(
                    s.commands.last().unwrap().phase,
                    GuardedCommandPhaseV2::TerminalObserved { .. }
                        | GuardedCommandPhaseV2::ControllerUnknown { .. }
                )
        });
        assert_eq!(
            owner.snapshot().target_policy,
            GuardedMotorTargetPolicyV2::ServoNeutralRequired
        );
        assert!(owner.request_target(400).is_err());
        assert_eq!(io.tx_attempts.get(), 2);
    }
}

#[test]
fn canceled_neutral_does_not_advance_servo_policy_or_send_a_target() {
    let (rx, audit, io, _, _, _, _) = parts_with_audit(None, false, 64, false, false, Some(65536));
    io.repeating.set(true);
    let mut owner = Owner::attach_growing_servo_demo(rx, audit).unwrap();
    arm(&mut owner);
    owner.request_target(500).unwrap();
    owner.cancel_pending().unwrap();
    owner.poll();
    assert_eq!(tx_count(&io), 1);
    assert_eq!(
        owner.snapshot().target_policy,
        GuardedMotorTargetPolicyV2::ServoNeutralRequired
    );
    owner.request_disarm().unwrap();
    advance(&mut owner, |s| s.can_arm);
    arm(&mut owner);
    assert!(owner.request_target(400).is_err());
    assert_eq!(
        tx_count(&io),
        3,
        "only Arm, Disarm, Arm; no implicit neutral/retry"
    );
    assert_eq!(
        owner.snapshot().target_policy,
        GuardedMotorTargetPolicyV2::ServoNeutralRequired
    );
}

#[test]
fn repeating_cycles_keep_one_source_and_every_intent_until_explicit_budget_exhaustion() {
    let (rx, audit, io, _time, _, _, path) = parts(None, false, 32, false, false);
    io.repeating.set(true);
    let mut owner = Owner::attach_repeating(rx, audit).unwrap();
    for cycle in 1..=32 {
        advance(&mut owner, |s| s.can_arm);
        owner.request_arm().unwrap();
        assert!(owner.request_arm().is_err());
        advance(&mut owner, |s| s.armed);
        assert!(
            !owner.snapshot().disarm_confirmed,
            "previous Disarm is not this cycle's authority"
        );
        owner.request_target(725).unwrap();
        assert!(owner.request_target(725).is_err());
        advance(&mut owner, |s| {
            matches!(s.commands.last().unwrap().phase,
            GuardedCommandPhaseV2::TerminalObserved { tx_id, .. } if tx_id == cycle)
        });
        assert!(owner.request_arm().is_err(), "a terminal is not Disarm");
        owner.request_disarm().unwrap();
        advance(&mut owner, |s| s.disarm_confirmed);
        wait_for_audit(&owner);
        assert_eq!(owner.snapshot().cycles_started, cycle as usize);
        assert!(owner.snapshot().first_fault.is_none());
    }
    assert!(owner.request_arm().is_err());
    let snapshot = owner.snapshot();
    assert_eq!(snapshot.source_state, Some(RxSessionV2State::Capturing));
    assert!(snapshot.first_fault.is_none() && snapshot.audit_failure.is_none());
    assert_eq!(snapshot.commands.len(), 96);
    assert_eq!(tx_count(&io), 96);
    assert!(!io.closed.get());
    let mut ids: Vec<_> = snapshot
        .commands
        .iter()
        .map(|c| c.request_id.value())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 96);
    assert!(ids.iter().all(|id| ![1, 99, 100].contains(id)));
    owner.close_source().unwrap();
    owner.finish_audit().unwrap();
    let saved = open_guarded_audit_v1(path).unwrap();
    assert_eq!(saved.recovery, GuardedAuditRecoveryV1::Finalized);
    assert!(saved.entries.len() <= 1024);
    assert_eq!(
        saved
            .entries
            .iter()
            .filter(|e| matches!(e, GuardedAuditEntryV1::Intent { .. }))
            .count(),
        96
    );
}

#[test]
fn repeating_cycle_waits_for_inflight_terminal_and_old_reply_cannot_regrant() {
    use cansim_physical::gateway_tx_payload_v2::TxResultPayloadV2;
    let (rx, audit, io, _time, _, _, _) = parts(None, false, 32, false, false);
    io.repeating.set(true);
    io.hold_terminal.set(true);
    let mut owner = Owner::attach_repeating(rx, audit).unwrap();
    arm(&mut owner);
    owner.request_target(725).unwrap();
    advance(&mut owner, |s| {
        matches!(
            s.commands.last().unwrap().phase,
            GuardedCommandPhaseV2::AwaitingController { .. }
        )
    });
    owner.request_disarm().unwrap();
    advance(&mut owner, |s| s.disarm_confirmed);
    wait_for_audit(&owner);
    assert!(!owner.snapshot().can_arm);
    assert!(
        owner.request_arm().is_err(),
        "Disarm does not retire controller work"
    );
    let mut terminal =
        TxResultPayloadV2::decode(&GatewayPacketV2Codec::decode_framed(&g()["mixed.5"]).unwrap())
            .unwrap();
    terminal.metadata.stream_sequence = io.next_sequence.get();
    io.next_sequence.set(io.next_sequence.get() + 1);
    terminal.metadata.device_time_us = 170;
    io.incoming
        .borrow_mut()
        .extend(GatewayPacketV2Codec::encode(
            &terminal.to_packet(GatewayRequestId::new(11)).unwrap(),
        ));
    advance(&mut owner, |s| s.can_arm);
    arm(&mut owner);
    // A valid fresh sequence/time wrapping the first Arm's old grant cannot
    // resurrect that grant or reset its one-use state in a subsequent cycle.
    let mut old_grant =
        TxResultPayloadV2::decode(&GatewayPacketV2Codec::decode_framed(&g()["mixed.1"]).unwrap())
            .unwrap();
    old_grant.metadata.stream_sequence = io.next_sequence.get();
    old_grant.metadata.device_time_us = 800;
    io.incoming
        .borrow_mut()
        .extend(GatewayPacketV2Codec::encode(
            &old_grant.to_packet(GatewayRequestId::new(10)).unwrap(),
        ));
    advance(&mut owner, |s| s.first_fault.is_some());
    assert!(!owner.snapshot().armed && !owner.snapshot().can_arm);
    assert!(owner.request_target(725).is_err());
    assert_eq!(tx_count(&io), 4);
}

#[test]
fn repeating_cycle_uncertain_write_never_rearms_or_retries() {
    let (rx, audit, io, _time, _, _, _) = parts(None, false, 32, false, false);
    io.repeating.set(true);
    let mut owner = Owner::attach_repeating(rx, audit).unwrap();
    arm(&mut owner);
    io.fail_write.set(true);
    owner.request_target(725).unwrap();
    advance(&mut owner, |s| s.first_fault.is_some());
    let count = io.tx_attempts.get();
    for _ in 0..10 {
        assert!(owner.request_arm().is_err());
        assert!(owner.request_target(725).is_err());
        owner.poll();
    }
    assert_eq!(io.tx_attempts.get(), count);
}

#[test]
fn repeating_cycle_requires_previous_outcome_audit_ack_before_new_arm() {
    let (rx, audit, io, _time, entered, release, _) = parts(Some(false), false, 32, false, false);
    io.repeating.set(true);
    io.block_disarmed_audit.store(true, Ordering::SeqCst);
    let release = Release(release);
    let mut owner = Owner::attach_repeating(rx, audit).unwrap();
    arm(&mut owner);
    owner.request_target(725).unwrap();
    advance(&mut owner, |s| {
        matches!(
            s.commands.last().unwrap().phase,
            GuardedCommandPhaseV2::TerminalObserved { .. }
        )
    });
    owner.request_disarm().unwrap();
    advance(&mut owner, |s| s.disarm_confirmed);
    entered
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    assert!(
        !owner.snapshot().can_arm,
        "received Disarm is not its persisted audit ACK"
    );
    assert!(owner.request_arm().is_err());
    assert_eq!(tx_count(&io), 3);
    drop(release);
    advance(&mut owner, |s| s.can_arm);
    arm(&mut owner);
    assert_eq!(tx_count(&io), 4);
}

#[test]
fn growing_cycles_pass_finite_bounds_with_bounded_history_and_preserved_file() {
    let (rx, audit, io, _time, _, _, path) =
        parts_with_audit(None, false, 64, false, false, Some(1024 * 1024));
    io.repeating.set(true);
    let mut owner = Owner::attach_growing(rx, audit).unwrap();
    for cycle in 1..=160 {
        advance(&mut owner, |s| s.can_arm);
        arm(&mut owner);
        owner.request_target(725).unwrap();
        advance(
            &mut owner,
            |s| matches!(s.commands.last().unwrap().phase, GuardedCommandPhaseV2::TerminalObserved {tx_id,..} if tx_id==cycle),
        );
        owner.request_disarm().unwrap();
        advance(&mut owner, |s| s.can_arm);
        let s = owner.snapshot();
        assert!(s.commands.len() <= 64);
        assert_eq!(s.commands_omitted, (cycle * 3).saturating_sub(64));
        assert!(owner.audit_entries().is_empty());
        assert!(owner.snapshot().first_fault.is_none());
    }
    assert_eq!(tx_count(&io), 480);
    assert!(!io.closed.get());
    assert!(owner.audit_status().unwrap().acknowledged > 1024);
    owner.close_source().unwrap();
    owner.finish_audit().unwrap();
    let first = open_guarded_audit_page(&path, 0, 128).unwrap();
    assert_eq!(first.recovery, GuardedAuditRecoveryV1::Finalized);
    let mut next = Some(0);
    let mut intents = 0;
    while let Some(offset) = next {
        let p = open_guarded_audit_page(&path, offset, 128).unwrap();
        intents += p
            .entries
            .iter()
            .filter(|e| matches!(e, GuardedAuditEntryV1::Intent { .. }))
            .count();
        next = p.next_entry;
    }
    assert_eq!(intents, 480);
}

#[test]
fn growing_byte_budget_refuses_new_cycle_without_losing_outcomes_or_capture() {
    let (rx, audit, io, _time, _, _, path) =
        parts_with_audit(None, false, 64, false, false, Some(32768));
    io.repeating.set(true);
    let mut owner = Owner::attach_growing(rx, audit).unwrap();
    for _ in 0..100 {
        if owner.snapshot().control_budget_reached {
            break;
        }
        advance(&mut owner, |s| s.can_arm || s.control_budget_reached);
        if owner.snapshot().control_budget_reached {
            break;
        }
        arm(&mut owner);
        owner.request_target(725).unwrap();
        advance(&mut owner, |s| {
            matches!(
                s.commands.last().unwrap().phase,
                GuardedCommandPhaseV2::TerminalObserved { .. }
            )
        });
        owner.request_disarm().unwrap();
        advance(&mut owner, |s| s.disarm_confirmed);
        wait_for_audit(&owner);
    }
    let s = owner.snapshot();
    assert!(s.control_budget_reached && !s.can_arm && s.disarm_confirmed);
    assert!(s.cycles_started > 1 && s.cycles_started < 100);
    assert!(s.first_fault.is_none() && s.audit_failure.is_none() && !s.audit_gap);
    assert_eq!(s.source_state, Some(RxSessionV2State::Capturing));
    assert!(s.audit_remaining_bytes.unwrap() < 40 * (512 + 12));
    let writes = tx_count(&io);
    assert_eq!(writes, s.cycles_started * 3);
    assert!(owner.request_arm().is_err());
    assert_eq!(tx_count(&io), writes);
    owner.close_source().unwrap();
    owner.finish_audit().unwrap();
    assert_eq!(
        open_guarded_audit_page(path, 0, 128).unwrap().recovery,
        GuardedAuditRecoveryV1::Finalized
    );
}

#[test]
fn growing_and_finite_attachment_modes_refuse_incompatible_sink_or_reservation() {
    let (rx, audit, io, _, _, _, _) = parts(None, false, 64, false, false);
    assert!(Owner::attach_growing(rx, audit).is_err());
    assert!(io.closed.get());
    let (rx, audit, io, _, _, _, _) =
        parts_with_audit(None, false, 64, false, false, Some(1024 * 1024));
    assert!(Owner::attach_repeating(rx, audit).is_err());
    assert!(io.closed.get());
    let (rx, audit, io, _, _, _, _) =
        parts_with_audit(None, false, 32, false, false, Some(1024 * 1024));
    assert!(
        Owner::attach_growing(rx, audit).is_err(),
        "growing mode reserves40 slots, not the finite32"
    );
    assert!(io.closed.get());
}

#[test]
fn blocked_boundary_keeps_intake_live_and_late_results_unlinked_without_rearm() {
    use cansim_physical::gateway_tx_payload_v2::TxResultPayloadV2;
    for late in [false, true] {
        let (rx, audit, io, _time, entered, release, path) =
            parts_with_audit(Some(false), false, 64, false, false, Some(1024 * 1024));
        io.repeating.set(true);
        io.block_boundary_audit.store(true, Ordering::SeqCst);
        let release = Release(release);
        let mut owner = Owner::attach_growing(rx, audit).unwrap();
        arm(&mut owner);
        owner.request_target(725).unwrap();
        advance(&mut owner, |s| {
            matches!(
                s.commands.last().unwrap().phase,
                GuardedCommandPhaseV2::TerminalObserved { .. }
            )
        });
        owner.request_disarm().unwrap();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !matches!(
            owner.audit_entries().last(),
            Some(GuardedAuditEntryV1::CycleBoundary { .. })
        ) {
            owner.poll();
            assert!(std::time::Instant::now() < until);
            std::thread::yield_now();
        }
        entered
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        assert!(!owner.snapshot().can_arm && owner.snapshot().commands.len() == 3);
        assert!(owner.request_arm().is_err());
        if late {
            let mut old = TxResultPayloadV2::decode(
                &GatewayPacketV2Codec::decode_framed(&g()["mixed.1"]).unwrap(),
            )
            .unwrap();
            old.metadata.stream_sequence = io.next_sequence.get();
            old.metadata.device_time_us = 180;
            io.incoming
                .borrow_mut()
                .extend(GatewayPacketV2Codec::encode(
                    &old.to_packet(GatewayRequestId::new(10)).unwrap(),
                ));
            advance(&mut owner, |s| s.first_fault.is_some());
        } else {
            // A later ordinary frame still passes intake during blocked disk,
            // but must not create a reference after the retirement boundary.
            use cansim_physical::gateway_evidence_payload_v2::EvidencePayloadV2;
            let mut f = EvidencePayloadV2::decode(
                &GatewayPacketV2Codec::decode_framed(&g()["mixed.4"]).unwrap(),
            )
            .unwrap();
            f.metadata.stream_sequence = io.next_sequence.get();
            f.metadata.device_time_us = 180;
            io.incoming
                .borrow_mut()
                .extend(GatewayPacketV2Codec::encode(&f.to_packet().unwrap()));
            let before = owner.source_records().len();
            owner.poll();
            assert!(owner.source_records().len() > before);
        }
        drop(release);
        if late {
            wait_for_audit(&owner);
            owner.poll();
            assert!(owner.snapshot().first_fault.is_some() && !owner.snapshot().can_arm);
        } else {
            advance(&mut owner, |s| s.can_arm);
            assert!(owner.audit_entries().is_empty());
        }
        owner.close_source().unwrap();
        owner.finish_audit().unwrap();
        let saved = open_guarded_audit_page(path, 0, 128).unwrap();
        assert_eq!(saved.recovery, GuardedAuditRecoveryV1::Finalized);
        let boundary = saved
            .entries
            .iter()
            .position(|e| matches!(e, GuardedAuditEntryV1::CycleBoundary { .. }))
            .unwrap();
        assert!(saved.entries[boundary + 1..].iter().all(|e| !matches!(
            e,
            GuardedAuditEntryV1::GatewayEvidence {
                intent: Some(_),
                ..
            }
        )));
        assert_eq!(tx_count(&io), 3);
    }
}

#[test]
fn actual_c_cycle_is_audited_before_each_write_and_reopens_exact_results() {
    let (mut owner, io, time, _, _, path) = setup(None, false);
    assert!(owner.request_target(725).is_err());
    arm(&mut owner);
    time.set(200);
    owner.request_target(725).unwrap();
    advance(&mut owner, |s| {
        s.commands.iter().any(|c| {
            matches!(
                c.phase,
                GuardedCommandPhaseV2::TerminalObserved { tx_id: 1, .. }
            )
        })
    });
    assert!(owner.request_target(725).is_err());
    time.set(300);
    assert!(
        !owner.snapshot().armed,
        "one-use permission was consumed; the token remains only for Disarm"
    );
    owner.request_disarm().unwrap();
    advance(&mut owner, |s| {
        s.commands
            .last()
            .is_some_and(|c| c.phase == GuardedCommandPhaseV2::DisableObserved)
    });
    assert_eq!(tx_count(&io), 3);
    assert!(owner.snapshot().first_fault.is_none());
    owner.request_stop();
    advance(&mut owner, |s| {
        s.source_state == Some(RxSessionV2State::Stopped)
    });
    let receipt = owner.close_source().unwrap();
    assert!(receipt.stop_confirmed && io.closed.get());
    assert!(
        owner.snapshot().first_fault.is_none(),
        "clean Stop is not a source fault"
    );
    owner.finish_audit().unwrap();
    let file = open_guarded_audit_v1(path).unwrap();
    assert_eq!(file.recovery, GuardedAuditRecoveryV1::Finalized);
    assert_eq!(file.entries, owner.audit_entries());
    assert!(file.entries.iter().any(|e| matches!(e, GuardedAuditEntryV1::GatewayEvidence {record, ..} if record.packet.request_id() == GatewayRequestId::new(11))));
    assert!(
        owner
            .snapshot()
            .commands
            .iter()
            .all(|c| c.first_fault.is_none())
    );
}
#[test]
fn blocked_real_storage_does_not_dispatch_and_canceled_ack_never_revives() {
    let (mut owner, io, _, entered, release, _) = setup(Some(false), false);
    let _release = Release(release.clone());
    owner.request_arm().unwrap();
    entered
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    for _ in 0..4 {
        owner.poll();
    }
    assert_eq!(tx_count(&io), 0);
    // Derived from an actual C-produced frame, with metadata moved to the
    // pre-grant receive horizon. A blocked file must not block valid intake.
    let p = GatewayPacketV2Codec::decode_framed(&g()["mixed.2"]).unwrap();
    let mut evidence =
        cansim_physical::gateway_evidence_payload_v2::EvidencePayloadV2::decode(&p).unwrap();
    evidence.metadata.stream_sequence = 0;
    io.incoming
        .borrow_mut()
        .extend(GatewayPacketV2Codec::encode(&evidence.to_packet().unwrap()));
    owner.poll();
    assert!(owner.snapshot().first_fault.is_none());
    assert!(owner.source_records().iter().any(|r|matches!(r,RxSessionV2Record::Admission(a)
        if matches!(a.classification,cansim_physical::gateway_capture_admission_v2::CaptureAdmissionKindV2::Evidence{..}))));
    assert!(owner.finish_audit().is_err());
    owner.cancel_pending().unwrap();
    release.send(()).unwrap();
    wait_for_audit(&owner);
    for _ in 0..30 {
        owner.poll();
        std::thread::yield_now();
    }
    assert_eq!(tx_count(&io), 0);
    assert!(owner.request_arm().is_err());
    owner.close_source();
    owner.finish_audit().unwrap();
}
#[test]
fn changed_scope_while_saving_faults_without_a_control_write() {
    let (mut owner, io, _, entered, release, _) = setup(Some(false), false);
    let _release = Release(release.clone());
    owner.request_arm().unwrap();
    entered
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    // Real C Ready for a replacement capture, not an independently mocked fault.
    io.incoming.borrow_mut().extend(g()["replace.3"].clone());
    owner.poll();
    assert!(owner.snapshot().first_fault.is_some());
    release.send(()).unwrap();
    owner.poll();
    assert_eq!(tx_count(&io), 0);
}
#[test]
fn pending_intent_deadline_is_rechecked_after_disk_delay() {
    let (mut owner, io, time, entered, release, _) = setup(Some(true), false);
    let _release = Release(release.clone());
    arm(&mut owner);
    owner.request_target(725).unwrap();
    entered
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    time.set(owner.snapshot().grant_host_deadline_us.unwrap());
    owner.poll();
    release.send(()).unwrap();
    wait_for_audit(&owner);
    owner.poll();
    assert_eq!(tx_count(&io), 1);
    assert!(owner.snapshot().first_fault.is_some());
}
#[test]
fn partial_early_reply_cannot_cross_dispatch_and_become_a_grant() {
    let (mut owner, io, _, entered, release, _) = setup(Some(false), false);
    let _release = Release(release.clone());
    owner.request_arm().unwrap();
    entered
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    let reply = g()["mixed.1"].clone();
    io.incoming.borrow_mut().extend(reply[..8].iter().copied());
    owner.poll();
    release.send(()).unwrap();
    wait_for_audit(&owner);
    owner.poll();
    assert_eq!(tx_count(&io), 0);
    io.incoming.borrow_mut().extend(reply[8..].iter().copied());
    owner.poll();
    assert_eq!(tx_count(&io), 0);
    assert!(!owner.snapshot().armed);
    assert!(owner.snapshot().first_fault.is_some());
}

#[test]
fn clock_is_rechecked_after_receipt_lookup_before_the_write() {
    let (mut owner, io, _, entered, release, _) = setup(Some(true), false);
    let _release = Release(release.clone());
    arm(&mut owner);
    owner.request_target(725).unwrap();
    entered
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    release.send(()).unwrap();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let a = owner.audit_status().unwrap();
        if a.acknowledged == a.submitted {
            break;
        }
        assert!(std::time::Instant::now() < end);
        std::thread::yield_now();
    }
    // Start/read/pre-ACK time still valid; time crosses expiry immediately
    // afterwards. The final revalidation, not write-completion, must see it.
    io.jump_after_call.set(Some((
        io.clock_calls.get() + 3,
        owner.snapshot().grant_host_deadline_us.unwrap(),
    )));
    owner.poll();
    assert_eq!(
        tx_count(&io),
        1,
        "an old pre-ACK clock cannot authorize dispatch"
    );
}
#[test]
fn audit_failure_after_accepted_preserves_terminal_and_explicit_disarm_with_gap() {
    let (mut owner, io, _, _, _, _) = setup(None, true);
    io.hold_terminal.set(true);
    arm(&mut owner);
    owner.request_target(725).unwrap();
    advance(&mut owner, |s| {
        s.audit_failure.is_some()
            && s.commands.iter().any(|c| {
                matches!(
                    c.phase,
                    GuardedCommandPhaseV2::AwaitingController { tx_id: 1 }
                )
            })
    });
    io.incoming
        .borrow_mut()
        .extend([g()["mixed.4"].clone(), g()["mixed.5"].clone()].concat());
    advance(&mut owner, |s| {
        s.commands.iter().any(|c| {
            matches!(
                c.phase,
                GuardedCommandPhaseV2::TerminalObserved { tx_id: 1, .. }
            )
        })
    });
    assert!(owner.snapshot().audit_gap);
    assert!(owner.request_target(725).is_err());
    io.gap_disarm.set(true);
    owner.request_disarm().unwrap();
    advance(&mut owner, |s| {
        s.commands
            .last()
            .is_some_and(|c| c.phase == GuardedCommandPhaseV2::DisableObserved)
    });
    assert_eq!(tx_count(&io), 3);
    owner.close_source();
    assert!(owner.finish_audit().is_err());
}
#[test]
fn source_closes_before_waiting_for_storage_and_drop_does_not_finalize() {
    let (mut owner, io, _, entered, release, path) = setup(Some(false), false);
    let _release = Release(release.clone());
    owner.request_arm().unwrap();
    entered
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    assert!(owner.close_source().is_some());
    assert!(io.closed.get());
    release.send(()).unwrap();
    drop(owner);
    assert_eq!(
        open_guarded_audit_v1(path).unwrap().recovery,
        GuardedAuditRecoveryV1::Incomplete
    );
}

#[test]
fn uncertain_write_is_audited_once_and_never_retried() {
    let (mut owner, io, _, _, _, path) = setup(None, false);
    arm(&mut owner);
    io.fail_write.set(true);
    owner.request_target(725).unwrap();
    advance(&mut owner, |s| {
        s.source_state == Some(RxSessionV2State::Failed)
    });
    assert_eq!(io.tx_attempts.get(), 2);
    assert_eq!(
        owner.snapshot().commands[1].phase,
        GuardedCommandPhaseV2::DispatchUncertain
    );
    for _ in 0..5 {
        owner.poll();
    }
    assert_eq!(io.tx_attempts.get(), 2);
    assert!(owner.request_arm().is_err());
    let source = owner.close_source().unwrap();
    assert!(source.first_fault.is_some());
    owner.finish_audit().unwrap();
    assert!(
        open_guarded_audit_v1(path)
            .unwrap()
            .entries
            .iter()
            .any(|e| matches!(
                e,
                GuardedAuditEntryV1::Dispatch {
                    write: RxSessionV2Record::Write {
                        outcome: RxSessionV2WriteOutcome::Uncertain(_),
                        ..
                    },
                    ..
                }
            ))
    );
}

#[test]
fn unowned_reply_storm_cannot_consume_reserved_terminal_slot() {
    let (mut owner, io, _, _, _, path) = setup(None, false);
    io.hold_terminal.set(true);
    arm(&mut owner);
    owner.request_target(725).unwrap();
    advance(&mut owner, |s| {
        s.commands.iter().any(|c| {
            matches!(
                c.phase,
                GuardedCommandPhaseV2::AwaitingController { tx_id: 1 }
            )
        })
    });
    // Derived same-scope C grant, unexpected request identity. Admission keeps
    // valid ordering; application rejects it without forgetting accepted work.
    let p = GatewayPacketV2Codec::decode_framed(&g()["mixed.1"]).unwrap();
    let mut grant = cansim_physical::gateway_tx_payload_v2::TxResultPayloadV2::decode(&p).unwrap();
    for seq in 3..53 {
        grant.metadata.stream_sequence = seq;
        grant.metadata.device_time_us = 170;
        io.incoming
            .borrow_mut()
            .extend(GatewayPacketV2Codec::encode(
                &grant.to_packet(GatewayRequestId::new(999)).unwrap(),
            ));
        owner.poll();
    }
    assert!(owner.snapshot().first_fault.is_some());
    let p = GatewayPacketV2Codec::decode_framed(&g()["mixed.5"]).unwrap();
    let mut terminal =
        cansim_physical::gateway_tx_payload_v2::TxResultPayloadV2::decode(&p).unwrap();
    terminal.metadata.stream_sequence = 53;
    terminal.metadata.device_time_us = 171;
    io.incoming
        .borrow_mut()
        .extend(GatewayPacketV2Codec::encode(
            &terminal.to_packet(GatewayRequestId::new(11)).unwrap(),
        ));
    advance(&mut owner, |s| {
        s.commands.iter().any(|c| {
            matches!(
                c.phase,
                GuardedCommandPhaseV2::TerminalObserved { tx_id: 1, .. }
            )
        })
    });
    assert_eq!(owner.snapshot().coalesced_audit_evidence, 49);
    owner.close_source();
    owner.finish_audit().unwrap();
    let file = open_guarded_audit_v1(path).unwrap();
    assert!(file.entries.len() < 32);
    assert!(file.entries.iter().any(|e|matches!(e,GuardedAuditEntryV1::HostDecision{detail,..} if detail.contains("coalesced 49"))));
}

#[test]
fn attachment_refuses_wrong_scope_insufficient_or_used_reserve_and_stopping_source() {
    for (capacity, scope, used, stop) in [
        (31, false, false, false),
        (32, true, false, false),
        (32, false, true, false),
        (32, false, false, true),
    ] {
        let (mut rx, mut audit, io, _, _, _, _) = parts(None, false, capacity, scope, false);
        if used {
            audit
                .submit(&GuardedAuditEntryV1::HostDecision {
                    intent: None,
                    at: cansim_physical::HostReceiptTimeUs::new(100),
                    reason: GuardedAuditReasonV1::Canceled,
                    detail: "already used".into(),
                })
                .unwrap();
        }
        if stop {
            rx.request_stop();
        }
        assert!(Owner::attach(rx, audit).is_err());
        assert!(io.closed.get());
        assert_eq!(io.tx_attempts.get(), 0);
    }
}

#[test]
fn audit_matching_ready_cannot_hide_a_different_discovery_configuration() {
    let (rx, audit, io, _, _, _, _) = parts(None, false, 32, false, true);
    assert!(
        Owner::attach(rx, audit).is_err(),
        "Ready and audit agree, but discovery reports a different configuration"
    );
    assert!(io.closed.get());
    assert_eq!(io.tx_attempts.get(), 0);
}
