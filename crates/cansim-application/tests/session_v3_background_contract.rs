use cansim_application::*;
use cansim_physical::gateway_capabilities_v3::GatewayCapabilitiesV3;
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
fn config() -> RxSessionV3Config {
    RxSessionV3Config::new(
        [0x11; 16],
        GatewayCapabilitiesV3 {
            nominal_bitrate_bps: 500000,
            supports_classic_can: true,
            supports_can_fd: true,
            data_bitrate_bps: Some(2000000),
        },
        0,
        1_500_000,
        8192,
        262144,
    )
    .unwrap()
}
fn until(mut f: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(3);
    while !f() {
        assert!(Instant::now() < end, "worker deadline");
        thread::sleep(Duration::from_millis(1));
    }
}
fn fixture(name: &str) -> Vec<u8> {
    let hex = include_str!("../../../hil/fixtures/c5-wire3-sdk-receive.hex")
        .lines()
        .find_map(|l| {
            let (k, v) = l.split_once(' ')?;
            (k == name).then_some(v)
        })
        .unwrap();
    hex.as_bytes()
        .chunks_exact(2)
        .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
        .collect()
}
#[derive(Default)]
struct Io {
    reads: VecDeque<u8>,
    writes: Vec<Vec<u8>>,
    failed: bool,
    read_calls: usize,
}
struct Port {
    io: Arc<Mutex<Io>>,
    drops: Arc<AtomicUsize>,
}
impl Drop for Port {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}
impl RxSessionV3Port for Port {
    fn write_frame(&mut self, b: &[u8]) -> Result<(), String> {
        let mut io = self.io.lock().unwrap();
        io.writes.push(b.to_vec());
        let response = match io.writes.len() {
            1 => fixture("sdk_report"),
            2 => fixture("sdk_ready"),
            3 => [
                fixture("sdk_frame0"),
                fixture("sdk_frame1"),
                fixture("sdk_stopped"),
            ]
            .concat(),
            _ => panic!("unexpected retry"),
        };
        io.reads.extend(response);
        Ok(())
    }
    fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        let mut io = self.io.lock().unwrap();
        io.read_calls += 1;
        if io.failed {
            return Err("synthetic EOF".into());
        }
        let n = b.len().min(io.reads.len());
        for v in &mut b[..n] {
            *v = io.reads.pop_front().unwrap();
        }
        Ok(n)
    }
}
fn start(
    reg: &ConnectionReservationRegistry,
    io: Arc<Mutex<Io>>,
    drops: Arc<AtomicUsize>,
) -> BackgroundRxSessionV3Owner {
    BackgroundRxSessionV3Owner::start(
        reg,
        config(),
        Duration::from_secs(10),
        move || Ok(Port { io, drops }),
        || 10,
    )
    .unwrap()
}
#[test]
fn returns_before_open_and_early_stop_does_not_activate() {
    let reg = ConnectionReservationRegistry::new(1).unwrap();
    let (tx, rx) = mpsc::channel();
    let (entered_tx, entered_rx) = mpsc::channel();
    let io = Arc::new(Mutex::new(Io::default()));
    let drops = Arc::new(AtomicUsize::new(0));
    let i = io.clone();
    let d = drops.clone();
    let mut owner = BackgroundRxSessionV3Owner::start(
        &reg,
        config(),
        Duration::from_secs(10),
        move || {
            entered_tx.send(()).unwrap();
            rx.recv().unwrap();
            Ok(Port { io: i, drops: d })
        },
        || 10,
    )
    .unwrap();
    entered_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    assert!(
        reg.claim(ConnectionReservationTarget::ExclusiveFallback, "conflict")
            .is_err()
    );
    assert!(owner.collect().unwrap().is_none());
    owner.handle().request_stop();
    tx.send(()).unwrap();
    until(|| owner.handle().snapshot().unwrap().closed);
    let closed = loop {
        if let Some(c) = owner.collect().unwrap() {
            break c;
        }
        thread::yield_now();
    };
    assert!(!closed.receipt.unwrap().stop_confirmed);
    assert!(io.lock().unwrap().writes.is_empty());
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(
        reg.claim(ConnectionReservationTarget::ExclusiveFallback, "released")
            .is_ok()
    );
}
#[test]
fn drop_is_nonblocking_and_retains_inflight_opener_lease() {
    let reg = ConnectionReservationRegistry::new(1).unwrap();
    let (tx, rx) = mpsc::channel();
    let (entered_tx, entered_rx) = mpsc::channel();
    let drops = Arc::new(AtomicUsize::new(0));
    let d = drops.clone();
    let owner = BackgroundRxSessionV3Owner::start(
        &reg,
        config(),
        Duration::from_secs(10),
        move || {
            entered_tx.send(()).unwrap();
            rx.recv().unwrap();
            Ok(Port {
                io: Arc::new(Mutex::new(Io::default())),
                drops: d,
            })
        },
        || 10,
    )
    .unwrap();
    entered_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    drop(owner);
    assert!(
        reg.claim(ConnectionReservationTarget::ExclusiveFallback, "conflict")
            .is_err()
    );
    tx.send(()).unwrap();
    until(|| drops.load(Ordering::SeqCst) == 1);
    until(|| {
        reg.claim(ConnectionReservationTarget::ExclusiveFallback, "released")
            .is_ok()
    });
}
#[test]
fn actual_sdk_bytes_stop_archive_and_cursors_share_one_truth() {
    let reg = ConnectionReservationRegistry::new(1).unwrap();
    let io = Arc::new(Mutex::new(Io::default()));
    let mut owner = start(&reg, io.clone(), Arc::new(AtomicUsize::new(0)));
    let handle = owner.handle();
    until(|| handle.snapshot().unwrap().phase == Some(RxSessionV3State::Capturing));
    let first = handle.page(None, 2).unwrap();
    assert_eq!(first.records.len(), 2);
    handle.request_stop();
    until(|| handle.snapshot().unwrap().closed);
    let closed = loop {
        if let Some(c) = owner.collect().unwrap() {
            break c;
        }
        thread::yield_now();
    };
    let receipt = closed.receipt.unwrap();
    assert!(receipt.stop_confirmed);
    assert_eq!(receipt.frames, 2);
    assert_eq!(io.lock().unwrap().writes.len(), 3);
    let second = handle.page(Some(first.next), 256).unwrap();
    assert_eq!(
        first.records.len() + second.records.len(),
        receipt.records.len()
    );
    assert!(
        handle
            .page(
                Some(RxSessionV3LiveCursor {
                    session: first.next.session + 1,
                    next: 0
                }),
                1
            )
            .is_err()
    );
    assert!(
        handle
            .page(
                Some(RxSessionV3LiveCursor {
                    session: first.next.session,
                    next: 9999
                }),
                1
            )
            .is_err()
    );
    assert!(handle.page(None, 257).is_err());
    let path = std::env::temp_dir().join(format!("cansim-v3-background-{}", std::process::id()));
    let source = cansim_physical::session_v3_recording::RxSessionV3ArchiveSource {
        origin: cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin::SyntheticCFixture,
        adapter: 1,
        channel: 0,
    };
    let job = owner.export(&path, source).unwrap();
    until(|| job.status().unwrap() != RxSessionV3ExportStatus::Writing);
    assert_eq!(job.status().unwrap(), RxSessionV3ExportStatus::Complete);
    assert_eq!(*receipt, open_rx_session_v3_archive(&path).unwrap().receipt);
    std::fs::remove_file(path).unwrap();
    assert!(owner.export("unused", source).is_err());
}
#[test]
fn source_fault_and_blocked_export_do_not_hold_connection() {
    let reg = ConnectionReservationRegistry::new(1).unwrap();
    let io = Arc::new(Mutex::new(Io {
        failed: true,
        ..Io::default()
    }));
    let mut owner = start(&reg, io, Arc::new(AtomicUsize::new(0)));
    until(|| owner.handle().snapshot().unwrap().closed);
    until(|| owner.collect().unwrap().is_some());
    let (tx, rx) = mpsc::channel();
    let job = owner
        .export_with(move |receipt| {
            assert!(!receipt.stop_confirmed && receipt.first_fault.is_some());
            rx.recv().unwrap();
            Err("disk failure".into())
        })
        .unwrap();
    assert_eq!(job.status().unwrap(), RxSessionV3ExportStatus::Writing);
    assert!(
        reg.claim(ConnectionReservationTarget::ExclusiveFallback, "released")
            .is_ok()
    );
    tx.send(()).unwrap();
    until(|| matches!(job.status().unwrap(), RxSessionV3ExportStatus::Failed(_)));
    assert!(owner.handle().snapshot().unwrap().first_fault.is_some());
}
#[test]
fn expiry_and_factory_panic_are_closed_not_clean_stops() {
    let reg = ConnectionReservationRegistry::new(1).unwrap();
    let mut owner = BackgroundRxSessionV3Owner::start(
        &reg,
        config(),
        Duration::from_millis(5),
        || {
            Ok(Port {
                io: Arc::new(Mutex::new(Io::default())),
                drops: Arc::new(AtomicUsize::new(0)),
            })
        },
        || 10,
    )
    .unwrap();
    until(|| owner.handle().snapshot().unwrap().closed);
    let c = loop {
        if let Some(c) = owner.collect().unwrap() {
            break c;
        }
        thread::yield_now();
    };
    assert_eq!(c.reason, RxSessionV3CloseReason::LifetimeExpired);
    assert!(!c.receipt.unwrap().stop_confirmed);
    let mut panic_owner = BackgroundRxSessionV3Owner::start(
        &reg,
        config(),
        Duration::from_secs(1),
        || -> Result<Port, String> { panic!("opener panic") },
        || 10,
    )
    .unwrap();
    until(|| panic_owner.handle().snapshot().unwrap().closed);
    let c = loop {
        if let Some(c) = panic_owner.collect().unwrap() {
            break c;
        }
        thread::yield_now();
    };
    assert!(c.error.is_some() && c.receipt.is_none());
    assert!(
        reg.claim(ConnectionReservationTarget::ExclusiveFallback, "released")
            .is_ok()
    );
}

// Hold an already-entered I/O step, not the shared view lock. Cancellation is
// cooperative: that step may dispatch Start; later steps cannot retry/Stop it.
struct BlockingPort {
    inner: Port,
    entered: mpsc::Sender<()>,
    release: mpsc::Receiver<()>,
    read: bool,
    blocked: bool,
}
impl RxSessionV3Port for BlockingPort {
    fn write_frame(&mut self, b: &[u8]) -> Result<(), String> {
        if !self.read && !self.blocked {
            self.blocked = true;
            self.entered.send(()).unwrap();
            self.release.recv().unwrap();
        }
        self.inner.write_frame(b)
    }
    fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        if self.read && !self.blocked && !self.inner.io.lock().unwrap().writes.is_empty() {
            self.blocked = true;
            self.entered.send(()).unwrap();
            self.release.recv().unwrap();
        }
        self.inner.read(b)
    }
}
#[test]
fn cancellation_during_io_is_nonblocking_and_shutdown_wins() {
    for read in [false, true] {
        let reg = ConnectionReservationRegistry::new(1).unwrap();
        let io = Arc::new(Mutex::new(Io::default()));
        let drops = Arc::new(AtomicUsize::new(0));
        let i = io.clone();
        let d = drops.clone();
        let (tx, rx) = mpsc::channel();
        let (et, er) = mpsc::channel();
        let mut owner = BackgroundRxSessionV3Owner::start(
            &reg,
            config(),
            Duration::from_secs(1),
            move || {
                Ok(BlockingPort {
                    inner: Port { io: i, drops: d },
                    entered: et,
                    release: rx,
                    read,
                    blocked: false,
                })
            },
            || 10,
        )
        .unwrap();
        er.recv_timeout(Duration::from_secs(1)).unwrap();
        let h = owner.handle();
        h.request_stop();
        h.request_shutdown();
        assert!(!h.snapshot().unwrap().closed);
        assert!(owner.collect().unwrap().is_none());
        assert!(h.page(None, 1).is_ok());
        tx.send(()).unwrap();
        until(|| h.snapshot().unwrap().closed);
        let c = loop {
            if let Some(c) = owner.collect().unwrap() {
                break c;
            }
            thread::yield_now();
        };
        assert_eq!(c.reason, RxSessionV3CloseReason::Shutdown);
        assert!(!c.receipt.unwrap().stop_confirmed);
        assert_eq!(io.lock().unwrap().writes.len(), if read { 2 } else { 1 });
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    }
}
#[test]
fn source_and_storage_panics_do_not_restore_authority() {
    struct PanicPort(Arc<AtomicUsize>);
    impl Drop for PanicPort {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    impl RxSessionV3Port for PanicPort {
        fn write_frame(&mut self, _: &[u8]) -> Result<(), String> {
            panic!("synthetic write panic")
        }
        fn read(&mut self, _: &mut [u8]) -> Result<usize, String> {
            Ok(0)
        }
    }
    let reg = ConnectionReservationRegistry::new(1).unwrap();
    let drops = Arc::new(AtomicUsize::new(0));
    let d = drops.clone();
    let mut owner = BackgroundRxSessionV3Owner::start(
        &reg,
        config(),
        Duration::from_secs(1),
        move || Ok(PanicPort(d)),
        || 10,
    )
    .unwrap();
    until(|| owner.handle().snapshot().unwrap().closed);
    let c = loop {
        if let Some(c) = owner.collect().unwrap() {
            break c;
        }
        thread::yield_now();
    };
    assert!(c.receipt.is_none() && c.error.is_some());
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(owner.export_with(|_| Ok(())).is_err());
    let mut owner = start(
        &reg,
        Arc::new(Mutex::new(Io {
            failed: true,
            ..Io::default()
        })),
        Arc::new(AtomicUsize::new(0)),
    );
    until(|| owner.handle().snapshot().unwrap().closed);
    until(|| owner.collect().unwrap().is_some());
    let job = owner
        .export_with(|_| panic!("synthetic storage panic"))
        .unwrap();
    until(|| matches!(job.status().unwrap(), RxSessionV3ExportStatus::Failed(_)));
    assert!(owner.handle().snapshot().unwrap().first_fault.is_some());
}
#[test]
fn blocked_export_drop_and_existing_destination_leave_source_independent() {
    let reg = ConnectionReservationRegistry::new(1).unwrap();
    let mut owner = start(
        &reg,
        Arc::new(Mutex::new(Io {
            failed: true,
            ..Io::default()
        })),
        Arc::new(AtomicUsize::new(0)),
    );
    until(|| owner.handle().snapshot().unwrap().closed);
    until(|| owner.collect().unwrap().is_some());
    let (tx, rx) = mpsc::channel();
    let (et, er) = mpsc::channel();
    let (dt, dr) = mpsc::channel();
    let job = owner
        .export_with(move |_| {
            et.send(()).unwrap();
            rx.recv().unwrap();
            dt.send(()).unwrap();
            Ok(())
        })
        .unwrap();
    er.recv_timeout(Duration::from_secs(1)).unwrap();
    drop(job);
    drop(owner);
    assert!(
        reg.claim(ConnectionReservationTarget::ExclusiveFallback, "released")
            .is_ok()
    );
    tx.send(()).unwrap();
    dr.recv_timeout(Duration::from_secs(1)).unwrap();
    let mut owner = start(
        &reg,
        Arc::new(Mutex::new(Io {
            failed: true,
            ..Io::default()
        })),
        Arc::new(AtomicUsize::new(0)),
    );
    until(|| owner.handle().snapshot().unwrap().closed);
    until(|| owner.collect().unwrap().is_some());
    let path = std::env::temp_dir().join(format!("cansim-v3-existing-{}", std::process::id()));
    std::fs::write(&path, b"preserve").unwrap();
    let source = cansim_physical::session_v3_recording::RxSessionV3ArchiveSource {
        origin: cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin::SyntheticCFixture,
        adapter: 1,
        channel: 0,
    };
    let job = owner.export(&path, source).unwrap();
    until(|| matches!(job.status().unwrap(), RxSessionV3ExportStatus::Failed(_)));
    assert_eq!(std::fs::read(&path).unwrap(), b"preserve");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn cancellation_during_stop_write_prevents_the_next_read() {
    struct StopBlock {
        inner: Port,
        entered: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
    }
    impl RxSessionV3Port for StopBlock {
        fn write_frame(&mut self, b: &[u8]) -> Result<(), String> {
            if self.inner.io.lock().unwrap().writes.len() == 2 {
                self.entered.send(()).unwrap();
                self.release.recv().unwrap();
            }
            self.inner.write_frame(b)
        }
        fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
            self.inner.read(b)
        }
    }
    for expire in [false, true] {
        let reg = ConnectionReservationRegistry::new(1).unwrap();
        let io = Arc::new(Mutex::new(Io::default()));
        let i = io.clone();
        let drops = Arc::new(AtomicUsize::new(0));
        let d = drops.clone();
        let (tx, rx) = mpsc::channel();
        let (et, er) = mpsc::channel();
        let mut owner = BackgroundRxSessionV3Owner::start(
            &reg,
            config(),
            if expire {
                Duration::from_millis(100)
            } else {
                Duration::from_secs(1)
            },
            move || {
                Ok(StopBlock {
                    inner: Port { io: i, drops: d },
                    entered: et,
                    release: rx,
                })
            },
            || 10,
        )
        .unwrap();
        let h = owner.handle();
        until(|| h.snapshot().unwrap().phase == Some(RxSessionV3State::Capturing));
        h.request_stop();
        er.recv_timeout(Duration::from_secs(1)).unwrap();
        let reads = io.lock().unwrap().read_calls;
        if expire {
            thread::sleep(Duration::from_millis(110));
        } else {
            h.request_shutdown();
        }
        tx.send(()).unwrap();
        until(|| h.snapshot().unwrap().closed);
        let closed = loop {
            if let Some(c) = owner.collect().unwrap() {
                break c;
            }
            thread::yield_now();
        };
        assert_eq!(
            io.lock().unwrap().read_calls,
            reads,
            "another I/O step followed cancelled Stop"
        );
        assert!(!closed.receipt.unwrap().stop_confirmed);
        assert_eq!(
            closed.reason,
            if expire {
                RxSessionV3CloseReason::LifetimeExpired
            } else {
                RxSessionV3CloseReason::Shutdown
            }
        );
        assert_eq!(drops.load(Ordering::SeqCst), 1);
        assert!(
            reg.claim(ConnectionReservationTarget::ExclusiveFallback, "released")
                .is_ok()
        );
    }
}

#[test]
fn recorded_owner_reports_storage_separately_and_rejects_reused_path_without_opening_source() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let path = std::env::temp_dir().join(format!(
        "wire3-stream-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(&path, b"existing").unwrap();
    let opens = Arc::new(AtomicUsize::new(0));
    let seen = opens.clone();
    let options = RxSessionV3RecordingOptions {
        path: path.clone(),
        source: cansim_physical::session_v3_recording::RxSessionV3ArchiveSource {
            origin:
                cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        max_bytes: 4096,
        run_id: [1; 16],
    };
    let mut worker = BackgroundRxSessionV3Owner::start_recorded(
        &registry,
        config(),
        Duration::from_secs(5),
        options,
        move || {
            seen.fetch_add(1, Ordering::SeqCst);
            Err::<Port, _>("should not open".into())
        },
        || 10,
    )
    .unwrap();
    until(|| worker.handle().snapshot().unwrap().closed);
    let closed = worker.collect().unwrap().unwrap();
    assert!(closed.error.is_some());
    assert_eq!(opens.load(Ordering::SeqCst), 0);
    assert_eq!(std::fs::read(&path).unwrap(), b"existing");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn recorded_source_rolls_live_history_and_storage_limit_does_not_stop_source() {
    struct Bootstrap;
    impl RxSessionV3Port for Bootstrap {
        fn write_frame(&mut self, _: &[u8]) -> Result<(), String> {
            panic!("settling must not dispatch")
        }
        fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
            b.fill(0);
            Ok(b.len())
        }
    }
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let cfg = RxSessionV3Config::new(
        [0x11; 16],
        GatewayCapabilitiesV3 {
            nominal_bitrate_bps: 500000,
            supports_classic_can: true,
            supports_can_fd: true,
            data_bitrate_bps: Some(2000000),
        },
        5_000_000,
        1_500_000,
        8192,
        262144,
    )
    .unwrap();
    let path = std::env::temp_dir().join(format!(
        "wire3-roll-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let options = RxSessionV3RecordingOptions {
        path: path.clone(),
        source: cansim_physical::session_v3_recording::RxSessionV3ArchiveSource {
            origin:
                cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        max_bytes: 4096,
        run_id: [1; 16],
    };
    let mut owner = BackgroundRxSessionV3Owner::start_recorded(
        &registry,
        cfg,
        Duration::from_secs(20),
        options,
        || Ok(Bootstrap),
        || 0,
    )
    .unwrap();
    let handle = owner.handle();
    let deadline = Instant::now() + Duration::from_secs(18);
    while handle.snapshot().unwrap().first_record == 0 {
        assert!(Instant::now() < deadline, "rolling deadline");
        thread::sleep(Duration::from_millis(2));
    }
    let s = handle.snapshot().unwrap();
    assert!(s.records > 8192);
    assert!(s.first_record > 0);
    assert!(!s.closed);
    assert!(
        handle
            .page(
                Some(RxSessionV3LiveCursor {
                    session: s.session,
                    next: 0
                }),
                1
            )
            .unwrap_err()
            .contains("history unavailable")
    );
    let page = handle.page(None, 256).unwrap();
    assert!(page.next.next >= s.first_record);
    assert!(page.records.iter().any(|r| matches!(r.as_ref(), RxSessionV3Record::Read { bytes,.. } if bytes.iter().all(|b| *b == 0))));
    until(|| handle.snapshot().unwrap().recording.unwrap().closed);
    assert!(
        !handle.snapshot().unwrap().closed,
        "storage exhaustion must not stop source"
    );
    handle.request_shutdown();
    until(|| handle.snapshot().unwrap().closed);
    let closed = owner.collect().unwrap().unwrap();
    assert!(closed.receipt.is_none());
    assert!(closed.summary.is_some());
    assert!(
        registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "after close"
            )
            .is_ok()
    );
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("pending"));
}

#[test]
fn recorded_fixture_stops_releases_port_and_reopens_exact_batch() {
    use cansim_recording_local::{RxSessionV3StreamRecovery, read_rx_v3_stream_page};
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let path = std::env::temp_dir().join(format!(
        "wire3-ok-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let options = RxSessionV3RecordingOptions {
        path: path.clone(),
        source: cansim_physical::session_v3_recording::RxSessionV3ArchiveSource {
            origin:
                cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        max_bytes: 1_000_000,
        run_id: [2; 16],
    };
    let io = Arc::new(Mutex::new(Io::default()));
    let drops = Arc::new(AtomicUsize::new(0));
    let mut owner = BackgroundRxSessionV3Owner::start_recorded(
        &registry,
        config(),
        Duration::from_secs(10),
        options,
        {
            let io = io.clone();
            let drops = drops.clone();
            move || Ok(Port { io, drops })
        },
        || 10,
    )
    .unwrap();
    let handle = owner.handle();
    until(|| handle.snapshot().unwrap().phase == Some(RxSessionV3State::Capturing));
    handle.request_stop();
    until(|| handle.snapshot().unwrap().closed);
    let closed = owner.collect().unwrap().unwrap();
    assert!(closed.receipt.is_none());
    let summary = closed.summary.unwrap();
    assert!(summary.stop_confirmed);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(
        registry
            .claim(ConnectionReservationTarget::ExclusiveFallback, "after stop")
            .is_ok()
    );
    until(|| handle.snapshot().unwrap().recording.unwrap().closed);
    let status = handle.snapshot().unwrap().recording.unwrap();
    assert!(status.finished, "{status:?}");
    assert_eq!(status.submitted, status.acknowledged);
    let live = handle
        .page(None, 256)
        .unwrap()
        .records
        .into_iter()
        .map(|r| (*r).clone())
        .collect::<Vec<_>>();
    let saved = read_rx_v3_stream_page(&path, 0, 256).unwrap();
    assert_eq!(saved.recovery, RxSessionV3StreamRecovery::Finalized);
    assert_eq!(saved.summary, Some(summary));
    assert_eq!(saved.records, live);
    assert!(saved.records.iter().any(|r| matches!(r, RxSessionV3Record::Read {bytes,..} if bytes.windows(fixture("sdk_frame0").len()).any(|b| b == fixture("sdk_frame0")))));
    std::fs::remove_file(path).unwrap();
}
