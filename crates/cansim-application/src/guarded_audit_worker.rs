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
    fn is_growing(&self) -> bool {
        false
    }
    fn remaining_bytes(&self) -> Option<u64> {
        None
    }
    fn append(&mut self, entry: &GuardedAuditEntryV1) -> Result<GuardedAuditAckV1, String>;
    fn finish(&mut self, close: GuardedAuditCloseV1) -> Result<(), String>;
}
impl GuardedAuditSinkV1 for GuardedAuditRecordingV1 {
    fn is_growing(&self) -> bool {
        self.is_growing()
    }
    fn remaining_bytes(&self) -> Option<u64> {
        Some(self.remaining_bytes())
    }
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
    pub growing: bool,
    pub remaining_bytes: Option<u64>,
}
struct State {
    snapshot: GuardedAuditWorkerSnapshotV1,
    finish: Option<GuardedAuditCloseV1>,
}
/// Sealed exact-entry submission, never a persistence receipt or permission.
#[derive(Clone)]
pub struct GuardedAuditSubmissionV1 {
    owner: Arc<Mutex<State>>,
    index: usize,
    record: Arc<GuardedAuditEntryV1>,
    acknowledgement: Arc<Mutex<Option<GuardedAuditAckV1>>>,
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
        let ack = ticket
            .acknowledgement
            .lock()
            .map_err(|_| "audit ticket poisoned")?
            .clone();
        if ack
            .as_ref()
            .is_some_and(|a| a.entry() as usize != ticket.index)
        {
            return Err("mismatched ticket ACK".into());
        }
        Ok(ack)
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
    acknowledgement: Arc<Mutex<Option<GuardedAuditAckV1>>>,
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
        let growing = sink.is_growing();
        let remaining_bytes = sink.remaining_bytes();
        if growing && remaining_bytes.is_none() {
            return Err("growing audit needs explicit byte budget".into());
        }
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
                growing,
                remaining_bytes,
            },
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
        if s.snapshot.submitted == u32::MAX as usize
            || (!s.snapshot.growing && s.snapshot.submitted == 1024)
            || cansim_recording_local::validate_guarded_audit_entry_v1(entry).is_err()
        {
            fail(&mut s, "audit finite bound or invalid entry");
            return Err("audit finite bound or invalid entry".into());
        }
        let record = Arc::new(entry.clone());
        let index = s.snapshot.submitted;
        // The worker owns only queued/in-flight slots. Completed ACK lifetime
        // follows retained tickets, not total session duration. A caller may
        // keep its own historical ticket, without growing worker-owned history.
        let acknowledgement = Arc::new(Mutex::new(None));
        if self.sender.as_ref().is_none_or(|tx| {
            tx.try_send(Work {
                index,
                record: record.clone(),
                acknowledgement: acknowledgement.clone(),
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
            acknowledgement,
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
        let remaining_bytes = sink.remaining_bytes();
        let mut s = shared.lock().map_err(|_| "audit state poisoned")?;
        if !ack.matches_entry(&work.record)
            || ack.writer_id() != writer
            || ack.run_id() != s.snapshot.context.run_id
            || ack.entry() as usize != work.index
            || work.index != s.snapshot.acknowledged
        {
            return Err("mismatched audit writer/run/index ACK".into());
        }
        // In-flight success remains historically true after concurrent failure;
        // publishing that ACK must not reopen admission or clear the first fault.
        *work
            .acknowledgement
            .lock()
            .map_err(|_| "audit ticket poisoned")? = Some(ack);
        s.snapshot.acknowledged += 1;
        s.snapshot.remaining_bytes = remaining_bytes;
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

#[cfg(test)]
mod retention_tests {
    use super::*;
    #[test]
    fn completed_ack_slot_is_not_retained_by_worker_after_ticket_drop() {
        use cansim_physical::{
            HostReceiptTimeUs,
            gateway_session_payload_v2::CaptureIdentityV2,
            gateway_tx_payload_v2::TxScopeV2,
            session_v2_recording::{RxSessionV2ArchiveOrigin, RxSessionV2ArchiveSource},
        };
        let root = std::env::temp_dir().join(format!("cansim-ack-slot-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join(format!(
            "{}.audit",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let context = GuardedAuditContextV1 {
            run_id: [1; 16],
            source: RxSessionV2ArchiveSource {
                origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
                adapter: 1,
                channel: 0,
            },
            scope: TxScopeV2 {
                identity: CaptureIdentityV2 {
                    boot: 7,
                    capture_epoch: 1,
                    nonce: [1; 16],
                },
                configuration: 11,
            },
        };
        let mut worker = GuardedAuditWorkerV1::start(
            1,
            GuardedAuditRecordingV1::create_growing(path, context, 4096).unwrap(),
        )
        .unwrap();
        let ticket = worker
            .submit(&GuardedAuditEntryV1::HostDecision {
                intent: None,
                at: HostReceiptTimeUs::new(1),
                reason: crate::GuardedAuditReasonV1::Canceled,
                detail: "original fact".into(),
            })
            .unwrap();
        let weak = Arc::downgrade(&ticket.acknowledgement);
        let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while worker.handle().acknowledgement(&ticket).unwrap().is_none() {
            assert!(std::time::Instant::now() < until);
            std::thread::yield_now();
        }
        drop(ticket);
        // A worker in the narrow post-publication window may still own Work;
        // wait for it to return to receive, without requiring close/join.
        while weak.upgrade().is_some() {
            assert!(std::time::Instant::now() < until);
            std::thread::yield_now();
        }
        assert!(worker.handle().snapshot().unwrap().accepting);
        worker.close().unwrap();
    }
}
