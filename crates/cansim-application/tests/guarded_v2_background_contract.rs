//! Real command owner/storage and C-produced peer replies, external I/O only.
use cansim_application::*;
use cansim_physical::HostReceiptTimeUs;
use cansim_physical::gateway_packet_v2::GatewayPacketV2Codec;
use cansim_physical::gateway_session_payload_v2::SessionPayloadV2;
use cansim_physical::gateway_tx_payload_v2::{TxControlV2, TxRequestPayloadV2};
use std::{
    collections::{BTreeMap, VecDeque},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    time::Duration,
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
                    .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
                    .collect(),
            )
        })
        .collect()
}
enum Action {
    Block(SyncSender<()>, Receiver<()>, bool),
    Bytes(Vec<u8>),
    Panic,
}
struct Port {
    ready: VecDeque<u8>,
    writes: Arc<AtomicU64>,
    closed: Arc<AtomicBool>,
    actions: Receiver<Action>,
    idle: SyncSender<()>,
    path: PathBuf,
    inspections: Arc<AtomicU64>,
    registry: ConnectionReservationRegistry,
}
impl RxSessionV2Port for Port {
    fn inspect_first_fault(&mut self, original: &RxSessionV2Receipt) {
        assert_eq!(original.state, RxSessionV2State::Failed);
        assert!(original.first_fault.is_some());
        assert!(!self.closed.load(Ordering::SeqCst));
        assert!(
            self.registry
                .claim(
                    ConnectionReservationTarget::ExclusiveFallback,
                    "inspection competitor"
                )
                .is_err()
        );
        self.inspections.fetch_add(1, Ordering::SeqCst);
    }
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        let p = GatewayPacketV2Codec::decode_framed(bytes).unwrap();
        let g = vectors(include_str!(
            "../../../hil/fixtures/gateway-guarded-runtime-v2.hex"
        ));
        let reply = if let Ok(q) = TxRequestPayloadV2::decode(&p) {
            let a = open_guarded_audit_v1(&self.path).unwrap();
            assert!(a.entries.iter().any(|e|matches!(e,GuardedAuditEntryV1::Intent{write:RxSessionV2Record::Write{bytes:b,..}} if b==bytes)));
            self.writes.fetch_add(1, Ordering::SeqCst);
            match q.control {
                TxControlV2::Arm => g["mixed.1"].clone(),
                TxControlV2::MoveTo { .. } => (2..6)
                    .flat_map(|i| g[&format!("mixed.{i}")].clone())
                    .collect(),
                TxControlV2::Disarm { .. } => g["mixed.6"].clone(),
            }
        } else {
            match SessionPayloadV2::decode(&p).unwrap() {
                SessionPayloadV2::Discover => {
                    vectors(include_str!("../../../hil/fixtures/session-v2-rx-cli.hex"))["read.0"]
                        .clone()
                }
                SessionPayloadV2::Start(_) => g["mixed.0"].clone(),
                SessionPayloadV2::Stop(identity) if self.writes.load(Ordering::SeqCst) == 0 => {
                    GatewayPacketV2Codec::encode(
                        &SessionPayloadV2::Stopped {
                            identity,
                            next_sequence: 0,
                            device_time_us: 120,
                            disposition:
                                cansim_physical::gateway_session_payload_v2::TxDispositionV2::None,
                        }
                        .to_packet(p.request_id())
                        .unwrap(),
                    )
                }
                SessionPayloadV2::Stop(_) => g["mixed.7"].clone(),
                _ => panic!(),
            }
        };
        self.ready.extend(reply);
        Ok(())
    }
    fn read(&mut self, out: &mut [u8]) -> Result<usize, String> {
        if self.ready.is_empty() {
            let _ = self.idle.try_send(());
            match self.actions.recv_timeout(Duration::from_millis(5)) {
                Ok(Action::Block(entered, release, fail)) => {
                    entered.send(()).unwrap();
                    release.recv_timeout(Duration::from_secs(5)).unwrap();
                    if fail {
                        return Err("injected source fault".into());
                    }
                }
                Ok(Action::Panic) => panic!("injected worker panic"),
                Ok(Action::Bytes(bytes)) => self.ready.extend(bytes),
                Err(_) => {}
            }
        }
        let n = out.len().min(self.ready.len());
        for b in &mut out[..n] {
            *b = self.ready.pop_front().unwrap();
        }
        Ok(n)
    }
}
impl Drop for Port {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
    }
}
type Clock = Box<dyn FnMut() -> u64 + Send>;
type Background = BackgroundGuardedMotorSessionV2Owner<Port, Clock>;
struct Bench {
    source: Option<GuardedMotorSessionV2Owner<Port, Clock>>,
    actions: SyncSender<Action>,
    idle: Receiver<()>,
    writes: Arc<AtomicU64>,
    closed: Arc<AtomicBool>,
    registry: ConnectionReservationRegistry,
    path: PathBuf,
    clock_panic: Arc<AtomicBool>,
    audit_fail: Arc<AtomicBool>,
    inspections: Arc<AtomicU64>,
}
struct Sink {
    inner: GuardedAuditRecordingV1,
    block: Option<(SyncSender<()>, Receiver<()>)>,
    fail: Arc<AtomicBool>,
}

fn fail_target_intent_only(enabled: bool, entry: &GuardedAuditEntryV1) -> bool {
    enabled && matches!(entry, GuardedAuditEntryV1::Intent { .. })
}

#[test]
fn target_intent_failure_injection_does_not_fail_an_earlier_arm_observation() {
    let observation = GuardedAuditEntryV1::GatewayEvidence {
        intent: Some(0),
        record: records_for_fault_injection(),
    };
    let intent = GuardedAuditEntryV1::Intent {
        write: RxSessionV2Record::Write {
            at: HostReceiptTimeUs::new(1),
            finished_at: None,
            bytes: Vec::new(),
            outcome: RxSessionV2WriteOutcome::Pending,
        },
    };
    assert!(!fail_target_intent_only(true, &observation));
    assert!(fail_target_intent_only(true, &intent));
    assert!(!fail_target_intent_only(false, &intent));
}

fn records_for_fault_injection()
-> cansim_physical::gateway_capture_admission_v2::CaptureAdmissionRecordV2 {
    use cansim_physical::gateway_capture_admission_v2::CaptureAdmissionV2;
    use cansim_physical::gateway_session_payload_v2::CaptureProposalV2;
    let frames = vectors(include_str!(
        "../../../hil/fixtures/gateway-guarded-runtime-v2.hex"
    ));
    let mut admission = CaptureAdmissionV2::new_guarded(
        cansim_physical::GatewayRequestId::new(99),
        CaptureProposalV2 {
            boot: 7,
            predecessor_epoch: 0,
            nonce: [0x11; 16],
        },
        500000,
    )
    .unwrap();
    for key in ["mixed.0", "mixed.1"] {
        let packet = GatewayPacketV2Codec::decode_framed(&frames[key]).unwrap();
        let admitted = admission.ingest(packet, HostReceiptTimeUs::new(1000));
        if key == "mixed.1" {
            return admitted;
        }
    }
    unreachable!()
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
        if fail_target_intent_only(self.fail.load(Ordering::SeqCst), e) {
            return Err("injected required audit failure".into());
        }
        if matches!(e, GuardedAuditEntryV1::Intent { .. })
            && let Some((entered, release)) = self.block.take()
        {
            entered.send(()).unwrap();
            release.recv_timeout(Duration::from_secs(30)).unwrap();
        }
        self.inner.append(e).map_err(|e| e.to_string())
    }
    fn finish(&mut self, c: GuardedAuditCloseV1) -> Result<(), String> {
        self.inner.finish(c).map_err(|e| e.to_string())
    }
}
fn setup() -> Bench {
    setup_blocked(None)
}
fn setup_blocked(block: Option<(SyncSender<()>, Receiver<()>)>) -> Bench {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let path = std::env::temp_dir().join(format!(
        "cansim-guarded-background-{}-{}.audit",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let (actions, input) = mpsc::sync_channel(8);
    let (idle, observed) = mpsc::sync_channel(1);
    let writes = Arc::new(AtomicU64::new(0));
    let closed = Arc::new(AtomicBool::new(false));
    let inspections = Arc::new(AtomicU64::new(0));
    let clock_panic = Arc::new(AtomicBool::new(false));
    let clock_flag = clock_panic.clone();
    let port = Port {
        ready: VecDeque::new(),
        writes: writes.clone(),
        closed: closed.clone(),
        actions: input,
        idle,
        path: path.clone(),
        inspections: inspections.clone(),
        registry: registry.clone(),
    };
    let mut rx = RxSessionV2Owner::open_guarded_observer(
        &registry,
        [0x11; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(port),
        Box::new(move || {
            assert!(!clock_flag.load(Ordering::SeqCst), "injected clock panic");
            1000_u64
        }) as Clock,
    )
    .unwrap();
    for _ in 0..8 {
        rx.poll();
        if rx.state() == RxSessionV2State::Capturing {
            break;
        }
    }
    let ready=rx.records().iter().find_map(|r|if let RxSessionV2Record::Admission(a)=r {if let cansim_physical::gateway_capture_admission_v2::CaptureAdmissionKindV2::Ready{value,..}=a.classification {Some(value)}else{None}}else{None}).unwrap();
    let context = GuardedAuditContextV1 {
        run_id: [0x42; 16],
        source: RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        scope: cansim_physical::gateway_tx_payload_v2::TxScopeV2 {
            identity: cansim_physical::gateway_session_payload_v2::CaptureIdentityV2 {
                boot: ready.proposal.boot,
                capture_epoch: ready.capture_epoch,
                nonce: ready.proposal.nonce,
            },
            configuration: ready.configuration,
        },
    };
    let sink = GuardedAuditRecordingV1::create(&path, context).unwrap();
    let audit_fail = Arc::new(AtomicBool::new(false));
    let worker = GuardedAuditWorkerV1::start(
        32,
        Sink {
            inner: sink,
            block,
            fail: audit_fail.clone(),
        },
    )
    .unwrap();
    let source = GuardedMotorSessionV2Owner::attach(rx, worker).unwrap();
    Bench {
        source: Some(source),
        actions,
        idle: observed,
        writes,
        closed,
        registry,
        path,
        clock_panic,
        audit_fail,
        inspections,
    }
}
#[test]
fn runtime_failure_inspects_once_before_drop_but_stop_shutdown_and_panic_do_not() {
    for mode in [
        "failure",
        "stop",
        "shutdown",
        "panic",
        "shutdown_races_failure",
    ] {
        let mut b = setup();
        let mut bg = Background::start(b.source.take().unwrap(), 8).unwrap();
        let h = bg.handle();
        b.idle.recv_timeout(Duration::from_secs(5)).unwrap();
        match mode {
            "failure" | "shutdown_races_failure" => {
                let (entered, seen) = mpsc::sync_channel(1);
                let (release, resume) = mpsc::channel();
                b.actions
                    .send(Action::Block(entered, resume, true))
                    .unwrap();
                seen.recv_timeout(Duration::from_secs(5)).unwrap();
                if mode == "shutdown_races_failure" {
                    h.request_shutdown();
                }
                release.send(()).unwrap();
            }
            "stop" => h.request_capture_stop(),
            "shutdown" => h.request_shutdown(),
            "panic" => b.actions.send(Action::Panic).unwrap(),
            _ => unreachable!(),
        }
        wait_state(&h, |s| s.closed);
        if mode == "panic" {
            assert!(bg.close().is_err());
        } else {
            bg.close().unwrap();
        }
        assert_eq!(
            b.inspections.load(Ordering::SeqCst),
            u64::from(mode == "failure" || mode == "shutdown_races_failure"),
            "{mode}"
        );
        assert!(b.closed.load(Ordering::SeqCst));
        assert!(
            b.registry
                .claim(
                    ConnectionReservationTarget::ExclusiveFallback,
                    "after close"
                )
                .is_ok()
        );
        bg.close().ok();
        assert_eq!(
            b.inspections.load(Ordering::SeqCst),
            u64::from(mode == "failure" || mode == "shutdown_races_failure")
        );
    }
}
fn wait_state(
    handle: &GuardedMotorSessionV2Handle,
    check: impl Fn(&GuardedMotorSessionV2LiveSnapshot) -> bool,
) {
    let until = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < until {
        if check(&handle.snapshot().unwrap()) {
            return;
        }
        std::thread::yield_now();
    }
    panic!("state deadline");
}
fn submit(
    handle: &GuardedMotorSessionV2Handle,
    command: GuardedMotorSessionV2Action,
) -> GuardedMotorSessionV2Selection {
    let before = handle.snapshot().unwrap();
    let selected = before.selection.unwrap();
    handle
        .submit(selected, command)
        .unwrap()
        .recv_timeout(Duration::from_secs(5))
        .unwrap()
        .unwrap_or_else(|error| {
            panic!(
                "synthetic {command:?} rejected: {error}; before={before:?}; after={:?}",
                handle.snapshot()
            )
        });
    selected
}
#[test]
fn autonomous_cycle_persists_before_writes_and_closes_before_audit_finish() {
    let mut b = setup();
    let mut bg = Background::start(b.source.take().unwrap(), 4).unwrap();
    let h = bg.handle();
    b.idle.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    let stale = submit(&h, GuardedMotorSessionV2Action::Arm);
    wait_state(&h, |s| s.control.armed);
    assert!(
        h.submit(stale, GuardedMotorSessionV2Action::Target(725))
            .is_err()
    );
    assert!(h.snapshot().unwrap().motor_panel.requested.is_none());
    submit(&h, GuardedMotorSessionV2Action::Target(725));
    let staged = h.snapshot().unwrap().motor_panel.requested.unwrap();
    assert_eq!(staged.target_ticks, 725);
    assert_eq!(staged.request_id.value(), 11);
    wait_state(&h, |s| {
        s.control
            .commands
            .iter()
            .any(|c| matches!(c.phase, GuardedCommandPhaseV2::TerminalObserved { .. }))
    });
    submit(&h, GuardedMotorSessionV2Action::Disarm);
    wait_state(&h, |s| s.control.disarm_confirmed);
    h.request_capture_stop();
    wait_state(&h, |s| s.closed);
    assert_eq!(
        h.snapshot().unwrap().motor_panel.requested.as_ref(),
        Some(&staged)
    );
    assert!(b.closed.load(Ordering::SeqCst));
    assert!(
        b.registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "before join"
            )
            .is_err()
    );
    assert!(bg.finish_audit().is_err());
    bg.close().unwrap();
    bg.finish_audit().unwrap();
    assert!(
        b.registry
            .claim(ConnectionReservationTarget::ExclusiveFallback, "after join")
            .is_ok()
    );
    assert_eq!(b.writes.load(Ordering::SeqCst), 3);
    let archive = open_guarded_audit_v1(&b.path).unwrap();
    assert_eq!(
        archive
            .entries
            .iter()
            .filter(|e| matches!(e, GuardedAuditEntryV1::Dispatch { .. }))
            .count(),
        3
    );
    let page = h.page(None, 2).unwrap();
    assert!(page.omitted_before_page > 0);
    assert_eq!(page.records.len(), 2);
    assert!(h.submit(stale, GuardedMotorSessionV2Action::Arm).is_err());
}
#[test]
fn queued_action_revalidates_after_intake_fault_and_mailbox_is_bounded() {
    let mut b = setup();
    let mut bg = Background::start(b.source.take().unwrap(), 8).unwrap();
    let h = bg.handle();
    let (entered, seen) = mpsc::sync_channel(1);
    let (release, resume) = mpsc::channel();
    b.actions
        .send(Action::Block(entered, resume, true))
        .unwrap();
    seen.recv_timeout(Duration::from_secs(5)).unwrap();
    let selected = h.snapshot().unwrap().selection.unwrap();
    let result = h
        .submit(selected, GuardedMotorSessionV2Action::Arm)
        .unwrap();
    assert!(
        h.submit(selected, GuardedMotorSessionV2Action::Arm)
            .is_err()
    );
    release.send(()).unwrap();
    assert!(
        result
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .is_err()
    );
    wait_state(&h, |s| s.closed);
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    bg.close().unwrap();
}
#[test]
fn foreign_selection_and_worker_panic_never_restore_authority() {
    let mut a = setup();
    let mut b = setup();
    let mut one = Background::start(a.source.take().unwrap(), 8).unwrap();
    let mut two = Background::start(b.source.take().unwrap(), 8).unwrap();
    let h = one.handle();
    let other = two.handle();
    assert!(
        h.submit(
            other.snapshot().unwrap().selection.unwrap(),
            GuardedMotorSessionV2Action::Arm
        )
        .is_err()
    );
    assert!(h.page(other.page(None, 1).unwrap().next.into(), 1).is_err());
    a.actions.send(Action::Panic).unwrap();
    wait_state(&h, |s| s.closed);
    assert!(h.snapshot().unwrap().worker_failure.is_some());
    assert!(one.close().is_err());
    two.close().unwrap();
    assert_eq!(a.writes.load(Ordering::SeqCst), 0);
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
}
#[test]
fn shutdown_refuses_queued_action_without_implicit_disarm_or_finalization() {
    let mut b = setup();
    let mut bg = Background::start(b.source.take().unwrap(), 8).unwrap();
    let h = bg.handle();
    let (entered, seen) = mpsc::sync_channel(1);
    let (release, resume) = mpsc::channel();
    b.actions
        .send(Action::Block(entered, resume, false))
        .unwrap();
    seen.recv_timeout(Duration::from_secs(5)).unwrap();
    let result = h
        .submit(
            h.snapshot().unwrap().selection.unwrap(),
            GuardedMotorSessionV2Action::Arm,
        )
        .unwrap();
    h.request_shutdown();
    release.send(()).unwrap();
    bg.close().unwrap();
    assert!(
        result
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .is_err()
    );
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    drop(bg);
    assert!(open_guarded_audit_v1(&b.path).unwrap().closed.is_none());
}

#[test]
fn ordinary_observations_advance_without_ui_polls_and_preserve_selection() {
    let mut b = setup();
    let mut bg = Background::start(b.source.take().unwrap(), 2).unwrap();
    let h = bg.handle();
    let before = h.snapshot().unwrap();
    let g = vectors(include_str!(
        "../../../hil/fixtures/gateway-guarded-runtime-v2.hex"
    ));
    let p = GatewayPacketV2Codec::decode_framed(&g["mixed.2"]).unwrap();
    let mut e =
        cansim_physical::gateway_evidence_payload_v2::EvidencePayloadV2::decode(&p).unwrap();
    // Derived near miss/variation, not a new hardware fixture: the first
    // ordinary frame precedes Arm, hence its sequence is zero in this session.
    e.metadata.stream_sequence = 0;
    e.body = cansim_physical::gateway_evidence_payload_v2::EvidenceBodyV2::Frame {
        capture_point: cansim_core::CanCapturePoint::AdapterBusCapture,
        frame: cansim_core::CanFrame::classic_data(
            cansim_core::CanIdentifier::standard(0x101).unwrap(),
            &[0, 0, 0xd5, 2, 3, 0, 100, 0],
        )
        .unwrap(),
    };
    let bytes = GatewayPacketV2Codec::encode(&e.to_packet().unwrap());
    let (entered, seen) = mpsc::sync_channel(1);
    let (release, resume) = mpsc::channel();
    b.actions.send(Action::Bytes(bytes)).unwrap();
    b.actions
        .send(Action::Block(entered, resume, false))
        .unwrap();
    seen.recv_timeout(Duration::from_secs(5)).unwrap();
    // The next read is already entered, proving the prior observation was
    // consumed/published independently of all snapshot/page queries here.
    let after = h.snapshot().unwrap();
    assert!(after.total_records > before.total_records);
    assert_eq!(before.selection, after.selection);
    let retained = after.motor_panel.reported.clone().unwrap();
    assert_eq!(retained.actual_ticks, 0, "received zero is not unavailable");
    assert_eq!(retained.target_ticks, 725);
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    let p = h.page(None, 2).unwrap();
    assert!(p.omitted_before_page > 0);
    assert_eq!(h.page(Some(p.next), 2).unwrap().records.len(), 0);
    release.send(()).unwrap();
    // Two later original reads evict the status row from capacity two, but
    // cannot erase the inward-owned scalar or change the selection revision.
    b.actions.send(Action::Bytes(vec![0; 10])).unwrap();
    b.actions.send(Action::Bytes(vec![0; 10])).unwrap();
    let (entered, seen) = mpsc::sync_channel(1);
    let (release, resume) = mpsc::channel();
    b.actions
        .send(Action::Block(entered, resume, false))
        .unwrap();
    seen.recv_timeout(Duration::from_secs(5)).unwrap();
    let evicted = h.snapshot().unwrap();
    assert_eq!(evicted.motor_panel.reported.as_ref(), Some(&retained));
    assert_eq!(evicted.selection, after.selection);
    assert!(h.page(None, 2).unwrap().omitted_before_page > retained.raw_record_index);
    h.request_shutdown();
    release.send(()).unwrap();
    bg.close().unwrap();
    assert_eq!(
        h.snapshot().unwrap().motor_panel.reported.as_ref(),
        Some(&retained)
    );
}

#[test]
fn blocked_real_audit_allows_cancellation_and_source_join_before_storage_join() {
    let (entered, seen) = mpsc::sync_channel(1);
    let (release, resume) = mpsc::channel();
    let mut b = setup_blocked(Some((entered, resume)));
    let mut bg = Background::start(b.source.take().unwrap(), 8).unwrap();
    let h = bg.handle();
    submit(&h, GuardedMotorSessionV2Action::Arm);
    seen.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    let result = h
        .submit(
            h.snapshot().unwrap().selection.unwrap(),
            GuardedMotorSessionV2Action::CancelPending,
        )
        .unwrap()
        .recv_timeout(Duration::from_secs(5))
        .unwrap()
        .unwrap();
    assert_eq!(result, GuardedMotorSessionV2ActionResult::PendingCanceled);
    assert!(h.snapshot().unwrap().control.pending.is_none());
    // Source close returns while storage is still blocked, so neither worker
    // queries nor connection release depend on a disk append completing.
    bg.close().unwrap();
    assert!(b.closed.load(Ordering::SeqCst));
    assert!(
        b.registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "audit still blocked"
            )
            .is_ok()
    );
    release.send(()).unwrap();
    bg.finish_audit().unwrap();
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
}

#[test]
fn finite_admission_budget_and_drop_leave_no_resend_or_false_finalization() {
    let mut b = setup();
    let bg = Background::start(b.source.take().unwrap(), 8).unwrap();
    let h = bg.handle();
    for _ in 0..8 {
        let s = h.snapshot().unwrap().selection.unwrap();
        assert!(
            h.submit(s, GuardedMotorSessionV2Action::Target(725))
                .unwrap()
                .recv_timeout(Duration::from_secs(5))
                .unwrap()
                .is_err()
        );
    }
    assert!(
        h.submit(
            h.snapshot().unwrap().selection.unwrap(),
            GuardedMotorSessionV2Action::Arm
        )
        .is_err()
    );
    drop(bg);
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    assert!(b.closed.load(Ordering::SeqCst));
    assert!(open_guarded_audit_v1(&b.path).unwrap().closed.is_none());
}

#[test]
fn closed_snapshot_reports_pending_cancellation_not_stale_live_work() {
    let (entered, seen) = mpsc::sync_channel(1);
    let (release, resume) = mpsc::channel();
    let mut b = setup_blocked(Some((entered, resume)));
    let mut bg = Background::start(b.source.take().unwrap(), 8).unwrap();
    let h = bg.handle();
    submit(&h, GuardedMotorSessionV2Action::Arm);
    seen.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(h.snapshot().unwrap().control.pending.is_some());
    bg.close().unwrap();
    let closed = h.snapshot().unwrap();
    release.send(()).unwrap();
    bg.finish_audit().unwrap();
    assert!(closed.closed && closed.selection.is_none());
    assert!(
        closed.control.pending.is_none(),
        "resource close cancels staged work"
    );
    assert!(!closed.control.armed && !closed.control.disarm_confirmed);
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
}

#[test]
fn panic_publishes_closed_uncertainty_before_waiting_for_blocked_storage() {
    let (entered, seen) = mpsc::sync_channel(1);
    let (release, resume) = mpsc::channel();
    let mut b = setup_blocked(Some((entered, resume)));
    let mut bg = Background::start(b.source.take().unwrap(), 8).unwrap();
    let h = bg.handle();
    struct ReleaseOnDrop(mpsc::Sender<()>);
    impl Drop for ReleaseOnDrop {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }
    let _release_on_drop = ReleaseOnDrop(release.clone());
    submit(&h, GuardedMotorSessionV2Action::Arm);
    seen.recv_timeout(Duration::from_secs(5)).unwrap();
    b.actions.send(Action::Panic).unwrap();
    wait_state(&h, |s| s.closed);
    let snapshot = h.snapshot().unwrap();
    release.send(()).unwrap();
    assert!(bg.close().is_err());
    assert!(
        snapshot.closed && snapshot.selection.is_none(),
        "source already closed; storage join must not delay closed publication"
    );
    assert!(snapshot.worker_failure.is_some());
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
}

fn trace_worker(
    b: &Bench,
    source: RxSessionV2ArchiveSource,
) -> (RxSessionV2RecorderWorker, PathBuf) {
    let path = b.path.with_extension("csrs");
    let sink = RxSessionV2Recording::create(&path, source).unwrap();
    (RxSessionV2RecorderWorker::start(256, sink).unwrap(), path)
}
#[test]
fn guarded_cycle_records_original_prefix_and_audit_independently_of_display() {
    let mut b = setup();
    let owner = b.source.take().unwrap();
    let source = owner.audit_status().unwrap().context.source;
    let (recorder, path) = trace_worker(&b, source);
    let mut bg = Background::start_recorded(owner, 2, recorder).unwrap();
    let h = bg.handle();
    let recording = bg.recording_handle().unwrap();
    submit(&h, GuardedMotorSessionV2Action::Arm);
    wait_state(&h, |s| s.control.armed);
    submit(&h, GuardedMotorSessionV2Action::Target(725));
    wait_state(&h, |s| {
        s.control
            .commands
            .iter()
            .any(|c| matches!(c.phase, GuardedCommandPhaseV2::TerminalObserved { .. }))
    });
    submit(&h, GuardedMotorSessionV2Action::Disarm);
    wait_state(&h, |s| s.control.disarm_confirmed);
    assert!(bg.finish_recording().is_err());
    h.request_capture_stop();
    wait_state(&h, |s| s.closed);
    bg.close().unwrap();
    let saved = bg.finish_recording().unwrap();
    assert!(saved.finished && saved.first_failure.is_none());
    assert_eq!(saved.acknowledged, bg.receipt().unwrap().records.len());
    let archive = open_rx_session_v2_archive(path).unwrap();
    assert_eq!(archive.records, bg.receipt().unwrap().records);
    assert_eq!(archive.summary, Some(bg.receipt().unwrap().summary()));
    assert_eq!(archive.recovery, RxSessionV2ArchiveRecovery::Finalized);
    assert_eq!(archive.source, source);
    assert_eq!(h.snapshot().unwrap().retained_records, 2);
    assert_eq!(recording.snapshot().unwrap().submitted, saved.acknowledged);
    bg.finish_audit().unwrap();
    assert_eq!(b.writes.load(Ordering::SeqCst), 3);
    assert!(open_guarded_audit_v1(&b.path).unwrap().closed.is_some());
}

#[test]
fn optional_trace_close_does_not_detach_required_audit_or_inhibit_control() {
    let mut b = setup();
    let owner = b.source.take().unwrap();
    let (recorder, path) = trace_worker(&b, owner.audit_status().unwrap().context.source);
    let mut bg = Background::start_recorded(owner, 4, recorder).unwrap();
    let h = bg.handle();
    h.request_recording_close();
    submit(&h, GuardedMotorSessionV2Action::Arm);
    wait_state(&h, |s| s.control.armed);
    submit(&h, GuardedMotorSessionV2Action::Target(725));
    wait_state(&h, |s| {
        s.control
            .commands
            .iter()
            .any(|c| matches!(c.phase, GuardedCommandPhaseV2::TerminalObserved { .. }))
    });
    submit(&h, GuardedMotorSessionV2Action::Disarm);
    wait_state(&h, |s| s.control.disarm_confirmed);
    h.request_capture_stop();
    wait_state(&h, |s| s.closed);
    bg.close().unwrap();
    assert!(bg.finish_recording().is_err());
    assert!(!bg.close_recording().unwrap().finished);
    bg.finish_audit().unwrap();
    assert!(open_guarded_audit_v1(&b.path).unwrap().closed.is_some());
    assert!(
        open_rx_session_v2_archive(path).unwrap().records.len()
            < bg.receipt().unwrap().records.len()
    );
    assert_eq!(b.writes.load(Ordering::SeqCst), 3);
}

#[test]
fn mismatched_trace_source_refuses_before_background_and_closes_source() {
    let mut b = setup();
    let owner = b.source.take().unwrap();
    let mut source = owner.audit_status().unwrap().context.source;
    source.channel += 1;
    let (recorder, _) = trace_worker(&b, source);
    assert!(Background::start_recorded(owner, 4, recorder).is_err());
    assert!(b.closed.load(Ordering::SeqCst));
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    assert!(
        b.registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "refused trace"
            )
            .is_ok()
    );
}

fn growing_trace(b: &Bench, limited: bool) -> (GrowingRxSessionV2Recording, PathBuf) {
    use cansim_physical::recording_size::{RecordingSizePolicy, TraceLimitBehavior};
    let source = b
        .source
        .as_ref()
        .unwrap()
        .audit_status()
        .unwrap()
        .context
        .source;
    let path = b.path.with_extension("growing");
    let sink = GrowingRxSessionV2Recording::create(
        &path,
        [5; 16],
        source,
        RecordingSizePolicy::new(
            if limited { 1024 } else { 32768 },
            20_000_000,
            if limited {
                TraceLimitBehavior::StopRecording
            } else {
                TraceLimitBehavior::ContinueLinkedTrace
            },
        )
        .unwrap(),
    )
    .unwrap();
    (sink, path)
}

fn audited_cycle(h: &GuardedMotorSessionV2Handle) {
    submit(h, GuardedMotorSessionV2Action::Arm);
    wait_state(h, |s| s.control.armed);
    submit(h, GuardedMotorSessionV2Action::Target(725));
    wait_state(h, |s| {
        s.control
            .commands
            .iter()
            .any(|c| matches!(c.phase, GuardedCommandPhaseV2::TerminalObserved { .. }))
    });
    submit(h, GuardedMotorSessionV2Action::Disarm);
    wait_state(h, |s| s.control.disarm_confirmed);
}

// Empty delimiters exercise original read retention, not CAN throughput. Each
// batch is observed before the next; wall deadlines only guard worker progress.
fn grow_monitor(b: &Bench, h: &GuardedMotorSessionV2Handle, batches: u64) {
    let initial = h.snapshot().unwrap().total_records;
    for batch in 0..batches {
        for _ in 0..32 {
            b.actions.send(Action::Bytes(vec![0; 256])).unwrap();
        }
        wait_state(h, |s| {
            s.closed || s.total_records >= initial + (batch + 1) * 32
        });
        let state = h.snapshot().unwrap();
        assert!(!state.closed, "{state:?}");
        assert!(state.worker_failure.is_none());
        assert!(state.retained_records <= 2);
    }
}

#[test]
fn unrecorded_monitor_passes_old_caps_then_correlates_required_audited_cycle() {
    let mut b = setup();
    let mut bg = Background::start_monitor(b.source.take().unwrap(), 2).unwrap();
    let h = bg.handle();
    grow_monitor(&b, &h, 263);
    assert!(h.page(None, 2).unwrap().omitted_before_page > 8192);
    assert!(bg.recording_handle().is_none());
    audited_cycle(&h);
    h.request_capture_stop();
    wait_state(&h, |s| s.closed);
    assert!(b.closed.load(Ordering::SeqCst));
    bg.close().unwrap();
    let receipt = bg.receipt().unwrap();
    assert_eq!(receipt.state, RxSessionV2State::Stopped);
    assert!(receipt.stop_confirmed && receipt.first_fault.is_none());
    assert!(
        receipt.records.is_empty(),
        "no hidden whole-run raw journal"
    );
    assert!(receipt.frames > 0);
    assert_eq!((receipt.omitted_records, receipt.omitted_bytes), (0, 0));
    assert!(h.snapshot().unwrap().selection.is_none());
    assert!(bg.finish_recording().is_err());
    bg.finish_audit().unwrap();
    assert!(
        b.registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "after monitor close"
            )
            .is_ok()
    );
    assert_eq!(b.writes.load(Ordering::SeqCst), 3);
    let audit = open_guarded_audit_v1(&b.path).unwrap();
    assert!(audit.closed.is_some());
    assert!(audit.entries.len() <= 32);
    assert_eq!(
        audit
            .entries
            .iter()
            .filter(|e| matches!(e, GuardedAuditEntryV1::Dispatch { .. }))
            .count(),
        3
    );
}

#[test]
fn rolling_monitor_does_not_hide_source_fault_or_restore_authority() {
    let mut b = setup();
    let mut bg = Background::start_monitor(b.source.take().unwrap(), 2).unwrap();
    let h = bg.handle();
    grow_monitor(&b, &h, 34); // beyond the old byte cap, then an independent fault
    let selection = h.snapshot().unwrap().selection.unwrap();
    let (entered, observed) = mpsc::sync_channel(1);
    let (release, resume) = mpsc::channel();
    b.actions
        .send(Action::Block(entered, resume, true))
        .unwrap();
    observed.recv_timeout(Duration::from_secs(5)).unwrap();
    release.send(()).unwrap();
    wait_state(&h, |s| s.closed);
    assert!(b.closed.load(Ordering::SeqCst));
    bg.close().unwrap();
    let receipt = bg.receipt().unwrap();
    assert_eq!(receipt.state, RxSessionV2State::Failed);
    assert!(receipt.first_fault.is_some() && !receipt.stop_confirmed);
    assert!(receipt.records.is_empty());
    assert!(!h.snapshot().unwrap().control.armed);
    assert!(
        h.submit(selection, GuardedMotorSessionV2Action::Arm)
            .is_err()
    );
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    assert!(
        b.registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "fault closed before audit finish"
            )
            .is_ok()
    );
    bg.finish_audit().unwrap();
}

#[test]
fn rejected_monitor_capacity_closes_source_without_dispatch() {
    let mut b = setup();
    assert!(Background::start_monitor(b.source.take().unwrap(), 0).is_err());
    assert!(b.closed.load(Ordering::SeqCst));
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    assert!(
        b.registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "rejected monitor"
            )
            .is_ok()
    );
}

#[test]
fn growing_guarded_trace_passes_old_caps_then_correlates_audited_cycle() {
    use cansim_recording_local::SegmentedPrefixRecovery;
    let mut b = setup();
    let (sink, path) = growing_trace(&b, false);
    let recorder = RxSessionV2RecorderWorker::start_growing(256, sink).unwrap();
    let storage = recorder.handle();
    let mut bg = Background::start_recorded(b.source.take().unwrap(), 2, recorder).unwrap();
    let h = bg.handle();
    // Empty framing delimiters grow the ORIGINAL read journal, without inventing
    // CAN sequence advancement or changing the C-produced control/Stop replies.
    // Pace test ingress to storage; this is composition, not a throughput claim.
    let initial = h.snapshot().unwrap().total_records;
    for batch in 0..263 {
        for _ in 0..32 {
            b.actions.send(Action::Bytes(vec![0; 256])).unwrap();
        }
        let expected = initial + (batch + 1) * 32;
        wait_state(&h, |s| {
            assert!(!s.closed, "source closed before growth: {s:?}");
            let saved = storage.snapshot().unwrap();
            assert!(saved.first_failure.is_none(), "{saved:?}");
            s.total_records >= expected && saved.acknowledged as u64 >= s.total_records
        });
    }
    audited_cycle(&h);
    assert!(bg.finish_recording().is_err());
    h.request_capture_stop();
    wait_state(&h, |s| s.closed);
    bg.close().unwrap();
    let saved = bg.finish_recording().unwrap();
    assert!(saved.finished && saved.first_failure.is_none());
    assert_eq!(
        saved.acknowledged as u64,
        h.snapshot().unwrap().total_records
    );
    assert!(saved.acknowledged > 8192);
    assert_eq!(h.snapshot().unwrap().retained_records, 2);
    let receipt = bg.receipt().unwrap();
    assert!(
        receipt.records.is_empty(),
        "history lives on disk, not in closure"
    );
    assert!(receipt.stop_confirmed && receipt.first_fault.is_none());
    let page = open_growing_rx_session_v2_page(&path, 8200, 16).unwrap();
    assert_eq!(page.recovery, SegmentedPrefixRecovery::Finalized);
    assert_eq!(page.verified_records, saved.acknowledged as u64);
    assert!(page.verified_bytes > 262144);
    assert_eq!(page.summary, Some(receipt.summary()));
    assert_eq!(page.records.len(), 16);
    let first = open_growing_rx_session_v2_page(&path, 0, 1).unwrap();
    assert!(matches!(
        first.records[0],
        RxSessionV2Record::Write {
            finished_at: Some(_),
            outcome: RxSessionV2WriteOutcome::LocallyAccepted,
            ..
        }
    ));
    let tail = open_growing_rx_session_v2_page(&path, saved.acknowledged as u64 - 32, 32).unwrap();
    assert!(tail.records.iter().any(|r| matches!(
        r,
        RxSessionV2Record::Write {
            finished_at: Some(_),
            outcome: RxSessionV2WriteOutcome::LocallyAccepted,
            ..
        }
    )));
    bg.finish_audit().unwrap();
    assert_eq!(b.writes.load(Ordering::SeqCst), 3);
    let audit = open_guarded_audit_v1(&b.path).unwrap();
    assert!(audit.closed.is_some() && audit.entries.len() <= 32);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn growing_trace_limit_or_explicit_close_keeps_required_control_audit() {
    use cansim_physical::recording_size::RecordingSizeStopReason;
    use cansim_recording_local::SegmentedPrefixRecovery;
    for limited in [false, true] {
        let mut b = setup();
        let (sink, path) = growing_trace(&b, limited);
        let recorder = RxSessionV2RecorderWorker::start_growing(256, sink).unwrap();
        let mut bg = Background::start_recorded(b.source.take().unwrap(), 2, recorder).unwrap();
        let h = bg.handle();
        if !limited {
            h.request_recording_close();
        }
        // Keep receiving past the OLD byte-history cap after trace admission
        // stops. Otherwise a hidden finite fallback could pass a short cycle.
        let initial = h.snapshot().unwrap().total_records;
        for batch in 0..34 {
            for _ in 0..32 {
                b.actions.send(Action::Bytes(vec![0; 256])).unwrap();
            }
            wait_state(&h, |s| {
                assert!(!s.closed, "optional trace stop closed source: {s:?}");
                s.total_records >= initial + (batch + 1) * 32
            });
        }
        audited_cycle(&h);
        h.request_capture_stop();
        wait_state(&h, |s| s.closed);
        bg.close().unwrap();
        assert!(bg.receipt().unwrap().stop_confirmed);
        if limited {
            let saved = bg.finish_recording().unwrap();
            assert!(!saved.finished && saved.first_failure.is_none());
            assert_eq!(
                saved.limit_reason,
                Some(RecordingSizeStopReason::TraceSizeLimit)
            );
        } else {
            assert!(bg.finish_recording().is_err());
            assert!(!bg.close_recording().unwrap().finished);
        }
        bg.finish_audit().unwrap();
        assert_eq!(b.writes.load(Ordering::SeqCst), 3);
        assert!(open_guarded_audit_v1(&b.path).unwrap().closed.is_some());
        assert_eq!(
            open_growing_rx_session_v2_page(&path, 0, 1)
                .unwrap()
                .recovery,
            SegmentedPrefixRecovery::Incomplete
        );
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[test]
fn growing_trace_drain_preserves_pending_intent_and_required_audit_failure_guard() {
    // A persisted traffic trace is not a substitute for required command audit.
    // Drain several read batches while Arm waits on its real audit ticket.
    let (entered, observed) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::channel();
    let mut b = setup_blocked(Some((entered, wait)));
    let (sink, path) = growing_trace(&b, false);
    let recorder = RxSessionV2RecorderWorker::start_growing(256, sink).unwrap();
    let mut bg = Background::start_recorded(b.source.take().unwrap(), 2, recorder).unwrap();
    let h = bg.handle();
    submit(&h, GuardedMotorSessionV2Action::Arm);
    observed.recv_timeout(Duration::from_secs(5)).unwrap();
    let before = h.snapshot().unwrap().total_records;
    for _ in 0..8 {
        b.actions.send(Action::Bytes(vec![0; 256])).unwrap();
    }
    wait_state(&h, |s| s.total_records >= before + 8);
    assert!(h.snapshot().unwrap().control.pending.is_some());
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    release.send(()).unwrap();
    wait_state(&h, |s| s.control.armed);
    // Arm is already dispatched; fail only the next intent. A still-queued
    // Arm observation must be preserved rather than consuming this injection.
    b.audit_fail.store(true, Ordering::SeqCst);
    submit(&h, GuardedMotorSessionV2Action::Target(725));
    wait_state(&h, |s| {
        s.control.audit_failure.is_some() && s.control.pending.is_none()
    });
    assert_eq!(b.writes.load(Ordering::SeqCst), 1);
    assert!(h.snapshot().unwrap().control.audit_gap);
    assert!(
        open_guarded_audit_v1(&b.path)
            .unwrap()
            .entries
            .iter()
            .any(|entry| matches!(
                entry,
                GuardedAuditEntryV1::GatewayEvidence {
                    intent: Some(0),
                    ..
                }
            )),
        "the earlier Arm evidence must survive the targeted failure"
    );
    bg.close().unwrap();
    assert!(bg.finish_recording().unwrap().finished);
    assert!(bg.finish_audit().is_err());
    let page = open_growing_rx_session_v2_page(&path, 0, 1).unwrap();
    assert_eq!(page.summary, Some(bg.receipt().unwrap().summary()));
    assert!(!page.summary.unwrap().stop_confirmed);
    std::fs::remove_dir_all(path).unwrap();
}

struct GrowingTraceSink {
    inner: GrowingRxSessionV2Recording,
    block: Option<(SyncSender<()>, Receiver<()>)>,
    fail: bool,
}
impl RxSessionV2RecordingSink for GrowingTraceSink {
    fn source(&self) -> Option<RxSessionV2ArchiveSource> {
        self.inner.source()
    }
    fn is_fresh(&self) -> bool {
        self.inner.is_fresh()
    }
    fn growing_producer(
        &self,
    ) -> Result<Option<cansim_recording_local::SegmentedRecordProducer>, String> {
        self.inner.growing_producer()
    }
    fn append(&mut self, r: &RxSessionV2Record) -> Result<(), String> {
        if let Some((entered, wait)) = self.block.take() {
            entered.send(()).unwrap();
            wait.recv_timeout(Duration::from_secs(30)).unwrap();
        }
        if self.fail {
            return Err("injected growing trace failure".into());
        }
        self.inner.append(r)
    }
    fn finish(&mut self, r: &RxSessionV2Receipt) -> Result<(), String> {
        self.inner.finish(r)
    }
    fn finish_growing(
        &mut self,
        r: cansim_recording_local::SegmentedTerminalCommitment,
    ) -> Result<(), String> {
        self.inner.finish_growing(r)
    }
}

#[test]
fn blocked_or_failed_growing_trace_releases_source_before_storage_join() {
    use cansim_recording_local::SegmentedPrefixRecovery;
    for (capacity, fail, panic) in [
        (256, false, false),
        (256, true, false),
        (16, false, false),
        (256, false, true),
    ] {
        let mut b = setup();
        let (inner, path) = growing_trace(&b, false);
        let (entered, observed) = mpsc::sync_channel(1);
        let (release, wait) = mpsc::sync_channel(1);
        let recorder = RxSessionV2RecorderWorker::start_growing(
            capacity,
            GrowingTraceSink {
                inner,
                block: Some((entered, wait)),
                fail,
            },
        )
        .unwrap();
        let mut bg = Background::start_recorded(b.source.take().unwrap(), 2, recorder).unwrap();
        let release = ReleaseTrace(release);
        let h = bg.handle();
        observed.recv_timeout(Duration::from_secs(5)).unwrap();
        if panic {
            b.actions.send(Action::Panic).unwrap();
            wait_state(&h, |s| s.closed && s.worker_failure.is_some());
            assert!(bg.close().is_err());
        } else {
            audited_cycle(&h);
            h.request_capture_stop();
            wait_state(&h, |s| s.closed);
            bg.close().unwrap();
        }
        assert!(b.closed.load(Ordering::SeqCst));
        assert!(
            b.registry
                .claim(
                    ConnectionReservationTarget::ExclusiveFallback,
                    "growing storage still blocked"
                )
                .is_ok()
        );
        bg.finish_audit().unwrap();
        assert!(!bg.recording_handle().unwrap().snapshot().unwrap().closed);
        drop(release);
        if capacity == 256 && !fail && !panic {
            assert!(bg.finish_recording().unwrap().finished);
        } else {
            assert!(bg.finish_recording().is_err());
            let _ = bg.close_recording();
            assert_ne!(
                open_growing_rx_session_v2_page(&path, 0, 1)
                    .unwrap()
                    .recovery,
                SegmentedPrefixRecovery::Finalized
            );
        }
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[test]
fn growing_guarded_source_fault_is_finalized_failed_but_clock_panic_stays_incomplete() {
    use cansim_recording_local::SegmentedPrefixRecovery;
    for clock_panic in [false, true] {
        let mut b = setup();
        let (sink, path) = growing_trace(&b, false);
        let recorder = RxSessionV2RecorderWorker::start_growing(256, sink).unwrap();
        let mut bg = Background::start_recorded(b.source.take().unwrap(), 2, recorder).unwrap();
        let h = bg.handle();
        if clock_panic {
            b.clock_panic.store(true, Ordering::SeqCst);
        } else {
            let (entered, observed) = mpsc::sync_channel(1);
            let (release, wait) = mpsc::channel();
            b.actions.send(Action::Block(entered, wait, true)).unwrap();
            observed.recv_timeout(Duration::from_secs(5)).unwrap();
            release.send(()).unwrap();
        }
        wait_state(&h, |s| s.closed);
        if clock_panic {
            assert!(bg.close().is_err());
            assert!(bg.finish_recording().is_err());
            bg.close_recording().unwrap();
        } else {
            bg.close().unwrap();
            assert!(bg.finish_recording().unwrap().finished);
            let source = bg.receipt().unwrap();
            assert_eq!(source.state, RxSessionV2State::Failed);
            assert!(source.first_fault.is_some() && !source.stop_confirmed);
        }
        assert!(b.closed.load(Ordering::SeqCst));
        let page = open_growing_rx_session_v2_page(&path, 0, 1).unwrap();
        assert_eq!(
            page.recovery,
            if clock_panic {
                SegmentedPrefixRecovery::Incomplete
            } else {
                SegmentedPrefixRecovery::Finalized
            }
        );
        if !clock_panic {
            assert_eq!(page.summary, Some(bg.receipt().unwrap().summary()));
        }
        assert_eq!(b.writes.load(Ordering::SeqCst), 0);
        std::fs::remove_dir_all(path).unwrap();
    }
}

struct TraceSink {
    inner: RxSessionV2Recording,
    block: Option<(SyncSender<()>, Receiver<()>)>,
    fail: bool,
}
impl RxSessionV2RecordingSink for TraceSink {
    fn source(&self) -> Option<RxSessionV2ArchiveSource> {
        Some(self.inner.source())
    }
    fn is_fresh(&self) -> bool {
        self.inner.is_fresh()
    }
    fn append(&mut self, record: &RxSessionV2Record) -> Result<(), String> {
        if let Some((entered, release)) = self.block.take() {
            entered.send(()).unwrap();
            release.recv_timeout(Duration::from_secs(30)).unwrap();
        }
        if self.fail {
            return Err("injected trace storage failure".into());
        }
        self.inner.append(record).map_err(|e| e.to_string())
    }
    fn finish(&mut self, receipt: &RxSessionV2Receipt) -> Result<(), String> {
        self.inner.finish(receipt).map_err(|e| e.to_string())
    }
}
struct ReleaseTrace(SyncSender<()>);
impl Drop for ReleaseTrace {
    fn drop(&mut self) {
        let _ = self.0.try_send(());
    }
}

#[test]
fn blocked_failed_or_overflowed_trace_never_gates_audited_control_or_source_join() {
    for (capacity, fail) in [(256, false), (256, true), (16, false)] {
        let mut b = setup();
        let owner = b.source.take().unwrap();
        let path = b.path.with_extension("csrs");
        let inner =
            RxSessionV2Recording::create(&path, owner.audit_status().unwrap().context.source)
                .unwrap();
        let (entered, observed) = mpsc::sync_channel(1);
        let (release, wait) = mpsc::sync_channel(1);
        let recorder = RxSessionV2RecorderWorker::start(
            capacity,
            TraceSink {
                inner,
                block: Some((entered, wait)),
                fail,
            },
        )
        .unwrap();
        let mut bg = Background::start_recorded(owner, 2, recorder).unwrap();
        let release = ReleaseTrace(release);
        let h = bg.handle();
        observed.recv_timeout(Duration::from_secs(5)).unwrap();
        submit(&h, GuardedMotorSessionV2Action::Arm);
        wait_state(&h, |s| s.control.armed);
        submit(&h, GuardedMotorSessionV2Action::Target(725));
        wait_state(&h, |s| {
            s.control
                .commands
                .iter()
                .any(|c| matches!(c.phase, GuardedCommandPhaseV2::TerminalObserved { .. }))
        });
        submit(&h, GuardedMotorSessionV2Action::Disarm);
        wait_state(&h, |s| s.control.disarm_confirmed);
        h.request_capture_stop();
        wait_state(&h, |s| s.closed);
        bg.close().unwrap();
        assert!(b.closed.load(Ordering::SeqCst));
        assert!(
            b.registry
                .claim(
                    ConnectionReservationTarget::ExclusiveFallback,
                    "source already joined"
                )
                .is_ok()
        );
        // Required audit can finish while optional trace storage remains blocked.
        bg.finish_audit().unwrap();
        assert_eq!(b.writes.load(Ordering::SeqCst), 3);
        let before = bg.recording_handle().unwrap().snapshot().unwrap();
        assert!(!before.closed);
        if capacity == 16 {
            assert!(before.first_failure.is_some());
        }
        drop(release);
        if capacity == 256 && !fail {
            assert!(bg.finish_recording().unwrap().finished);
            assert_eq!(
                open_rx_session_v2_archive(&path).unwrap().records,
                bg.receipt().unwrap().records
            );
        } else {
            assert!(bg.finish_recording().is_err());
            assert_ne!(
                open_rx_session_v2_archive(&path).unwrap().recovery,
                RxSessionV2ArchiveRecovery::Finalized
            );
        }
    }
}

#[test]
fn source_panic_keeps_trace_incomplete_and_joins_before_blocked_optional_storage() {
    let mut b = setup();
    let owner = b.source.take().unwrap();
    let path = b.path.with_extension("csrs");
    let inner =
        RxSessionV2Recording::create(&path, owner.audit_status().unwrap().context.source).unwrap();
    let (entered, observed) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    let recorder = RxSessionV2RecorderWorker::start(
        256,
        TraceSink {
            inner,
            block: Some((entered, wait)),
            fail: false,
        },
    )
    .unwrap();
    let mut bg = Background::start_recorded(owner, 2, recorder).unwrap();
    let release = ReleaseTrace(release);
    let h = bg.handle();
    observed.recv_timeout(Duration::from_secs(5)).unwrap();
    b.actions.send(Action::Panic).unwrap();
    wait_state(&h, |s| s.closed && s.worker_failure.is_some());
    assert!(bg.close().is_err());
    assert!(b.closed.load(Ordering::SeqCst));
    assert!(
        b.registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "panic joined"
            )
            .is_ok()
    );
    assert!(bg.finish_recording().is_err());
    drop(release);
    bg.close_recording().unwrap();
    assert_ne!(
        open_rx_session_v2_archive(path).unwrap().recovery,
        RxSessionV2ArchiveRecovery::Finalized
    );
}

#[test]
fn trace_attachment_rejects_unknown_used_closed_or_post_command_inputs() {
    for scenario in 0..5 {
        let mut b = setup();
        let mut owner = b.source.take().unwrap();
        let source = owner.audit_status().unwrap().context.source;
        let path = b.path.with_extension("csrs");
        let mut sink = RxSessionV2Recording::create(&path, source).unwrap();
        if scenario == 0 {
            sink.append(&owner.source_records()[0]).unwrap();
        }
        if scenario == 4 {
            sink.finish(&RxSessionV2Receipt {
                state: RxSessionV2State::Stopped,
                stop_confirmed: true,
                frames: 0,
                records: vec![],
                first_fault: None,
                omitted_records: 0,
                omitted_bytes: 0,
            })
            .unwrap();
        }
        if scenario == 3 {
            owner.request_arm().unwrap();
        }
        struct Unknown(RxSessionV2Recording);
        impl RxSessionV2RecordingSink for Unknown {
            fn append(&mut self, r: &RxSessionV2Record) -> Result<(), String> {
                self.0.append(r).map_err(|e| e.to_string())
            }
            fn finish(&mut self, r: &RxSessionV2Receipt) -> Result<(), String> {
                self.0.finish(r).map_err(|e| e.to_string())
            }
        }
        let mut recorder = if scenario == 1 {
            RxSessionV2RecorderWorker::start(256, Unknown(sink)).unwrap()
        } else {
            RxSessionV2RecorderWorker::start(256, sink).unwrap()
        };
        if scenario == 2 {
            recorder.close_submission().unwrap();
        }
        assert!(Background::start_recorded(owner, 2, recorder).is_err());
        assert!(b.closed.load(Ordering::SeqCst));
        assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    }
}

#[test]
fn rejected_attachment_closes_source_before_joining_blocked_trace_destructor() {
    let mut b = setup();
    let owner = b.source.take().unwrap();
    let path = b.path.with_extension("csrs");
    let inner =
        RxSessionV2Recording::create(path, owner.audit_status().unwrap().context.source).unwrap();
    let (entered, observed) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    let mut recorder = RxSessionV2RecorderWorker::start(
        256,
        TraceSink {
            inner,
            block: Some((entered, wait)),
            fail: false,
        },
    )
    .unwrap();
    recorder
        .submit(Arc::new(owner.source_records()[0].clone()))
        .unwrap();
    observed.recv_timeout(Duration::from_secs(5)).unwrap();
    let join = std::thread::spawn(move || Background::start_recorded(owner, 2, recorder).is_err());
    let release = ReleaseTrace(release);
    let until = std::time::Instant::now() + Duration::from_secs(5);
    while !b.closed.load(Ordering::SeqCst) && std::time::Instant::now() < until {
        std::thread::yield_now();
    }
    assert!(b.closed.load(Ordering::SeqCst));
    // Port Drop is before outer-lease release, not an acknowledgement of it.
    // Wait for reclaim while the deliberately blocked storage join cannot end.
    let released = loop {
        if let Ok(lease) = b.registry.claim(
            ConnectionReservationTarget::ExclusiveFallback,
            "rejected source closed",
        ) {
            break Some(lease);
        }
        if std::time::Instant::now() >= until {
            break None;
        }
        std::thread::yield_now();
    };
    assert!(released.is_some());
    assert!(!join.is_finished(), "blocked storage still owns its join");
    drop(release);
    assert!(join.join().unwrap());
}

#[test]
fn optional_close_requested_after_source_join_cannot_be_falsely_finalized() {
    let mut b = setup();
    let owner = b.source.take().unwrap();
    let (recorder, path) = trace_worker(&b, owner.audit_status().unwrap().context.source);
    let mut bg = Background::start_recorded(owner, 2, recorder).unwrap();
    let h = bg.handle();
    h.request_capture_stop();
    wait_state(&h, |s| s.closed);
    bg.close().unwrap();
    h.request_recording_close();
    assert!(bg.finish_recording().is_err());
    bg.close_recording().unwrap();
    assert_ne!(
        open_rx_session_v2_archive(path).unwrap().recovery,
        RxSessionV2ArchiveRecovery::Finalized
    );
}

#[test]
fn close_clock_panic_releases_source_even_while_background_object_survives() {
    let mut b = setup();
    let owner = b.source.take().unwrap();
    let (recorder, path) = trace_worker(&b, owner.audit_status().unwrap().context.source);
    let mut bg = Background::start_recorded(owner, 2, recorder).unwrap();
    let h = bg.handle();
    // Hold an intake operation, then make both the next poll and closure clock
    // callback panic. Catching that panic must not retain the port in the result.
    let (entered, observed) = mpsc::sync_channel(1);
    let (release, wait) = mpsc::sync_channel(1);
    b.actions.send(Action::Block(entered, wait, false)).unwrap();
    observed.recv_timeout(Duration::from_secs(5)).unwrap();
    b.clock_panic.store(true, Ordering::SeqCst);
    h.request_shutdown();
    release.send(()).unwrap();
    wait_state(&h, |s| s.closed);
    assert!(bg.close().is_err());
    assert!(b.closed.load(Ordering::SeqCst));
    assert!(
        b.registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "clock panic closed"
            )
            .is_ok()
    );
    assert!(bg.finish_recording().is_err());
    bg.close_recording().unwrap();
    assert_ne!(
        open_rx_session_v2_archive(path).unwrap().recovery,
        RxSessionV2ArchiveRecovery::Finalized
    );
}
