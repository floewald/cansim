//! Finite wire3 I/O off the UI/API thread. No retry, automatic Stop or live journal.
use crate::{
    ConnectionReservation, ConnectionReservationRegistry, ConnectionReservationTarget,
    RxSessionV3Config, RxSessionV3Owner, RxSessionV3Port, RxSessionV3Receipt, RxSessionV3Record,
    RxSessionV3State, save_rx_session_v3_archive,
};
use cansim_physical::session_v3_recording::RxSessionV3ArchiveSource;
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::Path,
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
    pub error: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV3LiveSnapshot {
    pub session: u64,
    pub phase: Option<RxSessionV3State>,
    pub frames: u64,
    pub records: usize,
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
}
impl RxSessionV3LiveHandle {
    pub fn snapshot(&self) -> Result<RxSessionV3LiveSnapshot, String> {
        Ok(self
            .view
            .lock()
            .map_err(|_| "wire3 view poisoned")?
            .snapshot
            .clone())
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
            None => 0,
            Some(c) if c.session == view.snapshot.session && c.next <= view.records.len() => c.next,
            Some(_) => return Err("foreign or future wire3 cursor".into()),
        };
        let records: Vec<_> = view
            .records
            .iter()
            .skip(next)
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
        if lifetime < Duration::from_millis(1) || lifetime > Duration::from_secs(30) {
            return Err("wire3 lifetime must be 1 ms..30 s".into());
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
        let handle = RxSessionV3LiveHandle {
            view: Arc::new(Mutex::new(View {
                snapshot: RxSessionV3LiveSnapshot {
                    session,
                    phase: None,
                    frames: 0,
                    records: 0,
                    closed: false,
                    first_fault: None,
                    reason: None,
                },
                records: vec![],
            })),
            stop: Arc::new(AtomicBool::new(false)),
            shutdown: Arc::new(AtomicBool::new(false)),
        };
        let worker = handle.clone();
        let worker_lease = lease.clone();
        let started = Instant::now();
        let join = thread::Builder::new()
            .name("cansim-wire3-rx".into())
            .spawn(move || {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    run(
                        worker_lease,
                        config,
                        lifetime,
                        started,
                        &worker,
                        factory,
                        clock,
                    )
                }));
                let closed = match result {
                    Ok(Ok(c)) => c,
                    Ok(Err(e)) => RxSessionV3Closed {
                        reason: RxSessionV3CloseReason::WorkerFailed,
                        receipt: None,
                        error: Some(bounded(e)),
                    },
                    Err(_) => RxSessionV3Closed {
                        reason: RxSessionV3CloseReason::WorkerFailed,
                        receipt: None,
                        error: Some("wire3 worker panicked; device closure unconfirmed".into()),
                    },
                };
                // run/unwind has dropped the source. Publishing closed never precedes
                // port teardown; the parent lease remains until completed collection.
                if let Ok(mut view) = worker.view.lock() {
                    view.snapshot.closed = true;
                    view.snapshot.reason = Some(closed.reason);
                    if let Some(e) = &closed.error {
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
fn run<P, C>(
    lease: Arc<ConnectionReservation>,
    config: RxSessionV3Config,
    lifetime: Duration,
    started: Instant,
    h: &RxSessionV3LiveHandle,
    factory: impl FnOnce() -> Result<P, String>,
    clock: C,
) -> Result<RxSessionV3Closed, String>
where
    P: RxSessionV3Port,
    C: FnMut() -> u64,
{
    let early = cancellation(h, started, lifetime).or_else(|| {
        h.stop
            .load(Ordering::Acquire)
            .then_some(RxSessionV3CloseReason::StopBeforeCapture)
    });
    if let Some(reason) = early {
        return Ok(RxSessionV3Closed {
            reason,
            receipt: None,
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
        publish(&owner, h)?;
        thread::sleep(Duration::from_millis(1));
    };
    publish(&owner, h)?;
    Ok(RxSessionV3Closed {
        reason,
        receipt: Some(Arc::new(owner.close())),
        error: None,
    })
}
