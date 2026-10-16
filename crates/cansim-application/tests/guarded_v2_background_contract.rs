//! Real command owner/storage and C-produced peer replies, external I/O only.
use cansim_application::*;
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
}
impl RxSessionV2Port for Port {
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
}
struct Sink {
    inner: GuardedAuditRecordingV1,
    block: Option<(SyncSender<()>, Receiver<()>)>,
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
    let port = Port {
        ready: VecDeque::new(),
        writes: writes.clone(),
        closed: closed.clone(),
        actions: input,
        idle,
        path: path.clone(),
    };
    let mut rx = RxSessionV2Owner::open_guarded_observer(
        &registry,
        [0x11; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(port),
        Box::new(|| 1000_u64) as Clock,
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
    let worker = GuardedAuditWorkerV1::start(32, Sink { inner: sink, block }).unwrap();
    let source = GuardedMotorSessionV2Owner::attach(rx, worker).unwrap();
    Bench {
        source: Some(source),
        actions,
        idle: observed,
        writes,
        closed,
        registry,
        path,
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
    let selected = handle.snapshot().unwrap().selection.unwrap();
    handle
        .submit(selected, command)
        .unwrap()
        .recv_timeout(Duration::from_secs(5))
        .unwrap()
        .unwrap();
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
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    let p = h.page(None, 2).unwrap();
    assert!(p.omitted_before_page > 0);
    assert_eq!(h.page(Some(p.next), 2).unwrap().records.len(), 0);
    h.request_shutdown();
    release.send(()).unwrap();
    bg.close().unwrap();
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
