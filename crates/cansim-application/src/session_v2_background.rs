//! Autonomous RX-v2 intake: existing finite paths and explicit growing RX
//! recording. Guarded owners and native integration remain separate.
use crate::{
    ConnectionReservation, ConnectionReservationRegistry, ConnectionReservationTarget,
    RxSessionV2Limits, RxSessionV2Owner, RxSessionV2Port, RxSessionV2Receipt, RxSessionV2Record,
    RxSessionV2RecorderHandle, RxSessionV2RecorderSnapshot, RxSessionV2RecorderWorker,
    RxSessionV2State, RxSessionV2Summary,
};
use cansim_recording_local::{SegmentedRecordProducer, SegmentedTerminalCommitment};
use std::{
    collections::VecDeque,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);
fn next_session(counter: &AtomicU64) -> Result<u64, String> {
    counter
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .map_err(|_| "RX-v2 session IDs exhausted".into())
}
#[derive(Debug, Clone, Copy)]
pub struct BackgroundRxSessionV2Settings {
    pub nonce: [u8; 16],
    pub nominal_bitrate_bps: u32,
    pub limits: RxSessionV2Limits,
    pub display_capacity: usize,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV2LiveSnapshot {
    /// None before successful open; historical phase only when closed.
    pub phase: Option<RxSessionV2State>,
    pub frames: u64,
    pub closed: bool,
    pub first_fault: Option<String>,
    pub total_records: u64,
    pub retained_records: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RxSessionV2LiveCursor {
    session: u64,
    next: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV2LivePage {
    pub records: Vec<Arc<RxSessionV2Record>>,
    pub next: RxSessionV2LiveCursor,
    /// Exact evicted display records since the supplied cursor, not CAN loss.
    pub omitted_before_page: u64,
}
struct View {
    session: u64,
    capacity: usize,
    records: VecDeque<Arc<RxSessionV2Record>>,
    snapshot: RxSessionV2LiveSnapshot,
}
#[derive(Clone)]
pub struct RxSessionV2LiveHandle {
    view: Arc<Mutex<View>>,
}
impl RxSessionV2LiveHandle {
    pub fn snapshot(&self) -> Result<RxSessionV2LiveSnapshot, String> {
        Ok(self
            .view
            .lock()
            .map_err(|_| "RX-v2 view poisoned")?
            .snapshot
            .clone())
    }
    pub fn page(
        &self,
        cursor: Option<RxSessionV2LiveCursor>,
        limit: usize,
    ) -> Result<RxSessionV2LivePage, String> {
        if !(1..=256).contains(&limit) {
            return Err("page limit must be 1..256".into());
        }
        let view = self.view.lock().map_err(|_| "RX-v2 view poisoned")?;
        let requested = match cursor {
            Some(c) if c.session == view.session && c.next <= view.snapshot.total_records => c.next,
            Some(_) => return Err("foreign or future RX-v2 cursor".into()),
            None => 0,
        };
        let first = view.snapshot.total_records - view.records.len() as u64;
        let start = requested.max(first);
        let records: Vec<_> = view
            .records
            .iter()
            .skip((start - first) as usize)
            .take(limit)
            .cloned()
            .collect();
        Ok(RxSessionV2LivePage {
            next: RxSessionV2LiveCursor {
                session: view.session,
                next: start + records.len() as u64,
            },
            records,
            omitted_before_page: start - requested,
        })
    }
}
pub struct BackgroundRxSessionV2Owner {
    growing: bool,
    terminal: Option<SegmentedTerminalCommitment>,
    handle: RxSessionV2LiveHandle,
    cancel: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<WorkerResult>>,
    reservation: Option<Arc<ConnectionReservation>>,
    result: Option<Result<RxSessionV2Receipt, String>>,
    recording_handle: Option<RxSessionV2RecorderHandle>,
    recording: Option<RxSessionV2RecorderWorker>,
}
struct WorkerResult {
    terminal: Option<SegmentedTerminalCommitment>,
    source: Result<RxSessionV2Receipt, String>,
    recording: Option<RxSessionV2RecorderWorker>,
}
impl BackgroundRxSessionV2Owner {
    pub fn start<P, C>(
        registry: &ConnectionReservationRegistry,
        target: ConnectionReservationTarget,
        settings: BackgroundRxSessionV2Settings,
        factory: impl FnOnce() -> Result<P, String> + Send + 'static,
        clock: C,
    ) -> Result<Self, String>
    where
        P: RxSessionV2Port + Send + 'static,
        C: FnMut() -> u64 + Send + 'static,
    {
        Self::start_inner(registry, target, settings, None, factory, clock)
    }
    /// Attach a preflighted fresh recorder before the sole source opens. This
    /// records the whole finite attempt, not an arbitrary live interval.
    pub fn start_recorded<P, C>(
        registry: &ConnectionReservationRegistry,
        target: ConnectionReservationTarget,
        settings: BackgroundRxSessionV2Settings,
        recorder: RxSessionV2RecorderWorker,
        factory: impl FnOnce() -> Result<P, String> + Send + 'static,
        clock: C,
    ) -> Result<Self, String>
    where
        P: RxSessionV2Port + Send + 'static,
        C: FnMut() -> u64 + Send + 'static,
    {
        let status = recorder.handle().snapshot()?;
        if recorder.is_growing() || !status.accepting || status.submitted != 0 {
            return Err("attachment requires a fresh accepting recorder".into());
        }
        Self::start_inner(registry, target, settings, Some(recorder), factory, clock)
    }
    /// Explicit RX-only growing path. Original records are streamed independently
    /// of the display cache; the closed receipt retains only the source summary.
    pub fn start_growing_recorded<P, C>(
        registry: &ConnectionReservationRegistry,
        target: ConnectionReservationTarget,
        settings: BackgroundRxSessionV2Settings,
        recorder: RxSessionV2RecorderWorker,
        factory: impl FnOnce() -> Result<P, String> + Send + 'static,
        clock: C,
    ) -> Result<Self, String>
    where
        P: RxSessionV2Port + Send + 'static,
        C: FnMut() -> u64 + Send + 'static,
    {
        if !recorder.is_growing() || !recorder.is_fresh()? {
            return Err("fresh growing recorder required".into());
        }
        Self::start_inner(registry, target, settings, Some(recorder), factory, clock)
    }
    fn start_inner<P, C>(
        registry: &ConnectionReservationRegistry,
        target: ConnectionReservationTarget,
        settings: BackgroundRxSessionV2Settings,
        mut recording: Option<RxSessionV2RecorderWorker>,
        factory: impl FnOnce() -> Result<P, String> + Send + 'static,
        clock: C,
    ) -> Result<Self, String>
    where
        P: RxSessionV2Port + Send + 'static,
        C: FnMut() -> u64 + Send + 'static,
    {
        if settings.nonce == [0; 16]
            || settings.nominal_bitrate_bps == 0
            || !(1..=1024).contains(&settings.display_capacity)
        {
            return Err("invalid RX-v2 background settings".into());
        }
        let session = next_session(&NEXT_SESSION)?;
        let reservation = Arc::new(
            registry
                .claim(target, "session-v2 background RX")
                .map_err(|e| e.to_string())?,
        );
        let view = Arc::new(Mutex::new(View {
            session,
            capacity: settings.display_capacity,
            records: VecDeque::new(),
            snapshot: RxSessionV2LiveSnapshot {
                phase: None,
                frames: 0,
                closed: false,
                first_fault: None,
                total_records: 0,
                retained_records: 0,
            },
        }));
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let worker_view = view.clone();
        let worker_cancel = cancel.clone();
        let worker_stop = stop.clone();
        let worker_lease = reservation.clone();
        let recording_handle = recording.as_ref().map(RxSessionV2RecorderWorker::handle);
        let growing = recording.as_ref().is_some_and(|r| r.is_growing());
        let mut producer = recording.as_mut().and_then(|r| r.take_producer());
        let join = thread::Builder::new()
            .name("cansim-session-v2-rx".into())
            .spawn(move || {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    run(
                        settings,
                        worker_lease,
                        &worker_view,
                        (&worker_cancel, &worker_stop),
                        Journal {
                            recording: recording.as_mut(),
                            growing,
                            producer: &mut producer,
                        },
                        factory,
                        clock,
                    )
                }))
                .unwrap_or_else(|_| {
                    Err("RX-v2 worker panicked; capture closure unconfirmed".into())
                });
                // run/unwind owns the only port and has already closed it. Keep
                // the parent's reservation until join, even after failure/Closed.
                if let Ok(mut view) = worker_view.lock() {
                    view.snapshot.closed = true;
                    if let Err(e) = &result {
                        view.snapshot.first_fault.get_or_insert_with(|| bounded(e));
                    }
                }
                // Return storage ownership without joining it. Source Stop and
                // reservation release must not await a blocked filesystem call.
                let terminal = if let (Ok(receipt), Some(producer)) = (&result, producer) {
                    match producer.close(receipt.summary()) {
                        Ok(terminal) => Some(terminal),
                        Err(e) => {
                            if let Some(r) = recording.as_mut() {
                                r.fail_recording(&e.to_string());
                            }
                            None
                        }
                    }
                } else {
                    None
                };
                WorkerResult {
                    terminal,
                    source: result,
                    recording,
                }
            })
            .map_err(|e| bounded(&e.to_string()))?;
        Ok(Self {
            growing,
            terminal: None,
            handle: RxSessionV2LiveHandle { view },
            cancel,
            stop,
            join: Some(join),
            reservation: Some(reservation),
            result: None,
            recording_handle,
            recording: None,
        })
    }
    pub fn handle(&self) -> RxSessionV2LiveHandle {
        self.handle.clone()
    }
    pub fn recording_handle(&self) -> Option<RxSessionV2RecorderHandle> {
        self.recording_handle.clone()
    }
    /// Finalization is deliberate and separate from capture Stop/resource
    /// shutdown. Require a joined, closed source receipt; never seal on panic.
    pub fn finish_recording(&mut self) -> Result<RxSessionV2RecorderSnapshot, String> {
        if self.join.is_some() {
            return Err("close/join source before recording finish".into());
        }
        if self.growing {
            let terminal = self
                .terminal
                .take()
                .ok_or("closed source commitment unavailable")?;
            return self
                .recording
                .as_mut()
                .ok_or("no attached recorder")?
                .finish_growing(terminal);
        }
        let receipt = self
            .receipt()
            .ok_or("closed source receipt unavailable")?
            .clone();
        self.recording
            .as_mut()
            .ok_or("no attached recorder")?
            .finish(receipt)
    }
    pub fn close_recording(&mut self) -> Result<RxSessionV2RecorderSnapshot, String> {
        if self.join.is_some() {
            return Err("close/join source before recording close".into());
        }
        self.recording
            .as_mut()
            .ok_or("no attached recorder")?
            .close()
    }
    fn wake(&self) {
        if let Some(join) = &self.join {
            join.thread().unpark();
        }
    }
    /// Deliberate protocol Stop, once eligible; not resource close or Disarm.
    pub fn request_capture_stop(&self) {
        self.stop.store(true, Ordering::Release);
        self.wake();
    }
    /// Resource cancellation. It cannot preempt a factory/read/write already
    /// in flight and never fabricates protocol Stop or actuator-stop proof.
    pub fn request_shutdown(&self) {
        self.cancel.store(true, Ordering::Release);
        self.wake();
    }
    fn join_worker(&mut self) -> Result<Option<RxSessionV2Summary>, String> {
        if let Some(join) = self.join.take() {
            match join.join() {
                Ok(result) => {
                    self.result = Some(result.source);
                    self.recording = result.recording;
                    self.terminal = result.terminal;
                }
                Err(_) => self.result = Some(Err("RX-v2 worker unavailable".into())),
            }
            // Source closes before result returns and before this release.
            self.reservation.take();
        }
        match &self.result {
            Some(Ok(r)) => Ok(Some(r.summary())),
            Some(Err(e)) => Err(e.clone()),
            None => Ok(None),
        }
    }
    pub fn stop(&mut self) -> Result<Option<RxSessionV2Summary>, String> {
        self.request_capture_stop();
        self.join_worker()
    }
    pub fn close(&mut self) -> Result<Option<RxSessionV2Summary>, String> {
        self.request_shutdown();
        self.join_worker()
    }
    #[must_use]
    /// Growing mode keeps no whole-history Vec here; use the bounded disk reader.
    /// State, Stop confirmation and omissions still describe the actual source.
    pub fn receipt(&self) -> Option<&RxSessionV2Receipt> {
        match &self.result {
            Some(Ok(r)) => Some(r),
            _ => None,
        }
    }
}
impl Drop for BackgroundRxSessionV2Owner {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
fn bounded(text: &str) -> String {
    let mut end = text.len().min(256);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].into()
}
fn publish<P: RxSessionV2Port, C: FnMut() -> u64>(
    owner: &mut RxSessionV2Owner<P, C>,
    shared: &Mutex<View>,
    mut recording: Option<&mut RxSessionV2RecorderWorker>,
    growing: bool,
    producer: &mut Option<SegmentedRecordProducer>,
) -> Result<(), String> {
    // Only settled owner records reach the projection. A write's pending→result
    // mutation occurs inside one owner operation, never after publication.
    let start = shared
        .lock()
        .map_err(|_| "RX-v2 view poisoned")?
        .snapshot
        .total_records as usize;
    let records: Vec<_> = if growing {
        owner.drain_settled().into_iter().map(Arc::new).collect()
    } else {
        owner.records()[start..]
            .iter()
            .map(|r| Arc::new(r.clone()))
            .collect()
    };
    for record in &records {
        if let Some(p) = producer.as_mut()
            && let Err(e) = p.observe(record)
        {
            if let Some(r) = recording.as_mut() {
                r.fail_recording(&e.to_string());
            }
            *producer = None;
        }
        if let Some(recorder) = recording.as_mut() {
            // Recorder owns its first refusal. Observation must continue; this
            // RX-only attachment changes no command authority or CAN loss fact.
            let _ = recorder.submit(record.clone());
        }
    }
    // Publish one coherent cache/count/phase snapshot, after nonblocking
    // storage admission and without nesting recorder and view locks.
    let mut view = shared.lock().map_err(|_| "RX-v2 view poisoned")?;
    let total = if growing {
        view.snapshot
            .total_records
            .checked_add(records.len() as u64)
            .ok_or("RX record counter exhausted")?
    } else {
        owner.records().len() as u64
    };
    for record in records {
        if view.records.len() == view.capacity {
            view.records.pop_front();
        }
        view.records.push_back(record);
    }
    view.snapshot.total_records = total;
    view.snapshot.retained_records = view.records.len();
    view.snapshot.phase = Some(owner.state());
    view.snapshot.frames = owner.frames();
    if let Some(fault) = owner.first_fault() {
        view.snapshot
            .first_fault
            .get_or_insert_with(|| bounded(fault));
    }
    Ok(())
}
struct Journal<'a> {
    recording: Option<&'a mut RxSessionV2RecorderWorker>,
    growing: bool,
    producer: &'a mut Option<SegmentedRecordProducer>,
}
fn run<P, C>(
    settings: BackgroundRxSessionV2Settings,
    reservation: Arc<ConnectionReservation>,
    view: &Mutex<View>,
    (cancel, stop): (&AtomicBool, &AtomicBool),
    mut journal: Journal<'_>,
    factory: impl FnOnce() -> Result<P, String>,
    clock: C,
) -> Result<RxSessionV2Receipt, String>
where
    P: RxSessionV2Port,
    C: FnMut() -> u64,
{
    if cancel.load(Ordering::Acquire) {
        return Err("RX-v2 canceled before source open".into());
    }
    let mut owner = RxSessionV2Owner::open_reserved(
        reservation,
        settings.nonce,
        settings.nominal_bitrate_bps,
        settings.limits,
        factory,
        clock,
    )?;
    publish(
        &mut owner,
        view,
        journal.recording.as_deref_mut(),
        journal.growing,
        journal.producer,
    )?;
    loop {
        if cancel.load(Ordering::Acquire) {
            break;
        }
        if stop.load(Ordering::Acquire) && owner.state() == RxSessionV2State::Capturing {
            owner.request_stop();
            publish(
                &mut owner,
                view,
                journal.recording.as_deref_mut(),
                journal.growing,
                journal.producer,
            )?;
        }
        owner.poll();
        publish(
            &mut owner,
            view,
            journal.recording.as_deref_mut(),
            journal.growing,
            journal.producer,
        )?;
        if matches!(
            owner.state(),
            RxSessionV2State::Stopped | RxSessionV2State::Failed
        ) {
            break;
        }
        thread::park_timeout(Duration::from_millis(1));
    }
    Ok(owner.close())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checked_session_identity_never_wraps_or_reuses_zero() {
        let counter = AtomicU64::new(u64::MAX - 1);
        assert_eq!(next_session(&counter).unwrap(), u64::MAX - 1);
        assert!(next_session(&counter).is_err());
        assert!(next_session(&counter).is_err());
        assert_eq!(counter.load(Ordering::Relaxed), u64::MAX);
    }
    #[test]
    fn poisoned_views_refuse_instead_of_fabricating_empty_or_safe_state() {
        let view = Arc::new(Mutex::new(View {
            session: 1,
            capacity: 4,
            records: VecDeque::new(),
            snapshot: RxSessionV2LiveSnapshot {
                phase: None,
                frames: 0,
                closed: false,
                first_fault: None,
                total_records: 0,
                retained_records: 0,
            },
        }));
        let other = view.clone();
        let _ = thread::spawn(move || {
            let _guard = other.lock().unwrap();
            panic!("synthetic view poison");
        })
        .join();
        let h = RxSessionV2LiveHandle { view };
        assert!(h.snapshot().is_err());
        assert!(h.page(None, 1).is_err());
    }
}
