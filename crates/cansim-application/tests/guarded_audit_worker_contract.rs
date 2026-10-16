//! Real files with a controlled external disk seam. No physical adapter exists.
use cansim_application::*;
use cansim_physical::HostReceiptTimeUs;
use cansim_physical::gateway_session_payload_v2::CaptureIdentityV2;
use cansim_physical::gateway_tx_payload_v2::TxScopeV2;
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
};

fn context() -> GuardedAuditContextV1 {
    GuardedAuditContextV1 {
        run_id: [0x42; 16],
        source: RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        scope: TxScopeV2 {
            identity: CaptureIdentityV2 {
                boot: 7,
                capture_epoch: 1,
                nonce: [0x11; 16],
            },
            configuration: 11,
        },
    }
}
fn recording() -> (PathBuf, GuardedAuditRecordingV1) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "cansim-audit-worker-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&p).unwrap();
    let path = p.join("audit.csga");
    let sink = GuardedAuditRecordingV1::create(&path, context()).unwrap();
    (path, sink)
}
fn entry() -> GuardedAuditEntryV1 {
    GuardedAuditEntryV1::HostDecision {
        intent: None,
        at: HostReceiptTimeUs::new(1),
        reason: GuardedAuditReasonV1::SourceFault,
        detail: "original observation fault".into(),
    }
}
fn close() -> GuardedAuditCloseV1 {
    GuardedAuditCloseV1 {
        at: HostReceiptTimeUs::new(2),
        reason: GuardedAuditClosureV1::AuditFault,
    }
}
struct ReleaseOnDrop(Sender<()>);
impl Drop for ReleaseOnDrop {
    fn drop(&mut self) {
        let _ = self.0.send(());
    }
}
fn probe_blocked_status(handle: GuardedAuditWorkerHandleV1) {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(handle.snapshot());
    });
    // Watchdog only, not a protocol-time/performance assertion. A regression
    // must fail, not strand the suite while waiting on the blocked disk seam.
    assert!(
        rx.recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .is_ok()
    );
}
struct ControlledSink {
    sink: GuardedAuditRecordingV1,
    entered: Sender<()>,
    release: Option<Receiver<()>>,
    mode: u8,
    other: Option<GuardedAuditRecordingV1>,
}
impl GuardedAuditSinkV1 for ControlledSink {
    fn context(&self) -> GuardedAuditContextV1 {
        self.sink.context()
    }
    fn writer_id(&self) -> GuardedAuditWriterIdV1 {
        self.sink.writer_id()
    }
    fn is_fresh(&self) -> bool {
        self.sink.is_fresh()
    }
    fn append(&mut self, e: &GuardedAuditEntryV1) -> Result<GuardedAuditAckV1, String> {
        if let Some(rx) = self.release.take() {
            self.entered.send(()).unwrap();
            rx.recv().unwrap();
        }
        match self.mode {
            1 => Err("injected persistence uncertainty".into()),
            2 => panic!("injected external sink panic"),
            3 => self
                .other
                .as_mut()
                .unwrap()
                .append(e)
                .map_err(|e| e.to_string()),
            4 => {
                let mut wrong = e.clone();
                if let GuardedAuditEntryV1::HostDecision { detail, .. } = &mut wrong {
                    *detail = "different original entry".into();
                }
                self.sink.append(&wrong).map_err(|e| e.to_string())
            }
            5 => {
                self.sink.append(e).unwrap();
                self.sink.append(e).map_err(|e| e.to_string())
            }
            _ => self.sink.append(e).map_err(|e| e.to_string()),
        }
    }
    fn finish(&mut self, c: GuardedAuditCloseV1) -> Result<(), String> {
        self.sink.finish(c).map_err(|e| e.to_string())
    }
}
fn controlled(mode: u8) -> (PathBuf, ControlledSink, Receiver<()>, Sender<()>) {
    let (p, sink) = recording();
    let (entered, rx) = mpsc::channel();
    let (tx, release) = mpsc::channel();
    let other = if mode == 3 { Some(recording().1) } else { None };
    (
        p,
        ControlledSink {
            sink,
            entered,
            release: Some(release),
            mode,
            other,
        },
        rx,
        tx,
    )
}

#[test]
fn queue_admission_is_not_ack_and_blocked_disk_does_not_hold_status_lock() {
    let (p, sink, entered, release) = controlled(0);
    let mut w = GuardedAuditWorkerV1::start(2, sink).unwrap();
    let _release_on_failure = ReleaseOnDrop(release.clone());
    let h = w.handle();
    let first = w.submit(&entry()).unwrap();
    entered
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    probe_blocked_status(h.clone());
    assert_eq!(first.record(), &entry());
    assert!(h.acknowledgement(&first).unwrap().is_none());
    assert_eq!(h.snapshot().unwrap().acknowledged, 0);
    let second = w.submit(&entry()).unwrap();
    assert_eq!(h.snapshot().unwrap().submitted, 2);
    release.send(()).unwrap();
    let done = w.finish(close()).unwrap();
    assert!(done.finished && done.closed && !done.accepting);
    assert_eq!(done.acknowledged, 2);
    assert_eq!(h.acknowledgement(&first).unwrap().unwrap().entry(), 0);
    assert_eq!(h.acknowledgement(&second).unwrap().unwrap().entry(), 1);
    assert_eq!(
        open_guarded_audit_v1(p).unwrap().entries,
        vec![entry(), entry()]
    );
}
#[test]
fn foreign_worker_ticket_cannot_be_satisfied_by_an_equal_run_and_counter() {
    let (_, a) = recording();
    let (_, b) = recording();
    let mut a = GuardedAuditWorkerV1::start(1, a).unwrap();
    let mut b = GuardedAuditWorkerV1::start(1, b).unwrap();
    let ticket = a.submit(&entry()).unwrap();
    b.submit(&entry()).unwrap();
    a.finish(close()).unwrap();
    b.finish(close()).unwrap();
    assert!(b.handle().acknowledgement(&ticket).is_err());
    assert!(a.handle().acknowledgement(&ticket).unwrap().is_some());
}
#[test]
fn overflow_latches_but_an_inflight_real_ack_stays_historical() {
    let (p, sink, entered, release) = controlled(0);
    let mut w = GuardedAuditWorkerV1::start(1, sink).unwrap();
    let _release_on_failure = ReleaseOnDrop(release.clone());
    let h = w.handle();
    let first = w.submit(&entry()).unwrap();
    entered
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    let queued = w.submit(&entry()).unwrap();
    assert!(w.submit(&entry()).is_err());
    let fault = h.snapshot().unwrap().first_failure;
    assert!(fault.is_some());
    release.send(()).unwrap();
    assert!(w.finish(close()).is_err());
    let s = h.snapshot().unwrap();
    assert_eq!(s.first_failure, fault);
    assert_eq!(s.acknowledged, 1);
    assert!(h.acknowledgement(&first).unwrap().is_some());
    assert!(h.acknowledgement(&queued).unwrap().is_none());
    assert!(!s.accepting && s.closed && !s.finished);
    assert_eq!(
        open_guarded_audit_v1(p).unwrap().recovery,
        GuardedAuditRecoveryV1::Incomplete
    );
}
#[test]
fn error_panic_and_wrong_file_ack_never_publish_persistence_success() {
    for mode in [1, 2, 3, 4, 5] {
        let (_, sink, entered, release) = controlled(mode);
        let mut w = GuardedAuditWorkerV1::start(1, sink).unwrap();
        let _release_on_failure = ReleaseOnDrop(release.clone());
        let h = w.handle();
        let ticket = w.submit(&entry()).unwrap();
        entered
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        release.send(()).unwrap();
        assert!(w.finish(close()).is_err());
        assert!(h.acknowledgement(&ticket).unwrap().is_none());
        let s = h.snapshot().unwrap();
        assert_eq!(s.acknowledged, 0);
        assert!(s.first_failure.is_some() && s.closed && !s.finished);
        assert!(w.submit(&entry()).is_err());
    }
}
#[test]
fn close_and_drop_do_not_invent_finish_and_reused_sinks_are_refused() {
    let (p, sink) = recording();
    let mut w = GuardedAuditWorkerV1::start(1, sink).unwrap();
    w.submit(&entry()).unwrap();
    w.close().unwrap();
    assert_eq!(
        open_guarded_audit_v1(p).unwrap().recovery,
        GuardedAuditRecoveryV1::Incomplete
    );
    let (p, sink) = recording();
    let mut w = GuardedAuditWorkerV1::start(1, sink).unwrap();
    w.submit(&entry()).unwrap();
    drop(w);
    assert_eq!(open_guarded_audit_v1(p).unwrap().entries.len(), 1);
    let (_, mut sink) = recording();
    sink.append(&entry()).unwrap();
    assert!(GuardedAuditWorkerV1::start(1, sink).is_err());
    let (_, mut sink) = recording();
    sink.finish(close()).unwrap();
    assert!(GuardedAuditWorkerV1::start(1, sink).is_err());
    for cap in [0, 65] {
        assert!(GuardedAuditWorkerV1::start(cap, recording().1).is_err());
    }
}
#[test]
fn bounded_copies_do_not_retain_arbitrary_caller_spare_capacity() {
    let (_, sink, entered, release) = controlled(0);
    let mut w = GuardedAuditWorkerV1::start(1, sink).unwrap();
    let _release_on_failure = ReleaseOnDrop(release.clone());
    let mut detail = String::with_capacity(1024 * 1024);
    detail.push_str("small");
    let record = GuardedAuditEntryV1::HostDecision {
        intent: None,
        at: HostReceiptTimeUs::new(1),
        reason: GuardedAuditReasonV1::Canceled,
        detail,
    };
    let t = w.submit(&record).unwrap();
    entered
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    let GuardedAuditEntryV1::HostDecision { detail, .. } = t.record() else {
        panic!()
    };
    assert!(detail.capacity() < 1024);
    let invalid = GuardedAuditEntryV1::HostDecision {
        intent: None,
        at: HostReceiptTimeUs::new(1),
        reason: GuardedAuditReasonV1::Canceled,
        detail: "x".repeat(257),
    };
    assert!(w.submit(&invalid).is_err());
    release.send(()).unwrap();
    assert!(w.close().is_err());
}
