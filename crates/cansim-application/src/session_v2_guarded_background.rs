//! One worker around the existing finite audited owner, never a second policy.
use crate::{
    ConnectionReservation, GuardedAuditWorkerSnapshotV1, GuardedMotorSessionV2Owner,
    GuardedMotorSessionV2Snapshot, RxSessionV2Port, RxSessionV2Receipt, RxSessionV2Record,
    RxSessionV2State,
};
use cansim_physical::GatewayRequestId;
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
        if v.queued.is_some() || v.admitted == 8 {
            return Err("guarded mailbox full or finite request budget exhausted".into());
        }
        let (tx, rx) = mpsc::sync_channel(1);
        v.queued = Some(Request {
            selection,
            action,
            result: tx,
        });
        v.admitted += 1;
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
}
struct WorkerResult<P: RxSessionV2Port, C: FnMut() -> u64> {
    owner: GuardedMotorSessionV2Owner<P, C>,
    receipt: RxSessionV2Receipt,
}
pub struct BackgroundGuardedMotorSessionV2Owner<P: RxSessionV2Port, C: FnMut() -> u64> {
    handle: GuardedMotorSessionV2Handle,
    join: Option<JoinHandle<Result<WorkerResult<P, C>, String>>>,
    reservation: Option<Arc<ConnectionReservation>>,
    result: Option<WorkerResult<P, C>>,
    failure: Option<String>,
}
impl<P: RxSessionV2Port + Send + 'static, C: FnMut() -> u64 + Send + 'static>
    BackgroundGuardedMotorSessionV2Owner<P, C>
{
    pub fn start(
        owner: GuardedMotorSessionV2Owner<P, C>,
        display_capacity: usize,
    ) -> Result<Self, String> {
        if !(1..=8192).contains(&display_capacity) {
            return Err("display capacity must be 1..8192".into());
        }
        let reservation = owner
            .reservation()
            .ok_or("guarded source is already closed")?;
        if owner.snapshot().source_state != Some(RxSessionV2State::Capturing) {
            return Err("guarded background requires Capturing source".into());
        }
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
        });
        publish(&owner, &shared)?;
        let worker = shared.clone();
        let join = thread::Builder::new()
            .name("guarded-v2-owner".into())
            .spawn(move || {
                // Borrow across the unwind boundary: do not let run's stack
                // destructor join slow audit storage before Closed is published.
                // A taken request's sender disconnects: outcome is uncertain, not
                // a fabricated refusal that could make the caller retry it.
                let mut owner = owner;
                let mut failure = match catch_unwind(AssertUnwindSafe(|| run(&mut owner, &worker)))
                {
                    Ok(Ok(())) => None,
                    Ok(Err(e)) => Some(e),
                    Err(_) => {
                        Some("guarded v2 worker panicked; command completion uncertain".into())
                    }
                };
                let receipt = match catch_unwind(AssertUnwindSafe(|| owner.close_source())) {
                    Ok(receipt) => receipt,
                    Err(_) => {
                        failure.get_or_insert(
                            "guarded source closure panicked; completion uncertain".into(),
                        );
                        None
                    }
                };
                if let Ok(mut v) = worker.view.lock() {
                    v.snapshot.control = owner.snapshot();
                }
                close_view(&worker, failure.as_deref());
                if let Some(e) = failure {
                    return Err(e);
                }
                match receipt {
                    Some(receipt) => Ok(WorkerResult { owner, receipt }),
                    None => Err("guarded source receipt unavailable".into()),
                }
            })
            .map_err(|e| format!("guarded worker spawn failed: {e}"))?;
        let handle = GuardedMotorSessionV2Handle {
            shared,
            wake: join.thread().clone(),
        };
        Ok(Self {
            handle,
            join: Some(join),
            reservation: Some(reservation),
            result: None,
            failure: None,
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
                Ok(Ok(result)) => self.result = Some(result),
                Ok(Err(e)) => self.failure = Some(e),
                Err(_) => {
                    self.failure = Some("guarded worker unavailable; completion uncertain".into())
                }
            }
            // Source closed on worker return/unwind; only now release outer lease.
            self.reservation.take();
        }
        self.failure.clone().map_or(Ok(()), Err)
    }
    pub fn receipt(&self) -> Option<&RxSessionV2Receipt> {
        self.result.as_ref().map(|r| &r.receipt)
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
    // Repeated evidence coalescing is display/audit metadata, not authority.
    value.coalesced_audit_evidence = 0;
    value
}
fn publish<P: RxSessionV2Port, C: FnMut() -> u64>(
    owner: &GuardedMotorSessionV2Owner<P, C>,
    shared: &Shared,
) -> Result<(), String> {
    let control = owner.snapshot();
    let start = shared
        .view
        .lock()
        .map_err(|_| "guarded v2 view poisoned")?
        .snapshot
        .total_records as usize;
    let records: Vec<_> = owner.source_records()[start..]
        .iter()
        .cloned()
        .map(Arc::new)
        .collect();
    let mut v = shared.view.lock().map_err(|_| "guarded v2 view poisoned")?;
    if semantic(control.clone()) != semantic(v.snapshot.control.clone()) {
        v.revision = v
            .revision
            .checked_add(1)
            .ok_or("guarded authority revision exhausted")?;
    }
    for r in records {
        if v.records.len() == v.capacity {
            v.records.pop_front();
        }
        v.records.push_back(r);
    }
    v.snapshot.total_records = owner.source_records().len() as u64;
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
) -> Result<(), String> {
    loop {
        if shared.shutdown.load(Ordering::Acquire) {
            break;
        }
        if shared.stop.load(Ordering::Acquire) {
            owner.request_stop();
        }
        owner.poll();
        publish(owner, shared)?;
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
                    _ => GuardedMotorSessionV2ActionResult::IntentStaged {
                        request_id: owner
                            .snapshot()
                            .pending
                            .expect("successful staging has request identity"),
                    },
                })
            };
            publish(owner, shared)?;
            let _ = q.result.try_send(result);
        }
        thread::park_timeout(Duration::from_millis(1));
    }
    Ok(())
}
