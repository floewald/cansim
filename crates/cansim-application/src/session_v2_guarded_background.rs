//! One worker around the bounded audited owner, never a second control policy.
use crate::{
    ConnectionReservation, GuardedAuditWorkerSnapshotV1, GuardedMotorSessionV2Owner,
    GuardedMotorSessionV2Snapshot, RxSessionV2Port, RxSessionV2Receipt, RxSessionV2Record,
    RxSessionV2RecorderHandle, RxSessionV2RecorderSnapshot, RxSessionV2RecorderWorker,
    RxSessionV2State,
};
use cansim_physical::GatewayRequestId;
use cansim_recording_local::{SegmentedRecordProducer, SegmentedTerminalCommitment};
use std::{
    collections::VecDeque,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread::{self, JoinHandle, Thread},
    time::Duration,
};

static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardedMotorSessionV2Selection {
    session: u64,
    revision: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardedMotorSessionV2Action {
    Arm,
    Target(u16),
    Disarm,
    CancelPending,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardedMotorSessionV2ActionResult {
    /// Intent staged in the audited owner, not persisted or dispatched yet.
    IntentStaged {
        request_id: GatewayRequestId,
    },
    PendingCanceled,
}
#[derive(Debug, Clone)]
pub struct GuardedMotorSessionV2LiveSnapshot {
    /// Constant-space history independent of raw/command display eviction.
    /// Deliberately outside `control`: readout changes cannot revise authority.
    pub motor_panel: crate::GuardedMotorPanelEvidence,
    pub selection: Option<GuardedMotorSessionV2Selection>,
    /// Historical only after closed; `armed=false` is not Disarm confirmation.
    pub control: GuardedMotorSessionV2Snapshot,
    pub closed: bool,
    pub worker_failure: Option<String>,
    pub total_records: u64,
    pub retained_records: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardedMotorSessionV2Cursor {
    session: u64,
    next: u64,
}
#[derive(Debug, Clone)]
pub struct GuardedMotorSessionV2LivePage {
    pub records: Vec<Arc<RxSessionV2Record>>,
    pub next: GuardedMotorSessionV2Cursor,
    /// Display eviction, not CAN/source loss or a recording omission.
    pub omitted_before_page: u64,
}
struct Request {
    selection: GuardedMotorSessionV2Selection,
    action: GuardedMotorSessionV2Action,
    result: SyncSender<Result<GuardedMotorSessionV2ActionResult, String>>,
}
struct View {
    session: u64,
    revision: u64,
    capacity: usize,
    admitted: u8,
    queued: Option<Request>,
    records: VecDeque<Arc<RxSessionV2Record>>,
    snapshot: GuardedMotorSessionV2LiveSnapshot,
}
struct Shared {
    view: Mutex<View>,
    shutdown: AtomicBool,
    stop: AtomicBool,
    recording_close: AtomicBool,
    drain_records: bool,
}
#[derive(Clone)]
pub struct GuardedMotorSessionV2Handle {
    shared: Arc<Shared>,
    wake: Thread,
}
impl GuardedMotorSessionV2Handle {
    pub fn snapshot(&self) -> Result<GuardedMotorSessionV2LiveSnapshot, String> {
        Ok(self
            .shared
            .view
            .lock()
            .map_err(|_| "guarded v2 view poisoned")?
            .snapshot
            .clone())
    }
    pub fn submit(
        &self,
        selection: GuardedMotorSessionV2Selection,
        action: GuardedMotorSessionV2Action,
    ) -> Result<Receiver<Result<GuardedMotorSessionV2ActionResult, String>>, String> {
        let mut v = self
            .shared
            .view
            .lock()
            .map_err(|_| "guarded v2 view poisoned")?;
        if v.snapshot.closed
            || self.shared.shutdown.load(Ordering::Acquire)
            || self.shared.stop.load(Ordering::Acquire)
            || v.snapshot.selection != Some(selection)
        {
            return Err("stale, foreign, stopping or closed guarded selection".into());
        }
        // Legacy finite starts keep their eight-admission contract. Repeating
        // starts retain only one mailbox/result sender, not a receipt history;
        // the audited owner's explicit cycle budget is their control bound.
        let finite = v.snapshot.control.cycle_limit == 1;
        if v.queued.is_some() || (finite && v.admitted == 8) {
            return Err("guarded mailbox full or finite request budget exhausted".into());
        }
        let (tx, rx) = mpsc::sync_channel(1);
        v.queued = Some(Request {
            selection,
            action,
            result: tx,
        });
        if finite {
            v.admitted += 1;
        }
        drop(v);
        self.wake.unpark();
        Ok(rx)
    }
    pub fn page(
        &self,
        cursor: Option<GuardedMotorSessionV2Cursor>,
        limit: usize,
    ) -> Result<GuardedMotorSessionV2LivePage, String> {
        if !(1..=256).contains(&limit) {
            return Err("page limit must be 1..256".into());
        }
        let v = self
            .shared
            .view
            .lock()
            .map_err(|_| "guarded v2 view poisoned")?;
        let requested = match cursor {
            None => 0,
            Some(c) if c.session == v.session && c.next <= v.snapshot.total_records => c.next,
            Some(_) => return Err("foreign or future guarded cursor".into()),
        };
        let first = v.snapshot.total_records - v.records.len() as u64;
        let start = requested.max(first);
        let records: Vec<_> = v
            .records
            .iter()
            .skip((start - first) as usize)
            .take(limit)
            .cloned()
            .collect();
        Ok(GuardedMotorSessionV2LivePage {
            next: GuardedMotorSessionV2Cursor {
                session: v.session,
                next: start + records.len() as u64,
            },
            records,
            omitted_before_page: start - requested,
        })
    }
    /// Deliberate capture Stop, not Disarm or source resource closure.
    pub fn request_capture_stop(&self) {
        self.shared.stop.store(true, Ordering::Release);
        self.wake.unpark();
    }
    /// Cannot preempt an owner operation already in progress, including writes.
    pub fn request_shutdown(&self) {
        self.shared.shutdown.store(true, Ordering::Release);
        self.wake.unpark();
    }
    /// Optional trace admission only: not capture Stop, Disarm or audit detach.
    /// Leaves a recoverable, unsealed prefix rather than a finalized interval.
    pub fn request_recording_close(&self) {
        self.shared.recording_close.store(true, Ordering::Release);
        self.wake.unpark();
    }
}
// Field order is intentional, including rejected attachment and failed spawn:
// close the source before dropping either potentially blocking storage owner.
struct Inputs<P: RxSessionV2Port, C: FnMut() -> u64> {
    owner: Option<GuardedMotorSessionV2Owner<P, C>>,
    reservation: Option<Arc<ConnectionReservation>>,
    recording: Option<RxSessionV2RecorderWorker>,
    producer: Option<SegmentedRecordProducer>,
    rolling_monitor: bool,
}
impl<P: RxSessionV2Port, C: FnMut() -> u64> Drop for Inputs<P, C> {
    fn drop(&mut self) {
        // This guard is also captured as a whole by spawn. On spawn failure,
        // release source AND outer lease before either storage destructor joins.
        if let Some(owner) = self.owner.as_mut() {
            owner.release_source_resources();
        }
        self.reservation.take();
    }
}
struct WorkerResult<P: RxSessionV2Port, C: FnMut() -> u64> {
    owner: GuardedMotorSessionV2Owner<P, C>,
    receipt: Option<RxSessionV2Receipt>,
    terminal: Option<SegmentedTerminalCommitment>,
    recording: Option<RxSessionV2RecorderWorker>,
    failure: Option<String>,
    reservation: Option<Arc<ConnectionReservation>>,
}
type WorkerOutcome<P, C> = Result<WorkerResult<P, C>, String>;
type WorkerJob<P, C> = Box<dyn FnOnce() -> WorkerOutcome<P, C> + Send>;
type WorkerJoin<P, C> = JoinHandle<WorkerOutcome<P, C>>;
pub struct BackgroundGuardedMotorSessionV2Owner<P: RxSessionV2Port, C: FnMut() -> u64> {
    handle: GuardedMotorSessionV2Handle,
    join: Option<JoinHandle<Result<WorkerResult<P, C>, String>>>,
    result: Option<WorkerResult<P, C>>,
    failure: Option<String>,
    recording_handle: Option<RxSessionV2RecorderHandle>,
}
impl<P: RxSessionV2Port + Send + 'static, C: FnMut() -> u64 + Send + 'static>
    BackgroundGuardedMotorSessionV2Owner<P, C>
{
    pub fn start(
        owner: GuardedMotorSessionV2Owner<P, C>,
        display_capacity: usize,
    ) -> Result<Self, String> {
        Self::start_inputs(
            Inputs {
                owner: Some(owner),
                reservation: None,
                recording: None,
                producer: None,
                rolling_monitor: false,
            },
            display_capacity,
        )
    }
    /// Rolling monitor with bounded display history and independently required
    /// command audit. No optional traffic recorder or whole-run raw receipt is
    /// retained; evicted observations cannot be reopened after this attachment.
    pub fn start_monitor(
        owner: GuardedMotorSessionV2Owner<P, C>,
        display_capacity: usize,
    ) -> Result<Self, String> {
        Self::start_inputs(
            Inputs {
                owner: Some(owner),
                reservation: None,
                recording: None,
                producer: None,
                rolling_monitor: true,
            },
            display_capacity,
        )
    }
    /// Caller must preflight storage before opening the source. Attachment is
    /// whole-attempt only, before any command, with matching declared provenance.
    /// A growing recorder drains settled traffic between operations; mandatory
    /// audit and the fixed control budget remain independent and bounded.
    pub fn start_recorded(
        owner: GuardedMotorSessionV2Owner<P, C>,
        display_capacity: usize,
        recording: RxSessionV2RecorderWorker,
    ) -> Result<Self, String> {
        Self::start_inputs(
            Inputs {
                owner: Some(owner),
                reservation: None,
                recording: Some(recording),
                producer: None,
                rolling_monitor: false,
            },
            display_capacity,
        )
    }
    fn start_inputs(inputs: Inputs<P, C>, display_capacity: usize) -> Result<Self, String> {
        Self::start_with_spawn(inputs, display_capacity, |job| {
            thread::Builder::new()
                .name("guarded-v2-owner".into())
                .spawn(job)
        })
    }
    fn start_with_spawn(
        mut inputs: Inputs<P, C>,
        display_capacity: usize,
        spawn: impl FnOnce(WorkerJob<P, C>) -> std::io::Result<WorkerJoin<P, C>>,
    ) -> Result<Self, String> {
        let owner = inputs.owner.as_ref().expect("start owns source");
        if !(1..=8192).contains(&display_capacity) {
            return Err("display capacity must be 1..8192".into());
        }
        inputs.reservation = Some(
            owner
                .reservation()
                .ok_or("guarded source is already closed")?,
        );
        if owner.snapshot().source_state != Some(RxSessionV2State::Capturing) {
            return Err("guarded background requires Capturing source".into());
        }
        if let Some(recording) = &inputs.recording {
            if !recording.is_fresh()?
                || !owner.snapshot().commands.is_empty()
                || owner.snapshot().pending.is_some()
            {
                return Err("guarded trace requires fresh storage before any command".into());
            }
            if recording.source() != Some(owner.audit_status()?.context.source) {
                return Err("guarded trace provenance does not match required audit".into());
            }
        }
        let recording_handle = inputs
            .recording
            .as_ref()
            .map(RxSessionV2RecorderWorker::handle);
        inputs.producer = inputs.recording.as_mut().and_then(|r| r.take_producer());
        let session = NEXT_SESSION
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| "guarded session IDs exhausted")?;
        let shared = Arc::new(Shared {
            view: Mutex::new(View {
                session,
                revision: 1,
                capacity: display_capacity,
                admitted: 0,
                queued: None,
                records: VecDeque::new(),
                snapshot: GuardedMotorSessionV2LiveSnapshot {
                    motor_panel: crate::GuardedMotorPanelEvidence::default(),
                    selection: Some(GuardedMotorSessionV2Selection {
                        session,
                        revision: 1,
                    }),
                    control: owner.snapshot(),
                    closed: false,
                    worker_failure: None,
                    total_records: 0,
                    retained_records: 0,
                },
            }),
            shutdown: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            recording_close: AtomicBool::new(false),
            // Fixed by attachment, not subsequent optional-storage health. The
            // finite compatibility APIs still retain their whole raw receipt.
            drain_records: inputs.rolling_monitor
                || inputs.recording.as_ref().is_some_and(|r| r.is_growing()),
        });
        publish(
            inputs.owner.as_mut().expect("start owns source"),
            &shared,
            inputs.recording.as_mut(),
            &mut inputs.producer,
        )?;
        let worker = shared.clone();
        let join = spawn(Box::new(move || {
            // Borrow across the unwind boundary: do not let run's stack
            // destructor join slow audit storage before Closed is published.
            // A taken request's sender disconnects: outcome is uncertain, not
            // a fabricated refusal that could make the caller retry it.
            let mut inputs = inputs;
            let (mut failure, inspect_source_failure) = match catch_unwind(AssertUnwindSafe(|| {
                run(
                    inputs.owner.as_mut().expect("worker owns source"),
                    &worker,
                    &mut inputs.recording,
                    &mut inputs.producer,
                )
            })) {
                Ok(Ok(source_failed)) => (None, source_failed),
                Ok(Err(e)) => (Some(e), false),
                Err(_) => (
                    Some("guarded v2 worker panicked; command completion uncertain".into()),
                    false,
                ),
            };
            let receipt = match catch_unwind(AssertUnwindSafe(|| {
                let owner = inputs.owner.as_mut().expect("worker owns source");
                if inspect_source_failure {
                    owner.close_failed_source_with_diagnostics()
                } else {
                    owner.close_source()
                }
            })) {
                Ok(receipt) => receipt,
                Err(_) => {
                    failure.get_or_insert(
                        "guarded source closure panicked; completion uncertain".into(),
                    );
                    None
                }
            };
            if let Ok(mut v) = worker.view.lock() {
                v.snapshot.control = inputs
                    .owner
                    .as_ref()
                    .expect("worker owns source")
                    .snapshot();
            }
            if receipt.is_none() {
                failure.get_or_insert("guarded source receipt unavailable".into());
            }
            // A panic may leave an unpublished batch even when closure returns
            // a summary. Never seal that partial prefix as the whole attempt.
            let terminal = if failure.is_none() {
                if let (Some(receipt), Some(producer)) = (&receipt, inputs.producer.take()) {
                    match producer.close(receipt.summary()) {
                        Ok(terminal) => Some(terminal),
                        Err(e) => {
                            if let Some(r) = inputs.recording.as_mut() {
                                r.fail_recording(&e.to_string());
                            }
                            None
                        }
                    }
                } else {
                    None
                }
            } else {
                None
            };
            close_view(&worker, failure.as_deref());
            // Return storage ownership even after a source fault. Source
            // join/release must never wait for optional storage to finish.
            Ok(WorkerResult {
                owner: inputs.owner.take().expect("worker owns source"),
                receipt,
                terminal,
                recording: inputs.recording.take(),
                failure,
                reservation: inputs.reservation.take(),
            })
        }))
        .map_err(|e| format!("guarded worker spawn failed: {e}"))?;
        let handle = GuardedMotorSessionV2Handle {
            shared,
            wake: join.thread().clone(),
        };
        Ok(Self {
            handle,
            join: Some(join),
            result: None,
            failure: None,
            recording_handle,
        })
    }
}
// Lifecycle methods do not need Send bounds; Drop must use the same close path.
impl<P: RxSessionV2Port, C: FnMut() -> u64> BackgroundGuardedMotorSessionV2Owner<P, C> {
    pub fn handle(&self) -> GuardedMotorSessionV2Handle {
        self.handle.clone()
    }
    pub fn close(&mut self) -> Result<(), String> {
        self.handle.request_shutdown();
        if let Some(join) = self.join.take() {
            match join.join() {
                Ok(Ok(mut result)) => {
                    result.reservation.take();
                    self.failure = result.failure.clone();
                    self.result = Some(result);
                }
                Ok(Err(e)) => self.failure = Some(e),
                Err(_) => {
                    self.failure = Some("guarded worker unavailable; completion uncertain".into())
                }
            }
            // Source closed on worker return/unwind; only now release outer lease.
        }
        self.failure.clone().map_or(Ok(()), Err)
    }
    /// Rolling monitors and growing attachments return the actual summary with
    /// an empty records Vec. Only recorded traffic can be reopened from disk;
    /// display eviction is not a saved history. Legacy finite starts retain it.
    pub fn receipt(&self) -> Option<&RxSessionV2Receipt> {
        self.result.as_ref().and_then(|r| r.receipt.as_ref())
    }
    pub fn recording_handle(&self) -> Option<RxSessionV2RecorderHandle> {
        self.recording_handle.clone()
    }
    pub fn finish_recording(&mut self) -> Result<RxSessionV2RecorderSnapshot, String> {
        if self.join.is_some() || self.failure.is_some() {
            return Err("join a successful guarded source before recording finish".into());
        }
        let result = self
            .result
            .as_mut()
            .ok_or("closed guarded owner unavailable")?;
        if self.handle.shared.recording_close.load(Ordering::Acquire) {
            if let Some(recording) = result.recording.as_mut() {
                recording.close_submission()?;
            }
            return Err("optional trace admission was explicitly closed".into());
        }
        let recording = result.recording.as_mut().ok_or("no optional recording")?;
        if recording.is_growing() {
            recording.finish_growing(
                result
                    .terminal
                    .take()
                    .ok_or("source commitment unavailable")?,
            )
        } else {
            recording.finish(result.receipt.clone().ok_or("source receipt unavailable")?)
        }
    }
    pub fn close_recording(&mut self) -> Result<RxSessionV2RecorderSnapshot, String> {
        if self.join.is_some() {
            return Err("join guarded source before storage join".into());
        }
        self.result
            .as_mut()
            .ok_or("closed guarded owner unavailable")?
            .recording
            .as_mut()
            .ok_or("no optional recording")?
            .close()
    }
    pub fn finish_audit(&mut self) -> Result<GuardedAuditWorkerSnapshotV1, String> {
        if self.join.is_some() {
            return Err("close/join guarded source before audit finish".into());
        }
        let owner = &mut self
            .result
            .as_mut()
            .ok_or("closed guarded owner unavailable")?
            .owner;
        let result = owner.finish_audit();
        // Finish may discover storage failure. Publish its real audit gap
        // after I/O, without reviving a live selection on this closed view.
        if let Ok(mut v) = self.handle.shared.view.lock() {
            v.snapshot.control = owner.snapshot();
        }
        result
    }
}
impl<P: RxSessionV2Port, C: FnMut() -> u64> Drop for BackgroundGuardedMotorSessionV2Owner<P, C> {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
fn semantic(mut value: GuardedMotorSessionV2Snapshot) -> GuardedMotorSessionV2Snapshot {
    // Persistence accounting is passive metadata. Only the resulting can_*
    // eligibility may revoke authority; an unrelated outcome ACK must not
    // invalidate a displayed Disarm selection while it waits in the mailbox.
    value.coalesced_audit_evidence = 0;
    value.audit_remaining_bytes = None;
    value.control_budget_reached = false;
    value
}
fn publish<P: RxSessionV2Port, C: FnMut() -> u64>(
    owner: &mut GuardedMotorSessionV2Owner<P, C>,
    shared: &Shared,
    mut recording: Option<&mut RxSessionV2RecorderWorker>,
    producer: &mut Option<SegmentedRecordProducer>,
) -> Result<(), String> {
    let control = owner.snapshot();
    // Drain only between complete owner operations, including pending writes.
    // Keep doing so without a recorder or after trace failure/limit/close:
    // optional storage must not impose a finite raw-history stop on control.
    let records: Vec<_> = if shared.drain_records {
        owner
            .drain_settled_records()
            .into_iter()
            .map(Arc::new)
            .collect()
    } else {
        let start = shared
            .view
            .lock()
            .map_err(|_| "guarded v2 view poisoned")?
            .snapshot
            .total_records as usize;
        owner.source_records()[start..]
            .iter()
            .cloned()
            .map(Arc::new)
            .collect()
    };
    if let Some(recording) = recording.as_mut() {
        if shared.recording_close.load(Ordering::Acquire) {
            let _ = recording.close_submission();
        }
        // Original settled prefix, before cache eviction. Optional storage
        // refusal stays in its own health; required audit remains authoritative.
        for record in &records {
            if let Some(p) = producer.as_mut()
                && let Err(e) = p.observe(record)
            {
                recording.fail_recording(&e.to_string());
                *producer = None;
            }
            let _ = recording.submit(Arc::clone(record));
        }
    }
    let mut v = shared.view.lock().map_err(|_| "guarded v2 view poisoned")?;
    if semantic(control.clone()) != semantic(v.snapshot.control.clone()) {
        v.revision = v
            .revision
            .checked_add(1)
            .ok_or("guarded authority revision exhausted")?;
    }
    let total = if shared.drain_records {
        v.snapshot
            .total_records
            .checked_add(records.len() as u64)
            .ok_or("guarded record counter exhausted")?
    } else {
        owner.source_records().len() as u64
    };
    let first = total - records.len() as u64;
    // Publish staged intent and its control snapshot atomically. The pending
    // command is prepared by the owner, not inferred from a queued UI action;
    // repeats preserve the same request/time and non-targets leave history.
    if let Some(request_id) = control.pending
        && let Some(command) = control
            .commands
            .iter()
            .find(|command| command.request_id == request_id)
    {
        v.snapshot
            .motor_panel
            .staged(owner.presentation_scope(), *command);
    }
    for (offset, r) in records.into_iter().enumerate() {
        // Observe original settled input before eviction, even when no UI is
        // mounted and optional recording is absent/closed/failed.
        v.snapshot
            .motor_panel
            .observe(owner.presentation_scope(), first + offset as u64, &r);
        if v.records.len() == v.capacity {
            v.records.pop_front();
        }
        v.records.push_back(r);
    }
    v.snapshot.total_records = total;
    v.snapshot.retained_records = v.records.len();
    v.snapshot.control = control;
    v.snapshot.selection = Some(GuardedMotorSessionV2Selection {
        session: v.session,
        revision: v.revision,
    });
    Ok(())
}
fn close_view(shared: &Shared, error: Option<&str>) {
    if let Ok(mut v) = shared.view.lock() {
        // Closure and queued settlement use one lock, so late admission cannot
        // sneak in after the queue was drained. No I/O or wait holds this lock.
        v.snapshot.closed = true;
        v.snapshot.selection = None;
        v.snapshot.control.armed = false;
        v.snapshot.control.can_arm = false;
        v.snapshot.control.can_target = false;
        v.snapshot.control.can_disarm = false;
        v.snapshot.control.source_state = None;
        if let Some(e) = error {
            v.snapshot.worker_failure = Some(e.chars().take(256).collect());
        }
        if let Some(q) = v.queued.take() {
            let _ = q
                .result
                .try_send(Err("guarded source closed before staging request".into()));
        }
    }
}
fn run<P: RxSessionV2Port, C: FnMut() -> u64>(
    owner: &mut GuardedMotorSessionV2Owner<P, C>,
    shared: &Shared,
    recording: &mut Option<RxSessionV2RecorderWorker>,
    producer: &mut Option<SegmentedRecordProducer>,
) -> Result<bool, String> {
    loop {
        if shared.shutdown.load(Ordering::Acquire) {
            break;
        }
        if shared.stop.load(Ordering::Acquire) {
            owner.request_stop();
        }
        owner.poll();
        publish(owner, shared, recording.as_mut(), producer)?;
        // A completed failing poll wins over concurrent ordinary shutdown.
        // Earlier shutdown, publish errors and panic never enter this lane.
        if owner.snapshot().source_state == Some(RxSessionV2State::Failed) {
            return Ok(true);
        }
        if shared.shutdown.load(Ordering::Acquire)
            || matches!(
                owner.snapshot().source_state,
                Some(RxSessionV2State::Stopped | RxSessionV2State::Failed)
            )
        {
            break;
        }
        let queued = {
            let mut v = shared.view.lock().map_err(|_| "guarded v2 view poisoned")?;
            v.queued.take().map(|q| {
                let valid = v.snapshot.selection == Some(q.selection)
                    && !shared.stop.load(Ordering::Acquire);
                (q, valid)
            })
        };
        if let Some((q, valid)) = queued {
            let result = if !valid || shared.shutdown.load(Ordering::Acquire) {
                Err("guarded selection changed before staging".into())
            } else {
                match q.action {
                    GuardedMotorSessionV2Action::Arm => owner.request_arm(),
                    GuardedMotorSessionV2Action::Target(t) => owner.request_target(t),
                    GuardedMotorSessionV2Action::Disarm => owner.request_disarm(),
                    GuardedMotorSessionV2Action::CancelPending => owner.cancel_pending(),
                }
                .map(|()| match q.action {
                    GuardedMotorSessionV2Action::CancelPending => {
                        GuardedMotorSessionV2ActionResult::PendingCanceled
                    }
                    _ => {
                        let request_id = owner
                            .snapshot()
                            .pending
                            .expect("successful staging has request identity");
                        GuardedMotorSessionV2ActionResult::IntentStaged { request_id }
                    }
                })
            };
            publish(owner, shared, recording.as_mut(), producer)?;
            let _ = q.result.try_send(result);
        }
        thread::park_timeout(Duration::from_millis(1));
    }
    Ok(false)
}

#[cfg(test)]
mod startup_tests {
    use super::*;
    use crate::*;
    use cansim_physical::{
        gateway_packet_v2::GatewayPacketV2Codec, gateway_session_payload_v2::SessionPayloadV2,
    };

    #[test]
    fn audit_byte_accounting_is_not_selection_authority_but_eligibility_is() {
        let before = GuardedMotorSessionV2Snapshot {
            target_policy: crate::GuardedMotorTargetPolicyV2::DisconnectedFixture,
            source_state: Some(RxSessionV2State::Capturing),
            commands: vec![],
            cycles_started: 0,
            cycle_limit: 32,
            audit_growing: true,
            audit_remaining_bytes: Some(30000),
            control_budget_reached: false,
            commands_omitted: 0,
            can_arm: true,
            can_target: false,
            can_disarm: false,
            pending: None,
            armed: false,
            disarm_confirmed: false,
            grant_host_deadline_us: None,
            first_fault: None,
            audit_failure: None,
            audit_gap: false,
            coalesced_audit_evidence: 0,
        };
        let mut accounting = before.clone();
        accounting.audit_remaining_bytes = Some(10000);
        accounting.control_budget_reached = true;
        assert_eq!(semantic(before.clone()), semantic(accounting.clone()));
        accounting.can_arm = false;
        assert_ne!(semantic(before), semantic(accounting));
    }

    fn vector(text: &str, key: &str) -> Vec<u8> {
        let hex = text
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{key} ")))
            .unwrap();
        hex.as_bytes()
            .chunks_exact(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect()
    }
    struct Port {
        ready: VecDeque<u8>,
        closed: Arc<AtomicBool>,
    }
    impl Drop for Port {
        fn drop(&mut self) {
            self.closed.store(true, Ordering::SeqCst);
        }
    }
    impl RxSessionV2Port for Port {
        fn write_frame(&mut self, b: &[u8]) -> Result<(), String> {
            let packet = GatewayPacketV2Codec::decode_framed(b).unwrap();
            let bytes = match SessionPayloadV2::decode(&packet).unwrap() {
                SessionPayloadV2::Discover => vector(
                    include_str!("../../../hil/fixtures/session-v2-rx-cli.hex"),
                    "read.0",
                ),
                SessionPayloadV2::Start(_) => vector(
                    include_str!("../../../hil/fixtures/gateway-guarded-runtime-v2.hex"),
                    "mixed.0",
                ),
                _ => panic!("startup test never commands"),
            };
            self.ready.extend(bytes);
            Ok(())
        }
        fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
            let n = b.len().min(self.ready.len());
            for byte in &mut b[..n] {
                *byte = self.ready.pop_front().unwrap();
            }
            Ok(n)
        }
    }
    struct BlockedTrace {
        inner: RxSessionV2Recording,
        entered: SyncSender<()>,
        release: Receiver<()>,
    }
    impl RxSessionV2RecordingSink for BlockedTrace {
        fn source(&self) -> Option<RxSessionV2ArchiveSource> {
            Some(self.inner.source())
        }
        fn is_fresh(&self) -> bool {
            self.inner.is_fresh()
        }
        fn append(&mut self, r: &RxSessionV2Record) -> Result<(), String> {
            self.entered.try_send(()).ok();
            self.release.recv_timeout(Duration::from_secs(30)).ok();
            self.inner.append(r).map_err(|e| e.to_string())
        }
        fn finish(&mut self, r: &RxSessionV2Receipt) -> Result<(), String> {
            self.inner.finish(r).map_err(|e| e.to_string())
        }
    }
    #[test]
    fn failed_spawn_releases_port_and_outer_lease_before_blocked_trace_drop() {
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let closed = Arc::new(AtomicBool::new(false));
        let mut rx = RxSessionV2Owner::open_guarded_observer(
            &registry,
            [0x11; 16],
            500000,
            RxSessionV2Limits::default(),
            || {
                Ok(Port {
                    ready: VecDeque::new(),
                    closed: closed.clone(),
                })
            },
            (|| 1000u64) as fn() -> u64,
        )
        .unwrap();
        for _ in 0..8 {
            rx.poll();
            if rx.state() == RxSessionV2State::Capturing {
                break;
            }
        }
        let ready=rx.records().iter().find_map(|r|match r {
            RxSessionV2Record::Admission(a)=>match a.classification {
                cansim_physical::gateway_capture_admission_v2::CaptureAdmissionKindV2::Ready{value,..}=>Some(value),_=>None},_=>None}).unwrap();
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
        let path = std::env::temp_dir().join(format!(
            "cansim-failed-guarded-spawn-{}.audit",
            std::process::id()
        ));
        let audit = GuardedAuditWorkerV1::start(
            32,
            GuardedAuditRecordingV1::create(&path, context).unwrap(),
        )
        .unwrap();
        let owner = GuardedMotorSessionV2Owner::attach(rx, audit).unwrap();
        let (entered, observed) = mpsc::sync_channel(1);
        let (release, wait) = mpsc::sync_channel(1);
        let trace = RxSessionV2RecorderWorker::start(
            256,
            BlockedTrace {
                inner: RxSessionV2Recording::create(path.with_extension("csrs"), context.source)
                    .unwrap(),
                entered,
                release: wait,
            },
        )
        .unwrap();
        let join = thread::spawn(move || {
            BackgroundGuardedMotorSessionV2Owner::start_with_spawn(
                Inputs {
                    owner: Some(owner),
                    reservation: None,
                    recording: Some(trace),
                    producer: None,
                    rolling_monitor: false,
                },
                2,
                |job| {
                    drop(job);
                    Err(std::io::Error::other("injected OS spawn failure"))
                },
            )
            .is_err()
        });
        // Drop the sender on unwind too: release all drain waits, not just one.
        observed.recv_timeout(Duration::from_secs(5)).unwrap();
        let until = std::time::Instant::now() + Duration::from_secs(5);
        while !closed.load(Ordering::SeqCst) && std::time::Instant::now() < until {
            thread::yield_now();
        }
        let released = loop {
            if let Ok(lease) = registry.claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "failed spawn closed",
            ) {
                break Some(lease);
            }
            if std::time::Instant::now() >= until {
                break None;
            }
            thread::yield_now();
        };
        let source_closed = closed.load(Ordering::SeqCst);
        let still_blocked = !join.is_finished();
        drop(release);
        assert!(join.join().unwrap());
        assert!(source_closed && still_blocked);
        assert!(released.is_some());
    }
}
