//! Bounded persistence handoff, not a source/permission engine or dispatcher.
use crate::{
    GuardedAuditAckV1, GuardedAuditCloseV1, GuardedAuditContextV1, GuardedAuditEntryV1,
    GuardedAuditRecordingV1, GuardedAuditWriterIdV1,
};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, SyncSender},
    },
    thread::{self, JoinHandle},
};

/// Trusted storage port. Append returns only its actual verified-append ACK;
/// context/writer identity stay immutable and finish is not source Stop.
pub trait GuardedAuditSinkV1: Send + 'static {
    fn context(&self) -> GuardedAuditContextV1;
    fn writer_id(&self) -> GuardedAuditWriterIdV1;
    fn is_fresh(&self) -> bool;
    fn append(&mut self, entry: &GuardedAuditEntryV1) -> Result<GuardedAuditAckV1, String>;
    fn finish(&mut self, close: GuardedAuditCloseV1) -> Result<(), String>;
}
impl GuardedAuditSinkV1 for GuardedAuditRecordingV1 {
    fn context(&self) -> GuardedAuditContextV1 {
        self.context()
    }
    fn writer_id(&self) -> GuardedAuditWriterIdV1 {
        self.writer_id()
    }
    fn is_fresh(&self) -> bool {
        self.is_fresh()
    }
    fn append(&mut self, e: &GuardedAuditEntryV1) -> Result<GuardedAuditAckV1, String> {
        self.append(e).map_err(|e| e.to_string())
    }
    fn finish(&mut self, c: GuardedAuditCloseV1) -> Result<(), String> {
        self.finish(c).map_err(|e| e.to_string())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardedAuditWorkerSnapshotV1 {
    pub context: GuardedAuditContextV1,
    pub submitted: usize,
    pub acknowledged: usize,
    pub accepting: bool,
    pub finished: bool,
    pub closed: bool,
    pub first_failure: Option<String>,
}
struct State {
    snapshot: GuardedAuditWorkerSnapshotV1,
    acknowledgements: Vec<GuardedAuditAckV1>,
    finish: Option<GuardedAuditCloseV1>,
}
/// Sealed exact-entry submission, never a persistence receipt or permission.
#[derive(Clone)]
pub struct GuardedAuditSubmissionV1 {
    owner: Arc<Mutex<State>>,
    index: usize,
    record: Arc<GuardedAuditEntryV1>,
}
impl GuardedAuditSubmissionV1 {
    pub fn record(&self) -> &GuardedAuditEntryV1 {
        &self.record
    }
}
#[derive(Clone)]
pub struct GuardedAuditWorkerHandleV1(Arc<Mutex<State>>);
impl GuardedAuditWorkerHandleV1 {
    pub fn snapshot(&self) -> Result<GuardedAuditWorkerSnapshotV1, String> {
        Ok(self
            .0
            .lock()
            .map_err(|_| "audit state poisoned")?
            .snapshot
            .clone())
    }
    /// Historical persistence only. Some(ACK) after a fault/close cannot replace
    /// current audit health, grant checks or owner-side revalidation.
    pub fn acknowledgement(
        &self,
        ticket: &GuardedAuditSubmissionV1,
    ) -> Result<Option<GuardedAuditAckV1>, String> {
        if !Arc::ptr_eq(&self.0, &ticket.owner) {
            return Err("foreign audit submission".into());
        }
        Ok(self
            .0
            .lock()
            .map_err(|_| "audit state poisoned")?
            .acknowledgements
            .get(ticket.index)
            .cloned())
    }
}
fn fail(state: &mut State, why: &str) {
    state.snapshot.accepting = false;
    state
        .snapshot
        .first_failure
        .get_or_insert_with(|| why.chars().take(128).collect());
}
struct Work {
    index: usize,
    record: Arc<GuardedAuditEntryV1>,
}
pub struct GuardedAuditWorkerV1 {
    capacity: usize,
    sender: Option<SyncSender<Work>>,
    handle: GuardedAuditWorkerHandleV1,
    join: Option<JoinHandle<()>>,
}
impl GuardedAuditWorkerV1 {
    /// Fresh storage preflight only; opens no source and cannot resume old audit.
    pub fn start(capacity: usize, mut sink: impl GuardedAuditSinkV1) -> Result<Self, String> {
        if !(1..=64).contains(&capacity) || !sink.is_fresh() {
            return Err("audit needs capacity 1..64 and fresh sink".into());
        }
        let context = sink.context();
        let writer = sink.writer_id();
        let (sender, receiver) = mpsc::sync_channel(capacity);
        let shared = Arc::new(Mutex::new(State {
            snapshot: GuardedAuditWorkerSnapshotV1 {
                context,
                submitted: 0,
                acknowledged: 0,
                accepting: true,
                finished: false,
                closed: false,
                first_failure: None,
            },
            acknowledgements: Vec::new(),
            finish: None,
        }));
        let state = shared.clone();
        let join = thread::Builder::new()
            .name("cansim-guarded-audit".into())
            .spawn(move || {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    drain(&receiver, &state, writer, &mut sink)
                }));
                if let Ok(mut s) = state.lock() {
                    match result {
                        Ok(Err(e)) => fail(&mut s, &e),
                        Err(_) => fail(&mut s, "audit worker panicked; persistence uncertain"),
                        Ok(Ok(())) => (),
                    }
                    s.snapshot.accepting = false;
                    s.snapshot.closed = true;
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            capacity,
            sender: Some(sender),
            handle: GuardedAuditWorkerHandleV1(shared),
            join: Some(join),
        })
    }
    pub fn handle(&self) -> GuardedAuditWorkerHandleV1 {
        self.handle.clone()
    }
    /// Admission capacity, used to reserve a complete finite control cycle.
    pub const fn capacity(&self) -> usize {
        self.capacity
    }
    /// Nonblocking queue admission. Validate before copying caller allocations;
    /// copy contents rather than retaining arbitrary Vec/String spare capacity.
    pub fn submit(
        &mut self,
        entry: &GuardedAuditEntryV1,
    ) -> Result<GuardedAuditSubmissionV1, String> {
        let mut s = self.handle.0.lock().map_err(|_| "audit state poisoned")?;
        if !s.snapshot.accepting {
            return Err("audit closed or failed".into());
        }
        if s.snapshot.submitted == 1024
            || cansim_recording_local::validate_guarded_audit_entry_v1(entry).is_err()
        {
            fail(&mut s, "audit finite bound or invalid entry");
            return Err("audit finite bound or invalid entry".into());
        }
        let record = Arc::new(entry.clone());
        let index = s.snapshot.submitted;
        if self.sender.as_ref().is_none_or(|tx| {
            tx.try_send(Work {
                index,
                record: record.clone(),
            })
            .is_err()
        }) {
            fail(&mut s, "audit queue full or unavailable");
            return Err("audit queue full or unavailable".into());
        }
        s.snapshot.submitted += 1;
        Ok(GuardedAuditSubmissionV1 {
            owner: self.handle.0.clone(),
            index,
            record,
        })
    }
    /// Caller first closes its source/control owner. Drains FIFO then seals
    /// only the file: this never requests capture Stop or Disarm.
    pub fn finish(
        &mut self,
        close: GuardedAuditCloseV1,
    ) -> Result<GuardedAuditWorkerSnapshotV1, String> {
        {
            let mut s = self.handle.0.lock().map_err(|_| "audit state poisoned")?;
            if self.sender.is_none() {
                return Err("audit already closed".into());
            }
            s.snapshot.accepting = false;
            if s.snapshot.first_failure.is_none() {
                s.finish = Some(close);
            }
        }
        self.close()
    }
    /// No source/view/state lock spans join. External sink latency can delay
    /// close; there is no forced termination or automatic retry.
    pub fn close(&mut self) -> Result<GuardedAuditWorkerSnapshotV1, String> {
        self.handle
            .0
            .lock()
            .map_err(|_| "audit state poisoned")?
            .snapshot
            .accepting = false;
        self.sender.take();
        if let Some(join) = self.join.take() {
            join.join().map_err(|_| "audit join unavailable")?;
        }
        let s = self.handle.snapshot()?;
        match &s.first_failure {
            Some(e) => Err(e.clone()),
            None => Ok(s),
        }
    }
}
impl Drop for GuardedAuditWorkerV1 {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
fn drain(
    receiver: &Receiver<Work>,
    shared: &Mutex<State>,
    writer: GuardedAuditWriterIdV1,
    sink: &mut impl GuardedAuditSinkV1,
) -> Result<(), String> {
    while let Ok(work) = receiver.recv() {
        if shared
            .lock()
            .map_err(|_| "audit state poisoned")?
            .snapshot
            .first_failure
            .is_some()
        {
            return Ok(());
        }
        // Actual file write/read-back/sync never holds the passive status lock.
        let ack = sink.append(&work.record)?;
        let mut s = shared.lock().map_err(|_| "audit state poisoned")?;
        if !ack.matches_entry(&work.record)
            || ack.writer_id() != writer
            || ack.run_id() != s.snapshot.context.run_id
            || ack.entry() as usize != work.index
            || work.index != s.acknowledgements.len()
        {
            return Err("mismatched audit writer/run/index ACK".into());
        }
        // In-flight success remains historically true after concurrent failure;
        // publishing that ACK must not reopen admission or clear the first fault.
        s.acknowledgements.push(ack);
        s.snapshot.acknowledged += 1;
    }
    let close = {
        let mut s = shared.lock().map_err(|_| "audit state poisoned")?;
        if s.snapshot.first_failure.is_some() {
            return Ok(());
        }
        s.finish.take()
    };
    if let Some(close) = close {
        sink.finish(close)?;
        shared
            .lock()
            .map_err(|_| "audit state poisoned")?
            .snapshot
            .finished = true;
    }
    Ok(())
}
