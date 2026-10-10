//! Receive ownership independent of presentation; no serial or transmit API.

use crate::{
    FinitePhysicalRecordingWorkspace, FiniteRecordingWorkspaceError, PhysicalRecordingAttemptId,
    PhysicalRecordingAttemptSnapshot, PhysicalStreamCaptureState, PhysicalStreamRecordingAnalysis,
    PhysicalStreamSourceFailure, RecordingStorageSettings,
};
use cansim_physical::{HostReceiptTimeUs, PhysicalGatewayEvent, PhysicalHistorySource};
use std::collections::BTreeMap;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicBool, Ordering},
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const MAX_BACKGROUND_RECORDING_BATCH: usize = 256;

/// An inward-owned, receive-only port. Implementations must bound blocking
/// polls (target <=50 ms) and batches. Empty means idle, never source completion.
pub trait PhysicalRecordingSource: Send + 'static {
    fn poll(
        &mut self,
        received_at: HostReceiptTimeUs,
    ) -> Result<Vec<PhysicalGatewayEvent>, PhysicalRecordingSourceError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalRecordingSourceError {
    pub stage: PhysicalStreamSourceFailure,
    detail: String,
}
impl PhysicalRecordingSourceError {
    pub fn new(stage: PhysicalStreamSourceFailure, detail: impl Into<String>) -> Self {
        let mut detail = detail.into();
        // Only bounded diagnostic metadata is retained, never an arbitrary log.
        let mut end = detail.len().min(1024);
        while !detail.is_char_boundary(end) {
            end -= 1;
        }
        detail.truncate(end);
        Self { stage, detail }
    }
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}
impl fmt::Display for PhysicalRecordingSourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.stage, self.detail)
    }
}
impl std::error::Error for PhysicalRecordingSourceError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackgroundRecordingSnapshot {
    pub recording: PhysicalRecordingAttemptSnapshot,
    /// Lease retained until explicit Stop joins, not connection/capability proof.
    pub worker_join_pending: bool,
    pub source_failure: Option<PhysicalRecordingSourceError>,
}

struct Shared {
    workspace: FinitePhysicalRecordingWorkspace,
    failures: BTreeMap<PhysicalRecordingAttemptId, PhysicalRecordingSourceError>,
}
struct WorkerLease {
    id: PhysicalRecordingAttemptId,
    cancel: Arc<AtomicBool>,
    join: JoinHandle<()>,
}

/// One low-rate receive owner. The private workspace cannot be mutated around
/// the worker lease by a window or an independent coordinator.
pub struct BackgroundPhysicalRecordingOwner {
    shared: Arc<Mutex<Shared>>,
    worker: Option<WorkerLease>,
}
impl BackgroundPhysicalRecordingOwner {
    pub fn new(namespace: impl Into<String>) -> Result<Self, BackgroundRecordingError> {
        Ok(Self {
            shared: Arc::new(Mutex::new(Shared {
                workspace: FinitePhysicalRecordingWorkspace::new(namespace)?,
                failures: BTreeMap::new(),
            })),
            worker: None,
        })
    }

    /// Create storage before asking the host factory to open a source. A receipt
    /// means the attempt exists, not that opening or the handshake succeeded.
    pub fn start<S: PhysicalRecordingSource>(
        &mut self,
        settings: &RecordingStorageSettings,
        source: PhysicalHistorySource,
        factory: impl FnOnce() -> Result<S, PhysicalRecordingSourceError> + Send + 'static,
    ) -> Result<BackgroundRecordingSnapshot, BackgroundRecordingError> {
        if self.worker.is_some() {
            return Err(BackgroundRecordingError::WorkerStillOwned);
        }
        let receipt = lock(&self.shared)?.workspace.start(settings, source)?;
        let id = receipt.id();
        let shared = self.shared.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let spawned = thread::Builder::new()
            .name(format!("cansim-recording-{}", id.value()))
            .spawn(move || {
                // Panic is terminal, never a retry. Unwind closes the source;
                // a poisoned storage lock remains unavailable, not recovered.
                if catch_unwind(AssertUnwindSafe(|| {
                    receive(shared.clone(), id, &worker_cancel, factory)
                }))
                .is_err()
                {
                    note_source_failure(
                        &shared,
                        id,
                        PhysicalRecordingSourceError::new(
                            PhysicalStreamSourceFailure::Worker,
                            "background recording worker panicked",
                        ),
                    );
                }
            });
        match spawned {
            Ok(join) => self.worker = Some(WorkerLease { id, cancel, join }),
            Err(error) => note_source_failure(
                &self.shared,
                id,
                PhysicalRecordingSourceError::new(
                    PhysicalStreamSourceFailure::Worker,
                    format!("cannot create recording worker: {error}"),
                ),
            ),
        }
        self.status(id)
    }

    pub fn status(
        &self,
        id: PhysicalRecordingAttemptId,
    ) -> Result<BackgroundRecordingSnapshot, BackgroundRecordingError> {
        let shared = lock(&self.shared)?;
        Ok(BackgroundRecordingSnapshot {
            recording: shared.workspace.status(id)?,
            worker_join_pending: self.owns_worker(id),
            source_failure: shared.failures.get(&id).cloned(),
        })
    }

    pub fn list(&self) -> Result<Vec<BackgroundRecordingSnapshot>, BackgroundRecordingError> {
        let shared = lock(&self.shared)?;
        Ok(shared
            .workspace
            .list()
            .into_iter()
            .map(|recording| {
                let id = recording.id();
                BackgroundRecordingSnapshot {
                    recording,
                    worker_join_pending: self.owns_worker(id),
                    source_failure: shared.failures.get(&id).cloned(),
                }
            })
            .collect())
    }

    /// Joins outside the storage lock: the worker must be able to persist its
    /// in-flight batch and release its source before intake becomes Stopped.
    pub fn stop(
        &mut self,
        id: PhysicalRecordingAttemptId,
    ) -> Result<BackgroundRecordingSnapshot, BackgroundRecordingError> {
        self.status(id)?; // Foreign handles cannot signal this owner's worker.
        if self.owns_worker(id) {
            self.join_worker();
            let mut shared = lock(&self.shared)?;
            if shared.workspace.status(id)?.health().state == PhysicalStreamCaptureState::Capturing
            {
                shared.workspace.stop(id)?;
            }
        } else {
            return Err(BackgroundRecordingError::IntakeNotStopped);
        }
        self.status(id)
    }

    pub fn finish(
        &mut self,
        id: PhysicalRecordingAttemptId,
    ) -> Result<BackgroundRecordingSnapshot, BackgroundRecordingError> {
        self.require_released(id)?;
        let mut shared = lock(&self.shared)?;
        if shared.workspace.status(id)?.health().state != PhysicalStreamCaptureState::Stopped {
            return Err(BackgroundRecordingError::IntakeNotStopped);
        }
        shared.workspace.finish(id)?;
        drop(shared);
        self.status(id)
    }

    pub fn reopen(
        &self,
        id: PhysicalRecordingAttemptId,
    ) -> Result<PhysicalStreamRecordingAnalysis, BackgroundRecordingError> {
        self.require_released(id)?;
        Ok(lock(&self.shared)?.workspace.open_analysis(id)?)
    }

    pub fn forget(
        &mut self,
        id: PhysicalRecordingAttemptId,
    ) -> Result<(), BackgroundRecordingError> {
        self.require_released(id)?;
        let mut shared = lock(&self.shared)?;
        shared.workspace.forget(id)?;
        shared.failures.remove(&id);
        Ok(())
    }

    fn owns_worker(&self, id: PhysicalRecordingAttemptId) -> bool {
        self.worker.as_ref().is_some_and(|worker| worker.id == id)
    }
    fn require_released(
        &self,
        id: PhysicalRecordingAttemptId,
    ) -> Result<(), BackgroundRecordingError> {
        self.status(id)?;
        if self.owns_worker(id) {
            Err(BackgroundRecordingError::WorkerStillOwned)
        } else {
            Ok(())
        }
    }
    fn join_worker(&mut self) {
        if let Some(worker) = self.worker.take() {
            worker.cancel.store(true, Ordering::Release);
            worker.join.thread().unpark();
            if worker.join.join().is_err() {
                note_source_failure(
                    &self.shared,
                    worker.id,
                    PhysicalRecordingSourceError::new(
                        PhysicalStreamSourceFailure::Worker,
                        "background recording worker failed during shutdown",
                    ),
                );
            }
        }
    }
}

impl Drop for BackgroundPhysicalRecordingOwner {
    fn drop(&mut self) {
        // No Stop/Finish here: abandoned files must remain unclean, even when
        // their last append succeeded. Only worker/source ownership is closed.
        self.join_worker();
    }
}

fn lock(shared: &Mutex<Shared>) -> Result<MutexGuard<'_, Shared>, BackgroundRecordingError> {
    shared
        .lock()
        .map_err(|_| BackgroundRecordingError::Poisoned)
}

fn note_source_failure(
    shared: &Mutex<Shared>,
    id: PhysicalRecordingAttemptId,
    error: PhysicalRecordingSourceError,
) {
    if let Ok(mut shared) = lock(shared) {
        // Ignore refused relabeling; an earlier admission/writer uncertainty
        // remains the first cause and no secondary source detail replaces it.
        if shared.workspace.fail_source(id, error.stage).is_ok() {
            shared.failures.insert(id, error);
        }
    }
}

fn receive<S: PhysicalRecordingSource>(
    shared: Arc<Mutex<Shared>>,
    id: PhysicalRecordingAttemptId,
    cancel: &AtomicBool,
    factory: impl FnOnce() -> Result<S, PhysicalRecordingSourceError>,
) {
    // A cancelled-before-open attempt needs no hardware action.
    if cancel.load(Ordering::Acquire) {
        return;
    }
    let started = Instant::now();
    let mut source = match factory() {
        Ok(source) => source,
        Err(error) => {
            note_source_failure(&shared, id, error);
            return;
        }
    };
    while !cancel.load(Ordering::Acquire) {
        let time = HostReceiptTimeUs::new(
            u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX),
        );
        let events = match source.poll(time) {
            Ok(events) => events,
            Err(error) => {
                note_source_failure(&shared, id, error);
                return;
            }
        };
        if events.len() > MAX_BACKGROUND_RECORDING_BATCH {
            note_source_failure(
                &shared,
                id,
                PhysicalRecordingSourceError::new(
                    PhysicalStreamSourceFailure::Worker,
                    "source exceeded the bounded recording batch contract",
                ),
            );
            return;
        }
        if events.is_empty() {
            // Idle sources cannot busy-spin; Stop unparks this pacing wait.
            thread::park_timeout(Duration::from_millis(5));
        }
        for event in events {
            match lock(&shared) {
                Ok(mut shared) => {
                    // A refusal already latches application health. Do not
                    // consume later batch events, retry, or invent source loss.
                    if shared.workspace.record(id, event).is_err() {
                        return;
                    }
                }
                Err(_) => return,
            }
        }
    }
    // Source Drop runs before join returns; no finalization on this thread.
}

#[derive(Debug)]
pub enum BackgroundRecordingError {
    Workspace(FiniteRecordingWorkspaceError),
    WorkerStillOwned,
    IntakeNotStopped,
    Poisoned,
}
impl From<FiniteRecordingWorkspaceError> for BackgroundRecordingError {
    fn from(value: FiniteRecordingWorkspaceError) -> Self {
        Self::Workspace(value)
    }
}
impl fmt::Display for BackgroundRecordingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Workspace(error) => error.fmt(f),
            Self::WorkerStillOwned => {
                f.write_str("Stop and join the recording source before this operation")
            }
            Self::IntakeNotStopped => f.write_str("explicit Stop is required before finalization"),
            Self::Poisoned => {
                f.write_str("background recording state poisoned; completion is not established")
            }
        }
    }
}
impl std::error::Error for BackgroundRecordingError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::development_physical_motor_bench_events;
    use cansim_core::AdapterId;
    use cansim_physical::PhysicalChannelId;
    use std::sync::mpsc;

    struct InFlightSource {
        flag: mpsc::Receiver<Arc<AtomicBool>>,
        entered: mpsc::Sender<()>,
        closed: Arc<AtomicBool>,
    }
    impl PhysicalRecordingSource for InFlightSource {
        fn poll(
            &mut self,
            _time: HostReceiptTimeUs,
        ) -> Result<Vec<PhysicalGatewayEvent>, PhysicalRecordingSourceError> {
            self.entered.send(()).unwrap();
            let cancel = self.flag.recv_timeout(Duration::from_secs(5)).unwrap();
            // A cancellation flag, not a sleep, establishes the decisive
            // ordering: this batch returns only after Stop has requested exit.
            let deadline = Instant::now() + Duration::from_secs(5);
            while !cancel.load(Ordering::Acquire) {
                assert!(
                    Instant::now() < deadline,
                    "Stop never signalled cancellation"
                );
                thread::yield_now();
            }
            Ok(development_physical_motor_bench_events().to_vec())
        }
    }
    impl Drop for InFlightSource {
        fn drop(&mut self) {
            self.closed.store(true, Ordering::Release);
        }
    }

    #[test]
    fn stop_drains_the_returned_in_flight_batch_before_closing_intake() {
        let path = std::env::temp_dir().join(format!(
            "cansim-in-flight-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let settings = RecordingStorageSettings::resolve(path.clone(), None).unwrap();
        let mut owner = BackgroundPhysicalRecordingOwner::new("in_flight").unwrap();
        let (flag_tx, flag_rx) = mpsc::channel();
        let (entered_tx, entered_rx) = mpsc::channel();
        let closed = Arc::new(AtomicBool::new(false));
        let source = InFlightSource {
            flag: flag_rx,
            entered: entered_tx,
            closed: closed.clone(),
        };
        let id = owner
            .start(
                &settings,
                PhysicalHistorySource::FakeGatewayTest {
                    adapter: AdapterId::new(1),
                    channel: PhysicalChannelId::new(0),
                },
                || Ok(source),
            )
            .unwrap()
            .recording
            .id();
        entered_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        flag_tx
            .send(owner.worker.as_ref().unwrap().cancel.clone())
            .unwrap();
        let stopped = owner.stop(id).unwrap();
        assert!(closed.load(Ordering::Acquire));
        assert_eq!(
            stopped.recording.health().state,
            PhysicalStreamCaptureState::Stopped
        );
        assert_eq!(
            stopped.recording.health().coordinator.sink_accepted_facts,
            4
        );
        assert_eq!(owner.reopen(id).unwrap().facts().len(), 4);
        owner.finish(id).unwrap();
        drop(owner);
        std::fs::remove_dir_all(path).unwrap();
    }
}
