use cansim_application::*;
use cansim_physical::recording_size::*;
use cansim_recording_local::SegmentedPrefixRecovery;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
#[path = "support/growing_rx_port.rs"]
mod peer;
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static N: AtomicU64 = AtomicU64::new(0);
        for _ in 0..128 {
            let p = std::env::temp_dir().join(format!(
                "growing-rx-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&p) {
                Ok(()) => return Self(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(e) => panic!("{e}"),
            }
        }
        panic!("temp capacity exhausted")
    }
    fn run(&self) -> PathBuf {
        self.0.join("run")
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn sink(f: &Temp, stop: bool) -> GrowingRxSessionV2Recording {
    GrowingRxSessionV2Recording::create(
        f.run(),
        [7; 16],
        RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        RecordingSizePolicy::new(
            if stop { 1024 } else { 32768 },
            10_000_000,
            if stop {
                TraceLimitBehavior::StopRecording
            } else {
                TraceLimitBehavior::ContinueLinkedTrace
            },
        )
        .unwrap(),
    )
    .unwrap()
}
fn wait(handle: &RxSessionV2LiveHandle, frames: u64) {
    let end = Instant::now() + Duration::from_secs(90);
    loop {
        let s = handle.snapshot().unwrap();
        if s.frames >= frames || s.closed {
            return;
        }
        assert!(Instant::now() < end, "source stalled: {s:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}
#[test]
fn real_owner_worker_disk_reopens_beyond_old_cap_without_whole_history() {
    let f = Temp::new();
    let recorder = RxSessionV2RecorderWorker::start_growing(64, sink(&f, false)).unwrap();
    let storage = recorder.handle();
    let peer = peer::Port::new(4500, false, storage.clone());
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let mut owner = BackgroundRxSessionV2Owner::start_growing_recorded(
        &registry,
        ConnectionReservationTarget::ExclusiveFallback,
        peer::settings(),
        recorder,
        || Ok(peer),
        peer::clock(),
    )
    .unwrap();
    wait(&owner.handle(), 4500);
    let source = owner.stop().unwrap().unwrap();
    assert_eq!(source.frames, 4500);
    assert!(source.stop_confirmed);
    assert!(source.first_fault.is_none());
    assert!(owner.receipt().unwrap().records.is_empty());
    assert_eq!(owner.handle().snapshot().unwrap().retained_records, 2);
    let saved = owner.finish_recording().unwrap();
    assert!(saved.finished);
    assert_eq!(saved.acknowledged, 9009);
    assert_eq!(saved.acknowledged, saved.submitted);
    let page = open_growing_rx_session_v2_page(f.run(), 8200, 16).unwrap();
    assert_eq!(page.records.len(), 16);
    assert_eq!(page.verified_records, saved.acknowledged as u64);
    assert!(page.verified_bytes > 262144);
    assert_eq!(page.recovery, SegmentedPrefixRecovery::Finalized);
    assert_eq!(page.summary, Some(source));
    let first = open_growing_rx_session_v2_page(f.run(), 0, 1).unwrap();
    assert!(
        matches!(
            &first.records[0],
            RxSessionV2Record::Write {
                finished_at: Some(_),
                outcome: RxSessionV2WriteOutcome::LocallyAccepted,
                ..
            }
        ),
        "pending write must settle before original-record publication"
    );
    assert!(
        registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "after source close"
            )
            .is_ok()
    );
}
#[test]
fn source_failure_remains_failed_and_trace_limit_does_not_stop_source() {
    for limited in [false, true] {
        let f = Temp::new();
        let recorder = RxSessionV2RecorderWorker::start_growing(64, sink(&f, limited)).unwrap();
        let storage = recorder.handle();
        let peer = peer::Port::new(30, !limited, storage.clone());
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let mut owner = BackgroundRxSessionV2Owner::start_growing_recorded(
            &registry,
            ConnectionReservationTarget::ExclusiveFallback,
            peer::settings(),
            recorder,
            || Ok(peer),
            peer::clock(),
        )
        .unwrap();
        wait(&owner.handle(), if limited { 30 } else { u64::MAX });
        let source = if limited { owner.stop() } else { owner.close() }
            .unwrap()
            .unwrap();
        let saved = owner.finish_recording().unwrap();
        let page = open_growing_rx_session_v2_page(f.run(), 0, 1).unwrap();
        if limited {
            assert!(source.stop_confirmed);
            assert_eq!(source.frames, 30);
            assert!(!saved.finished);
            assert_eq!(
                saved.limit_reason,
                Some(RecordingSizeStopReason::TraceSizeLimit)
            );
            assert!(saved.first_failure.is_none());
            assert_eq!(page.recovery, SegmentedPrefixRecovery::Incomplete);
        } else {
            assert_eq!(source.state, RxSessionV2State::Failed);
            assert!(!source.stop_confirmed);
            assert!(saved.finished);
            assert_eq!(page.summary, Some(source));
        }
    }
}

#[test]
fn blocked_storage_and_queue_overflow_do_not_delay_source_close() {
    use cansim_recording_local::{SegmentedRecordProducer, SegmentedTerminalCommitment};
    use std::sync::mpsc;
    struct Blocked {
        inner: GrowingRxSessionV2Recording,
        entered: mpsc::SyncSender<()>,
        release: mpsc::Receiver<()>,
    }
    impl RxSessionV2RecordingSink for Blocked {
        fn source(&self) -> Option<RxSessionV2ArchiveSource> {
            self.inner.source()
        }
        fn is_fresh(&self) -> bool {
            self.inner.is_fresh()
        }
        fn growing_producer(&self) -> Result<Option<SegmentedRecordProducer>, String> {
            self.inner.growing_producer()
        }
        fn append(&mut self, r: &RxSessionV2Record) -> Result<(), String> {
            let _ = self.entered.try_send(());
            self.release
                .recv_timeout(Duration::from_secs(10))
                .map_err(|e| e.to_string())?;
            self.inner.append(r)
        }
        fn finish(&mut self, r: &RxSessionV2Receipt) -> Result<(), String> {
            self.inner.finish(r)
        }
        fn finish_growing(&mut self, r: SegmentedTerminalCommitment) -> Result<(), String> {
            self.inner.finish_growing(r)
        }
    }
    let f = Temp::new();
    let (entered, seen) = mpsc::sync_channel(1);
    let (release, wait_release) = mpsc::sync_channel(1);
    let recorder = RxSessionV2RecorderWorker::start_growing(
        1,
        Blocked {
            inner: sink(&f, false),
            entered,
            release: wait_release,
        },
    )
    .unwrap();
    let storage = recorder.handle();
    struct AfterWriterEntered {
        inner: peer::Port,
        entered: Option<mpsc::Receiver<()>>,
        first_read: bool,
    }
    impl RxSessionV2Port for AfterWriterEntered {
        fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
            self.inner.write_frame(bytes)
        }
        fn read(&mut self, out: &mut [u8]) -> Result<usize, String> {
            // Discover is sent and read inside the same poll. Return idle once
            // so that poll publishes ONLY its settled Write. On the next poll,
            // wait for sink entry before the read batch can overflow capacity1.
            // The real peer retains its discovery reply across this idle read.
            if self.first_read {
                self.first_read = false;
                return Ok(0);
            }
            if let Some(entered) = self.entered.take() {
                entered
                    .recv_timeout(Duration::from_secs(5))
                    .map_err(|e| e.to_string())?;
            }
            self.inner.read(out)
        }
    }
    let port = AfterWriterEntered {
        inner: peer::Port::new(20, false, storage.clone()),
        entered: Some(seen),
        first_read: true,
    };
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let mut owner = BackgroundRxSessionV2Owner::start_growing_recorded(
        &registry,
        ConnectionReservationTarget::ExclusiveFallback,
        peer::settings(),
        recorder,
        || Ok(port),
        peer::clock(),
    )
    .unwrap();
    wait(&owner.handle(), 20);
    let source = owner.stop().unwrap().unwrap();
    assert!(source.stop_confirmed);
    assert!(source.first_fault.is_none());
    assert_eq!(source.omitted_records, 0);
    assert!(storage.snapshot().unwrap().first_failure.is_some());
    assert!(
        !storage.snapshot().unwrap().closed,
        "writer still blocked until source joins"
    );
    assert!(
        registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "source released before disk"
            )
            .is_ok()
    );
    release.send(()).unwrap();
    assert!(owner.finish_recording().is_err());
    assert_ne!(
        open_growing_rx_session_v2_page(f.run(), 0, 1)
            .unwrap()
            .recovery,
        SegmentedPrefixRecovery::Finalized
    );
}

#[test]
fn open_failure_and_panic_have_no_sealable_source_commitment() {
    for panic_clock in [false, true] {
        let f = Temp::new();
        let recorder = RxSessionV2RecorderWorker::start_growing(64, sink(&f, false)).unwrap();
        let port = peer::Port::new(30, false, recorder.handle());
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let mut ticks = 0;
        let mut owner = BackgroundRxSessionV2Owner::start_growing_recorded(
            &registry,
            ConnectionReservationTarget::ExclusiveFallback,
            peer::settings(),
            recorder,
            move || {
                if panic_clock {
                    Ok(port)
                } else {
                    Err("factory unavailable".into())
                }
            },
            move || {
                ticks += 1;
                if ticks == 20 {
                    panic!("synthetic clock panic");
                }
                ticks * 100
            },
        )
        .unwrap();
        wait(&owner.handle(), u64::MAX);
        assert!(owner.close().is_err());
        assert!(owner.receipt().is_none());
        assert!(owner.finish_recording().is_err());
        owner.close_recording().unwrap();
        assert_ne!(
            open_growing_rx_session_v2_page(f.run(), 0, 1)
                .unwrap()
                .recovery,
            SegmentedPrefixRecovery::Finalized
        );
    }
}
