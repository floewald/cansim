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
                let archive =
                    open_guarded_audit_v1(self.io.path.borrow().as_ref().unwrap()).unwrap();
                assert!(archive.entries.iter().any(|e| matches!(e,
                    GuardedAuditEntryV1::Intent { write: RxSessionV2Record::Write {bytes: b, ..} } if b == bytes)),
                    "real persisted intent must precede the only port writer");
            }
            match request.control {
                TxControlV2::Arm => v["mixed.1"].clone(),
                TxControlV2::MoveTo { target_ticks, .. } => {
                    assert_eq!(target_ticks, 725);
                    if self.io.fail_write.get() {
                        return Err("injected uncertain write".into());
                    }
                    (2..if self.io.hold_terminal.get() { 4 } else { 6 })
                        .flat_map(|i| v[&format!("mixed.{i}")].clone())
                        .collect()
                }
                TxControlV2::Disarm { .. } => v["mixed.6"].clone(),
            }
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
}
impl GuardedAuditSinkV1 for Sink {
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
            let blocks = match e {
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
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "cansim-guarded-owner-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("commands.csga");
    let io = Io::default();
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
    let sink = GuardedAuditRecordingV1::create(&path, context).unwrap();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let sink = Sink {
        inner: sink,
        block: block.map(|target| (target, entered_tx, release_rx)),
        fail_accepted,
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
