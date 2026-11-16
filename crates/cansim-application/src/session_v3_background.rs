//! Finite wire3 I/O off the UI/API thread. No retry, automatic Stop or live journal.
use crate::{
    ConnectionReservation, ConnectionReservationRegistry, ConnectionReservationTarget,
    RxSessionV3Config, RxSessionV3Owner, RxSessionV3Port, RxSessionV3Receipt, RxSessionV3Record,
    RxSessionV3State, RxSessionV3Summary, save_rx_session_v3_archive,
    session_v3_recorder_worker::{
        RecorderStatus, RxSessionV3RecorderSnapshot, RxSessionV3RecorderWorker,
    },
};
use cansim_physical::session_v3_recording::RxSessionV3ArchiveSource;
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);
fn bounded(s: impl AsRef<str>) -> String {
    let s = s.as_ref();
    let mut end = s.len().min(256);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].into()
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RxSessionV3CloseReason {
    SourceEnded,
    StopBeforeCapture,
    Shutdown,
    LifetimeExpired,
    WorkerFailed,
}
#[derive(Debug, Clone)]
pub struct RxSessionV3Closed {
    pub reason: RxSessionV3CloseReason,
    pub receipt: Option<Arc<RxSessionV3Receipt>>,
    pub summary: Option<RxSessionV3Summary>,
    pub error: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV3LiveSnapshot {
    pub session: u64,
    pub phase: Option<RxSessionV3State>,
    pub frames: u64,
    pub records: usize,
    pub first_record: usize,
    pub recording: Option<RxSessionV3RecorderSnapshot>,
    pub closed: bool,
    pub first_fault: Option<String>,
    pub reason: Option<RxSessionV3CloseReason>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RxSessionV3LiveCursor {
    pub session: u64,
    pub next: usize,
}
#[derive(Debug, Clone)]
pub struct RxSessionV3LivePage {
    pub records: Vec<Arc<RxSessionV3Record>>,
    pub next: RxSessionV3LiveCursor,
}
struct View {
    snapshot: RxSessionV3LiveSnapshot,
    records: Vec<Arc<RxSessionV3Record>>,
}
#[derive(Clone)]
pub struct RxSessionV3LiveHandle {
    view: Arc<Mutex<View>>,
    stop: Arc<AtomicBool>,
    shutdown: Arc<AtomicBool>,
    recorder_status: Option<RecorderStatus>,
}
impl RxSessionV3LiveHandle {
    pub fn snapshot(&self) -> Result<RxSessionV3LiveSnapshot, String> {
        let mut snapshot = self
            .view
            .lock()
            .map_err(|_| "wire3 view poisoned")?
            .snapshot
            .clone();
        if let Some(status) = &self.recorder_status {
            snapshot.recording = Some(
                status
                    .lock()
                    .map_err(|_| "wire3 recorder view poisoned")?
                    .clone(),
            );
        }
        Ok(snapshot)
    }
    pub fn page(
        &self,
        cursor: Option<RxSessionV3LiveCursor>,
        limit: usize,
    ) -> Result<RxSessionV3LivePage, String> {
        if !(1..=256).contains(&limit) {
            return Err("wire3 page limit must be 1..256".into());
        }
        let view = self.view.lock().map_err(|_| "wire3 view poisoned")?;
        let next = match cursor {
            None => view.snapshot.first_record,
            Some(c)
                if c.session == view.snapshot.session && c.next < view.snapshot.first_record =>
            {
                return Err("wire3 cursor history unavailable".into());
            }
            Some(c) if c.session == view.snapshot.session && c.next <= view.snapshot.records => {
                c.next
            }
            Some(_) => return Err("foreign or future wire3 cursor".into()),
        };
        let records: Vec<_> = view
            .records
            .iter()
            .skip(next - view.snapshot.first_record)
            .take(limit)
            .cloned()
            .collect();
        Ok(RxSessionV3LivePage {
            next: RxSessionV3LiveCursor {
                session: view.snapshot.session,
                next: next + records.len(),
            },
            records,
        })
    }
    /// A request, not confirmation. The worker observes it between I/O steps.
    pub fn request_stop(&self) {
        self.stop.store(true, Ordering::Release);
    }
    /// Resource cancellation wins over Stop; it sends no implicit control.
    pub fn request_shutdown(&self) {
        self.shutdown.store(true, Ordering::Release);
    }
}
pub struct BackgroundRxSessionV3Owner {
    handle: RxSessionV3LiveHandle,
    join: Option<JoinHandle<RxSessionV3Closed>>,
    lease: Option<Arc<ConnectionReservation>>,
    closed: Option<RxSessionV3Closed>,
    export_started: bool,
}
#[derive(Debug, Clone)]
pub struct RxSessionV3RecordingOptions {
    pub path: PathBuf,
    pub source: RxSessionV3ArchiveSource,
    pub max_bytes: u64,
    pub run_id: [u8; 16],
}
impl RxSessionV3RecordingOptions {
    pub fn validate(&self) -> Result<(), String> {
        if !self.path.is_absolute()
            || !(4096..=4_294_967_296).contains(&self.max_bytes)
            || self.run_id == [0; 16]
        {
            return Err("invalid recording path, budget or run identity".into());
        }
        Ok(())
    }
}
impl BackgroundRxSessionV3Owner {
    pub fn start<P, C>(
        registry: &ConnectionReservationRegistry,
        config: RxSessionV3Config,
        lifetime: Duration,
        factory: impl FnOnce() -> Result<P, String> + Send + 'static,
        clock: C,
    ) -> Result<Self, String>
    where
        P: RxSessionV3Port + Send + 'static,
        C: FnMut() -> u64 + Send + 'static,
    {
        Self::start_inner(registry, config, lifetime, None, factory, clock)
    }
    pub fn start_recorded<P, C>(
        registry: &ConnectionReservationRegistry,
        config: RxSessionV3Config,
        lifetime: Duration,
        options: RxSessionV3RecordingOptions,
        factory: impl FnOnce() -> Result<P, String> + Send + 'static,
        clock: C,
    ) -> Result<Self, String>
    where
        P: RxSessionV3Port + Send + 'static,
        C: FnMut() -> u64 + Send + 'static,
    {
        options.validate()?;
        Self::start_inner(registry, config, lifetime, Some(options), factory, clock)
    }
    fn start_inner<P, C>(
        registry: &ConnectionReservationRegistry,
        config: RxSessionV3Config,
        lifetime: Duration,
        options: Option<RxSessionV3RecordingOptions>,
        factory: impl FnOnce() -> Result<P, String> + Send + 'static,
        clock: C,
    ) -> Result<Self, String>
    where
        P: RxSessionV3Port + Send + 'static,
        C: FnMut() -> u64 + Send + 'static,
    {
        let max_lifetime = if options.is_some() {
            Duration::from_secs(24 * 60 * 60)
        } else {
            Duration::from_secs(30)
        };
        if lifetime < Duration::from_millis(1) || lifetime > max_lifetime {
            return Err("wire3 lifetime outside selected mode limit".into());
        }
        let session = NEXT_SESSION
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| "wire3 session identity exhausted")?;
        let lease = Arc::new(
            registry
                .claim(
                    ConnectionReservationTarget::ExclusiveFallback,
                    "wire3 background receive",
                )
                .map_err(|e| e.to_string())?,
        );
        let recorder_status = options
            .as_ref()
            .map(|_| Arc::new(Mutex::new(RxSessionV3RecorderSnapshot::default())));
        let handle = RxSessionV3LiveHandle {
            view: Arc::new(Mutex::new(View {
                snapshot: RxSessionV3LiveSnapshot {
                    session,
                    phase: None,
                    frames: 0,
                    records: 0,
                    first_record: 0,
                    recording: None,
                    closed: false,
                    first_fault: None,
                    reason: None,
                },
                records: vec![],
            })),
            stop: Arc::new(AtomicBool::new(false)),
            shutdown: Arc::new(AtomicBool::new(false)),
            recorder_status: recorder_status.clone(),
        };
        let worker = handle.clone();
        let worker_lease = lease.clone();
        let started = Instant::now();
        let join = thread::Builder::new()
            .name("cansim-wire3-rx".into())
            .spawn(move || {
                let mut recorder_started = false;
                let result = catch_unwind(AssertUnwindSafe(|| {
                    let recorder = match options {
                        Some(options) => {
                            let parent = options
                                .path
                                .parent()
                                .ok_or("recording setup failed: path has no parent")?;
                            std::fs::create_dir_all(parent)
                                .map_err(|e| format!("recording setup failed: {e}"))?;
                            let writer = cansim_recording_local::RxSessionV3StreamWriter::create(
                                &options.path,
                                options.run_id,
                                options.source,
                                options.max_bytes,
                            )
                            .map_err(|e| format!("recording setup failed: {e}"))?;
                            let recorder = RxSessionV3RecorderWorker::start(
                                writer,
                                recorder_status.expect("recorded status"),
                            )?;
                            recorder_started = true;
                            Some(recorder)
                        }
                        None => None,
                    };
                    run(
                        worker_lease,
                        config,
                        (started, lifetime),
                        &worker,
                        recorder,
                        factory,
                        clock,
                    )
                }));
                let closed = match result {
                    Ok(Ok(c)) => c,
                    Ok(Err(e)) => RxSessionV3Closed {
                        reason: RxSessionV3CloseReason::WorkerFailed,
                        receipt: None,
                        summary: None,
                        error: Some(bounded(e)),
                    },
                    Err(_) => RxSessionV3Closed {
                        reason: RxSessionV3CloseReason::WorkerFailed,
                        receipt: None,
                        summary: None,
                        error: Some("wire3 worker panicked; device closure unconfirmed".into()),
                    },
                };
                if !recorder_started
                    && let Some(error) = &closed.error
                    && let Some(status) = &worker.recorder_status
                    && let Ok(mut status) = status.lock()
                {
                    status.accepting = false;
                    status.closed = true;
                    status.first_failure.get_or_insert_with(|| error.clone());
                }
                // run/unwind has dropped the source. Publishing closed never precedes
                // port teardown; the parent lease remains until completed collection.
                if let Ok(mut view) = worker.view.lock() {
                    view.snapshot.closed = true;
                    view.snapshot.reason = Some(closed.reason);
                    if let Some(e) = &closed.error
                        && (recorder_started || worker.recorder_status.is_none())
                    {
                        view.snapshot.first_fault.get_or_insert_with(|| e.clone());
                    }
                }
                closed
            })
            .map_err(|e| bounded(e.to_string()))?;
        Ok(Self {
            handle,
            join: Some(join),
            lease: Some(lease),
            closed: None,
            export_started: false,
        })
    }
    pub fn handle(&self) -> RxSessionV3LiveHandle {
        self.handle.clone()
    }
    /// Never join an unfinished thread. Repeated collection is idempotent.
    pub fn collect(&mut self) -> Result<Option<RxSessionV3Closed>, String> {
        if let Some(join) = &self.join
            && !join.is_finished()
        {
            return Ok(None);
        }
        if let Some(join) = self.join.take() {
            let result = join.join();
            self.lease.take();
            self.closed = Some(result.map_err(|_| "wire3 worker unavailable after teardown")?);
        }
        Ok(self.closed.clone())
    }
    pub fn export(
        &mut self,
        path: impl AsRef<Path>,
        source: RxSessionV3ArchiveSource,
    ) -> Result<RxSessionV3ExportJob, String> {
        let path = path.as_ref().to_owned();
        self.export_with(move |receipt| {
            save_rx_session_v3_archive(path, source, &receipt).map_err(|e| e.to_string())
        })
    }
    /// Supplied storage boundary must return only after its required durability
    /// checks. One explicit export per owner; no storage-driven source mutation.
    pub fn export_with(
        &mut self,
        writer: impl FnOnce(Arc<RxSessionV3Receipt>) -> Result<(), String> + Send + 'static,
    ) -> Result<RxSessionV3ExportJob, String> {
        if self.export_started {
            return Err("wire3 export already attempted".into());
        }
        if self.join.is_some() {
            return Err("collect the closed source before export".into());
        }
        let receipt = self
            .closed
            .as_ref()
            .and_then(|c| c.receipt.clone())
            .ok_or("no closed wire3 receipt")?;
        let state = Arc::new(Mutex::new(RxSessionV3ExportStatus::Writing));
        let worker = state.clone();
        thread::Builder::new()
            .name("cansim-wire3-export".into())
            .spawn(move || {
                let result = catch_unwind(AssertUnwindSafe(|| writer(receipt)));
                let status = match result {
                    Ok(Ok(())) => RxSessionV3ExportStatus::Complete,
                    Ok(Err(e)) => RxSessionV3ExportStatus::Failed(bounded(e)),
                    Err(_) => RxSessionV3ExportStatus::Failed(
                        "wire3 export panicked; destination may be partial".into(),
                    ),
                };
                if let Ok(mut state) = worker.lock() {
                    *state = status;
                }
            })
            .map_err(|e| bounded(e.to_string()))?;
        self.export_started = true;
        Ok(RxSessionV3ExportJob { state })
    }
}
impl Drop for BackgroundRxSessionV3Owner {
    fn drop(&mut self) {
        self.handle.request_shutdown(); /* Detached worker retains lease through its opener/port teardown. */
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RxSessionV3ExportStatus {
    Writing,
    Complete,
    Failed(String),
}
#[derive(Clone)]
pub struct RxSessionV3ExportJob {
    state: Arc<Mutex<RxSessionV3ExportStatus>>,
}
impl RxSessionV3ExportJob {
    pub fn status(&self) -> Result<RxSessionV3ExportStatus, String> {
        Ok(self
            .state
            .lock()
            .map_err(|_| "wire3 export view poisoned")?
            .clone())
    }
}
fn cancellation(
    h: &RxSessionV3LiveHandle,
    start: Instant,
    lifetime: Duration,
) -> Option<RxSessionV3CloseReason> {
    if h.shutdown.load(Ordering::Acquire) {
        Some(RxSessionV3CloseReason::Shutdown)
    } else if start.elapsed() >= lifetime {
        Some(RxSessionV3CloseReason::LifetimeExpired)
    } else {
        None
    }
}
fn publish<P: RxSessionV3Port, C: FnMut() -> u64>(
    owner: &RxSessionV3Owner<P, C>,
    h: &RxSessionV3LiveHandle,
) -> Result<(), String> {
    let mut view = h.view.lock().map_err(|_| "wire3 view poisoned")?;
    let start = view.records.len();
    view.records
        .extend(owner.records()[start..].iter().cloned().map(Arc::new));
    view.snapshot.phase = Some(owner.state());
    view.snapshot.frames = owner.frames();
    view.snapshot.records = view.records.len();
    view.snapshot.first_fault = owner.first_fault().map(str::to_owned);
    Ok(())
}
fn publish_stream<P: RxSessionV3Port, C: FnMut() -> u64>(
    owner: &mut RxSessionV3Owner<P, C>,
    h: &RxSessionV3LiveHandle,
    recorder: &mut RxSessionV3RecorderWorker,
) -> Result<(), String> {
    let batch = owner.drain_completed_batch();
    for record in &batch {
        recorder.submit(record);
    }
    let mut view = h.view.lock().map_err(|_| "wire3 view poisoned")?;
    view.snapshot.records = view
        .snapshot
        .records
        .checked_add(batch.len())
        .ok_or("wire3 record counter exhausted")?;
    view.records.extend(batch.into_iter().map(Arc::new));
    let excess = view.records.len().saturating_sub(8192);
    if excess > 0 {
        view.records.drain(..excess);
        view.snapshot.first_record += excess;
    }
    view.snapshot.phase = Some(owner.state());
    view.snapshot.frames = owner.frames();
    view.snapshot.first_fault = owner.first_fault().map(str::to_owned);
    Ok(())
}
fn run<P, C>(
    lease: Arc<ConnectionReservation>,
    config: RxSessionV3Config,
    timing: (Instant, Duration),
    h: &RxSessionV3LiveHandle,
    mut recorder: Option<RxSessionV3RecorderWorker>,
    factory: impl FnOnce() -> Result<P, String>,
    clock: C,
) -> Result<RxSessionV3Closed, String>
where
    P: RxSessionV3Port,
    C: FnMut() -> u64,
{
    let (started, lifetime) = timing;
    let early = cancellation(h, started, lifetime).or_else(|| {
        h.stop
            .load(Ordering::Acquire)
            .then_some(RxSessionV3CloseReason::StopBeforeCapture)
    });
    if let Some(reason) = early {
        return Ok(RxSessionV3Closed {
            reason,
            receipt: None,
            summary: None,
            error: None,
        });
    }
    let mut owner = RxSessionV3Owner::open_reserved(lease, config, factory, clock)?;
    let reason = loop {
        if let Some(reason) = cancellation(h, started, lifetime) {
            break reason;
        }
        if h.stop.load(Ordering::Acquire) {
            match owner.state() {
                RxSessionV3State::Capturing => {
                    owner.request_stop();
                    if let Some(recorder) = &mut recorder {
                        publish_stream(&mut owner, h, recorder)?;
                    }
                    // Stop writes and poll reads are separate granted operations.
                    // A cancellation during the write must fence the next read.
                    if let Some(reason) = cancellation(h, started, lifetime) {
                        break reason;
                    }
                }
                RxSessionV3State::Stopping
                | RxSessionV3State::Stopped
                | RxSessionV3State::Failed => {}
                _ => break RxSessionV3CloseReason::StopBeforeCapture,
            }
        }
        if matches!(
            owner.state(),
            RxSessionV3State::Stopped | RxSessionV3State::Failed
        ) {
            break RxSessionV3CloseReason::SourceEnded;
        }
        // This grants one complete owner I/O step. Cancellation arriving inside
        // an already-entered step cannot retract its reads or control dispatch.
        owner.poll();
        if let Some(recorder) = &mut recorder {
            publish_stream(&mut owner, h, recorder)?;
        } else {
            publish(&owner, h)?;
        }
        thread::sleep(Duration::from_millis(1));
    };
    if let Some(mut recorder) = recorder {
        publish_stream(&mut owner, h, &mut recorder)?;
        let summary = owner.summary();
        drop(owner);
        recorder.finish(summary.clone());
        Ok(RxSessionV3Closed {
            reason,
            receipt: None,
            summary: Some(summary),
            error: None,
        })
    } else {
        publish(&owner, h)?;
        Ok(RxSessionV3Closed {
            reason,
            receipt: Some(Arc::new(owner.close())),
            summary: None,
            error: None,
        })
    }
}

#[cfg(test)]
mod recording_boundary_tests {
    use super::*;
    use crate::session_v3_recorder_worker::StreamSink;
    use cansim_physical::{
        gateway_capabilities_v3::GatewayCapabilitiesV3,
        session_v3_recording::{RxSessionV3ArchiveOrigin, RxSessionV3ArchiveSource},
    };
    use cansim_recording_local::{
        RxSessionV3StreamAppendOutcome, RxSessionV3StreamCommitment, RxSessionV3StreamRecovery,
        RxSessionV3StreamWriter, read_rx_v3_stream_page,
    };
    use std::{
        collections::VecDeque,
        sync::{
            atomic::{AtomicUsize, Ordering},
            mpsc,
        },
        time::SystemTime,
    };
    fn fixture(name: &str) -> Vec<u8> {
        let h = include_str!("../../../hil/fixtures/c5-wire3-sdk-receive.hex")
            .lines()
            .find_map(|l| {
                let (k, v) = l.split_once(' ')?;
                (k == name).then_some(v)
            })
            .unwrap();
        h.as_bytes()
            .chunks_exact(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect()
    }
    struct FakePort {
        reads: VecDeque<u8>,
        writes: usize,
        drops: Arc<AtomicUsize>,
    }
    impl Drop for FakePort {
        fn drop(&mut self) {
            self.drops.fetch_add(1, Ordering::SeqCst);
        }
    }
    impl RxSessionV3Port for FakePort {
        fn write_frame(&mut self, _: &[u8]) -> Result<(), String> {
            self.writes += 1;
            self.reads.extend(match self.writes {
                1 => fixture("sdk_report"),
                2 => fixture("sdk_ready"),
                3 => [
                    fixture("sdk_frame0"),
                    fixture("sdk_frame1"),
                    fixture("sdk_stopped"),
                ]
                .concat(),
                _ => panic!("unexpected write"),
            });
            Ok(())
        }
        fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
            let n = b.len().min(self.reads.len());
            for v in &mut b[..n] {
                *v = self.reads.pop_front().unwrap();
            }
            Ok(n)
        }
    }
    struct BlockFirst {
        writer: RxSessionV3StreamWriter,
        enter: Option<mpsc::Sender<()>>,
        release: mpsc::Receiver<()>,
    }
    impl StreamSink for BlockFirst {
        fn append(
            &mut self,
            r: &RxSessionV3Record,
        ) -> std::io::Result<RxSessionV3StreamAppendOutcome> {
            if let Some(s) = self.enter.take() {
                s.send(()).unwrap();
                self.release.recv().unwrap();
            }
            self.writer.append(r)
        }
        fn finish(&mut self, c: RxSessionV3StreamCommitment) -> std::io::Result<()> {
            self.writer.finish(c)
        }
    }
    fn path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "wire3-lease-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }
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
    fn handle(status: RecorderStatus) -> RxSessionV3LiveHandle {
        RxSessionV3LiveHandle {
            view: Arc::new(Mutex::new(View {
                snapshot: RxSessionV3LiveSnapshot {
                    session: 1,
                    phase: None,
                    frames: 0,
                    records: 0,
                    first_record: 0,
                    recording: None,
                    closed: false,
                    first_fault: None,
                    reason: None,
                },
                records: vec![],
            })),
            stop: Arc::new(AtomicBool::new(false)),
            shutdown: Arc::new(AtomicBool::new(false)),
            recorder_status: Some(status),
        }
    }
    fn wait(f: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while !f() {
            assert!(Instant::now() < deadline, "deadline");
            thread::sleep(Duration::from_millis(1));
        }
    }
    #[test]
    fn source_stop_releases_port_and_lease_while_stream_writer_is_blocked() {
        let path = path();
        let source = RxSessionV3ArchiveSource {
            origin: RxSessionV3ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        };
        let writer = RxSessionV3StreamWriter::create(&path, [4; 16], source, 1_000_000).unwrap();
        let producer = writer.producer().unwrap();
        let (enter, entered) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        let status = Arc::new(Mutex::new(RxSessionV3RecorderSnapshot::default()));
        let recorder = RxSessionV3RecorderWorker::start_sink(
            BlockFirst {
                writer,
                enter: Some(enter),
                release: gate,
            },
            producer,
            status.clone(),
        )
        .unwrap();
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let lease = Arc::new(
            registry
                .claim(ConnectionReservationTarget::ExclusiveFallback, "test")
                .unwrap(),
        );
        let h = handle(status.clone());
        let worker = h.clone();
        let drops = Arc::new(AtomicUsize::new(0));
        let dropped = drops.clone();
        let thread = thread::spawn(move || {
            let closed = run(
                lease,
                config(),
                (Instant::now(), Duration::from_secs(10)),
                &worker,
                Some(recorder),
                move || {
                    Ok(FakePort {
                        reads: VecDeque::new(),
                        writes: 0,
                        drops: dropped,
                    })
                },
                || 10,
            )
            .unwrap();
            worker.view.lock().unwrap().snapshot.closed = true;
            closed
        });
        entered.recv_timeout(Duration::from_secs(1)).unwrap();
        wait(|| h.snapshot().unwrap().phase == Some(RxSessionV3State::Capturing));
        h.request_stop();
        wait(|| h.snapshot().unwrap().closed);
        let closed = thread.join().unwrap();
        assert!(closed.summary.unwrap().stop_confirmed);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
        assert!(
            registry
                .claim(ConnectionReservationTarget::ExclusiveFallback, "released")
                .is_ok()
        );
        let storage = h.snapshot().unwrap().recording.unwrap();
        assert!(!storage.closed);
        assert!(!storage.finished);
        release.send(()).unwrap();
        wait(|| h.snapshot().unwrap().recording.unwrap().closed);
        assert!(h.snapshot().unwrap().recording.unwrap().finished);
        assert_eq!(
            read_rx_v3_stream_page(&path, 0, 256).unwrap().recovery,
            RxSessionV3StreamRecovery::Finalized
        );
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn cancellation_before_open_and_opener_failure_leave_storage_incomplete() {
        for cancelled in [true, false] {
            let path = path();
            let source = RxSessionV3ArchiveSource {
                origin: RxSessionV3ArchiveOrigin::SyntheticCFixture,
                adapter: 1,
                channel: 0,
            };
            let writer =
                RxSessionV3StreamWriter::create(&path, [7; 16], source, 1_000_000).unwrap();
            let status = Arc::new(Mutex::new(RxSessionV3RecorderSnapshot::default()));
            let recorder = RxSessionV3RecorderWorker::start(writer, status.clone()).unwrap();
            let registry = ConnectionReservationRegistry::new(1).unwrap();
            let lease = Arc::new(
                registry
                    .claim(ConnectionReservationTarget::ExclusiveFallback, "test")
                    .unwrap(),
            );
            let h = handle(status);
            if cancelled {
                h.request_shutdown();
            }
            let opened = Arc::new(AtomicUsize::new(0));
            let calls = opened.clone();
            let result = run(
                lease,
                config(),
                (Instant::now(), Duration::from_secs(10)),
                &h,
                Some(recorder),
                move || {
                    calls.fetch_add(1, Ordering::SeqCst);
                    Err::<FakePort, _>("synthetic opener failure".into())
                },
                || 10,
            );
            if cancelled {
                assert_eq!(result.unwrap().reason, RxSessionV3CloseReason::Shutdown);
                assert_eq!(opened.load(Ordering::SeqCst), 0);
            } else {
                assert!(result.is_err());
                assert_eq!(opened.load(Ordering::SeqCst), 1);
            }
            wait(|| h.snapshot().unwrap().recording.unwrap().closed);
            let state = h.snapshot().unwrap().recording.unwrap();
            assert!(!state.finished);
            assert_eq!(
                read_rx_v3_stream_page(&path, 0, 256).unwrap().recovery,
                RxSessionV3StreamRecovery::Incomplete
            );
            assert!(
                registry
                    .claim(ConnectionReservationTarget::ExclusiveFallback, "released")
                    .is_ok()
            );
            std::fs::remove_file(&path).unwrap();
            std::fs::remove_file(path.with_extension("pending")).unwrap();
        }
    }
}
