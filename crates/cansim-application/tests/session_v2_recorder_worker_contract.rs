use cansim_application::*;
use cansim_physical::HostReceiptTimeUs;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

fn record(n: u8) -> RxSessionV2Record {
    RxSessionV2Record::Read {
        at: HostReceiptTimeUs::new(u64::from(n)),
        bytes: vec![n],
    }
}
fn receipt(records: Vec<RxSessionV2Record>) -> RxSessionV2Receipt {
    RxSessionV2Receipt {
        state: RxSessionV2State::Capturing,
        stop_confirmed: false,
        frames: 0,
        records,
        first_fault: None,
        omitted_records: 0,
        omitted_bytes: 0,
    }
}
struct Sink {
    seen: Arc<Mutex<Vec<RxSessionV2Record>>>,
    entered: mpsc::SyncSender<()>,
    release: mpsc::Receiver<()>,
    fail: bool,
    panic: bool,
    finishes: Arc<Mutex<usize>>,
}
impl RxSessionV2RecordingSink for Sink {
    fn append(&mut self, r: &RxSessionV2Record) -> Result<(), String> {
        if let RxSessionV2Record::Read { bytes, .. } = r {
            assert!(bytes.capacity() <= 4096, "spare source allocation retained");
        }
        if self.seen.lock().unwrap().is_empty() {
            self.entered.send(()).unwrap();
            self.release.recv_timeout(Duration::from_secs(5)).unwrap();
        }
        assert!(!self.panic, "synthetic sink panic");
        if self.fail {
            return Err("disk full".into());
        }
        self.seen.lock().unwrap().push(r.clone());
        Ok(())
    }
    fn finish(&mut self, r: &RxSessionV2Receipt) -> Result<(), String> {
        assert_eq!(*self.seen.lock().unwrap(), r.records);
        *self.finishes.lock().unwrap() += 1;
        Ok(())
    }
}
fn sink(fail: bool, panic: bool) -> (Sink, mpsc::Receiver<()>, mpsc::SyncSender<()>) {
    let (entered, wait) = mpsc::sync_channel(1);
    let (release, rx) = mpsc::sync_channel(1);
    (
        Sink {
            seen: Arc::default(),
            entered,
            release: rx,
            fail,
            panic,
            finishes: Arc::default(),
        },
        wait,
        release,
    )
}

#[test]
fn blocked_storage_does_not_block_submit_or_status_and_finish_drains_fifo() {
    let (sink, entered, release) = sink(false, false);
    let seen = sink.seen.clone();
    let finishes = sink.finishes.clone();
    let mut owner = RxSessionV2RecorderWorker::start(2, sink).unwrap();
    let status = owner.handle();
    owner.submit(Arc::new(record(1))).unwrap();
    entered.recv_timeout(Duration::from_secs(3)).unwrap();
    owner.submit(Arc::new(record(2))).unwrap();
    assert_eq!(status.snapshot().unwrap().submitted, 2);
    assert_eq!(status.snapshot().unwrap().acknowledged, 0);
    release.send(()).unwrap();
    let s = owner.finish(receipt(vec![record(1), record(2)])).unwrap();
    assert!(s.finished && s.closed && !s.accepting);
    assert_eq!(s.acknowledged, 2);
    assert_eq!(*seen.lock().unwrap(), vec![record(1), record(2)]);
    assert_eq!(*finishes.lock().unwrap(), 1);
    assert!(owner.submit(Arc::new(record(3))).is_err());
    assert_eq!(owner.close().unwrap(), s);
}

#[test]
fn queue_overflow_latches_without_retry_or_finalization() {
    let (sink, entered, release) = sink(false, false);
    let finishes = sink.finishes.clone();
    let mut owner = RxSessionV2RecorderWorker::start(1, sink).unwrap();
    owner.submit(Arc::new(record(1))).unwrap();
    entered.recv_timeout(Duration::from_secs(3)).unwrap();
    owner.submit(Arc::new(record(2))).unwrap();
    assert!(owner.submit(Arc::new(record(3))).is_err());
    let failure = owner.handle().snapshot().unwrap().first_failure.unwrap();
    assert!(owner.submit(Arc::new(record(4))).is_err());
    release.send(()).unwrap();
    assert!(owner.finish(receipt(vec![record(1), record(2)])).is_err());
    let s = owner.handle().snapshot().unwrap();
    assert_eq!(s.submitted, 2);
    assert_eq!(s.acknowledged, 1);
    assert_eq!(s.first_failure.as_deref(), Some(failure.as_str()));
    assert!(!s.finished);
    assert_eq!(*finishes.lock().unwrap(), 0);
}

#[test]
fn failed_or_panicked_sink_retains_first_failure_and_never_finishes() {
    for panic in [false, true] {
        let (sink, entered, release) = sink(!panic, panic);
        let finishes = sink.finishes.clone();
        let mut owner = RxSessionV2RecorderWorker::start(2, sink).unwrap();
        owner.submit(Arc::new(record(1))).unwrap();
        entered.recv_timeout(Duration::from_secs(3)).unwrap();
        owner.submit(Arc::new(record(2))).unwrap();
        release.send(()).unwrap();
        assert!(owner.finish(receipt(vec![record(1), record(2)])).is_err());
        let s = owner.handle().snapshot().unwrap();
        assert!(s.closed && !s.finished && s.first_failure.is_some());
        assert_eq!(s.acknowledged, 0);
        assert_eq!(*finishes.lock().unwrap(), 0);
    }
}

#[test]
fn close_without_receipt_is_incomplete_and_invalid_capacity_is_refused() {
    let (sink, _, _) = sink(false, false);
    assert!(RxSessionV2RecorderWorker::start(0, sink).is_err());
    let (sink, _, _) = self::sink(false, false);
    let mut owner = RxSessionV2RecorderWorker::start(1, sink).unwrap();
    let s = owner.close().unwrap();
    assert!(s.closed && !s.finished && s.first_failure.is_none());
    assert!(owner.finish(receipt(vec![])).is_err());
}

#[test]
fn oversized_record_is_refused_before_queue_admission() {
    let (sink, _, _) = sink(false, false);
    let mut owner = RxSessionV2RecorderWorker::start(1, sink).unwrap();
    let r = RxSessionV2Record::Read {
        at: HostReceiptTimeUs::new(0),
        bytes: vec![0; 4097],
    };
    assert!(owner.submit(Arc::new(r)).is_err());
    assert!(owner.close().is_err());
    assert_eq!(owner.handle().snapshot().unwrap().submitted, 0);
}

fn artifact(label: &str) -> std::path::PathBuf {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "cansim-v2-worker-{label}-{}-{unique}.csrs",
        std::process::id()
    ))
}
fn source() -> RxSessionV2ArchiveSource {
    RxSessionV2ArchiveSource {
        origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
        adapter: 1,
        channel: 0,
    }
}
#[test]
fn real_stream_reopens_exact_order_and_rejects_wrong_finish_prefix() {
    for wrong in [false, true] {
        let path = artifact(if wrong { "wrong" } else { "matching" });
        let sink = RxSessionV2Recording::create(&path, source()).unwrap();
        let mut owner = RxSessionV2RecorderWorker::start(2, sink).unwrap();
        owner.submit(Arc::new(record(1))).unwrap();
        owner.submit(Arc::new(record(2))).unwrap();
        let r = receipt(vec![record(1), record(if wrong { 3 } else { 2 })]);
        assert_eq!(owner.finish(r).is_ok(), !wrong);
        let history = open_rx_session_v2_archive(&path).unwrap();
        assert_eq!(history.records, vec![record(1), record(2)]);
        if wrong {
            assert_eq!(history.recovery, RxSessionV2ArchiveRecovery::Incomplete);
            assert!(history.summary.is_none());
        } else {
            assert_eq!(history.recovery, RxSessionV2ArchiveRecovery::Finalized);
            assert!(!history.summary.unwrap().stop_confirmed);
        }
    }
}
#[test]
fn drop_retains_recoverable_real_prefix_without_finalizing() {
    let path = artifact("drop");
    let sink = RxSessionV2Recording::create(&path, source()).unwrap();
    let mut owner = RxSessionV2RecorderWorker::start(2, sink).unwrap();
    let handle = owner.handle();
    owner.submit(Arc::new(record(1))).unwrap();
    drop(owner);
    let s = handle.snapshot().unwrap();
    assert!(s.closed && !s.finished);
    assert_eq!(s.acknowledged, 1);
    let history = open_rx_session_v2_archive(&path).unwrap();
    assert_eq!(history.recovery, RxSessionV2ArchiveRecovery::Incomplete);
    assert_eq!(history.records, vec![record(1)]);
}

#[test]
fn queue_does_not_retain_spare_source_allocation_or_original_arc() {
    let (sink, entered, release) = sink(false, false);
    let mut owner = RxSessionV2RecorderWorker::start(2, sink).unwrap();
    let mut bytes = Vec::with_capacity(65536);
    bytes.push(1);
    let r = Arc::new(RxSessionV2Record::Read {
        at: HostReceiptTimeUs::new(1),
        bytes,
    });
    let weak = Arc::downgrade(&r);
    owner.submit(r).unwrap();
    entered.recv_timeout(Duration::from_secs(3)).unwrap();
    assert!(
        weak.upgrade().is_none(),
        "queue held caller's excess allocation"
    );
    release.send(()).unwrap();
    owner.finish(receipt(vec![record(1)])).unwrap();
}
