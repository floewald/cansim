//! Bounded finite recording handoff. No source, capture Stop or UI ownership.
use crate::{
    RxSessionV2ArchiveSource, RxSessionV2Receipt, RxSessionV2Record, RxSessionV2Recording,
    RxSessionV2WriteOutcome,
};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, SyncSender},
    },
    thread::{self, JoinHandle},
};

/// Successful append means the sink's persistence acknowledgement, not merely
/// local queue admission. Implementations must latch uncertain writes, not retry.
pub trait RxSessionV2RecordingSink: Send + 'static {
    /// Declared provenance, not inferred from a display or connected port name.
    fn source(&self) -> Option<RxSessionV2ArchiveSource> {
        None
    }
    /// A guarded attachment must not inherit an already populated/failed sink.
    fn is_fresh(&self) -> bool {
        false
    }
    fn append(&mut self, record: &RxSessionV2Record) -> Result<(), String>;
    fn finish(&mut self, receipt: &RxSessionV2Receipt) -> Result<(), String>;
}
impl RxSessionV2RecordingSink for RxSessionV2Recording {
    fn source(&self) -> Option<RxSessionV2ArchiveSource> {
        Some(self.source())
    }
    fn is_fresh(&self) -> bool {
        self.is_fresh()
    }
    fn append(&mut self, record: &RxSessionV2Record) -> Result<(), String> {
        self.append(record).map_err(|e| e.to_string())
    }
    fn finish(&mut self, receipt: &RxSessionV2Receipt) -> Result<(), String> {
        self.finish(receipt).map_err(|e| e.to_string())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV2RecorderSnapshot {
    pub submitted: usize,
    pub acknowledged: usize,
    pub accepting: bool,
    pub finished: bool,
    pub closed: bool,
    pub first_failure: Option<String>,
}
struct State {
    snapshot: RxSessionV2RecorderSnapshot,
    finish: Option<RxSessionV2Receipt>,
}
#[derive(Clone)]
pub struct RxSessionV2RecorderHandle(Arc<Mutex<State>>);
impl RxSessionV2RecorderHandle {
    pub fn snapshot(&self) -> Result<RxSessionV2RecorderSnapshot, String> {
        Ok(self
            .0
            .lock()
            .map_err(|_| "recorder state poisoned")?
            .snapshot
            .clone())
    }
}
pub struct RxSessionV2RecorderWorker {
    source: Option<RxSessionV2ArchiveSource>,
    fresh_at_start: bool,
    sender: Option<SyncSender<Arc<RxSessionV2Record>>>,
    handle: RxSessionV2RecorderHandle,
    join: Option<JoinHandle<()>>,
}
fn fail(state: &mut State, why: &str) {
    state.snapshot.accepting = false;
    state
        .snapshot
        .first_failure
        .get_or_insert_with(|| why.chars().take(128).collect());
}
fn bounded_record(record: &RxSessionV2Record) -> bool {
    // Domain packets have bounded private payloads. Caller-owned original byte
    // vectors/error strings need explicit limits before queue admission.
    match record {
        RxSessionV2Record::Read { bytes, .. } => bytes.len() <= 4096,
        RxSessionV2Record::Write { bytes, outcome, .. } => {
            bytes.len() <= 4096
                && !matches!(outcome, RxSessionV2WriteOutcome::Uncertain(e) if e.len() > 256)
        }
        _ => true,
    }
}
impl RxSessionV2RecorderWorker {
    /// The supplied sink is preflighted before source creation by the caller.
    pub fn start(capacity: usize, mut sink: impl RxSessionV2RecordingSink) -> Result<Self, String> {
        if !(1..=256).contains(&capacity) {
            return Err("recorder capacity must be 1..256".into());
        }
        let (sender, receiver) = mpsc::sync_channel(capacity);
        let source = sink.source();
        let fresh_at_start = sink.is_fresh();
        let handle = RxSessionV2RecorderHandle(Arc::new(Mutex::new(State {
            snapshot: RxSessionV2RecorderSnapshot {
                submitted: 0,
                acknowledged: 0,
                accepting: true,
                finished: false,
                closed: false,
                first_failure: None,
            },
            finish: None,
        })));
        let shared = handle.0.clone();
        let join = thread::Builder::new()
            .name("cansim-v2-storage".into())
            .spawn(move || {
                let result =
                    catch_unwind(AssertUnwindSafe(|| drain(&receiver, &shared, &mut sink)));
                if let Ok(mut s) = shared.lock() {
                    match result {
                        Ok(Err(e)) => fail(&mut s, &e),
                        Err(_) => fail(&mut s, "recording worker panicked; persistence uncertain"),
                        Ok(Ok(())) => (),
                    }
                    s.snapshot.accepting = false;
                    s.snapshot.closed = true;
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            source,
            fresh_at_start,
            sender: Some(sender),
            handle,
            join: Some(join),
        })
    }
    pub fn handle(&self) -> RxSessionV2RecorderHandle {
        self.handle.clone()
    }
    pub fn source(&self) -> Option<RxSessionV2ArchiveSource> {
        self.source
    }
    pub fn is_fresh(&self) -> Result<bool, String> {
        let s = self.handle.snapshot()?;
        Ok(self.fresh_at_start
            && s.accepting
            && s.submitted == 0
            && s.acknowledged == 0
            && !s.closed
            && !s.finished
            && s.first_failure.is_none())
    }
    /// Never waits for disk or queue space. A refusal permanently inhibits this
    /// recording, not capture or other passive readers. In-flight I/O may finish.
    pub fn submit(&mut self, record: Arc<RxSessionV2Record>) -> Result<(), String> {
        let mut s = self
            .handle
            .0
            .lock()
            .map_err(|_| "recorder state poisoned")?;
        if !s.snapshot.accepting {
            return Err("recording closed or failed".into());
        }
        let refusal = if !bounded_record(&record) {
            Some("record exceeds queue byte bound")
        } else if s.snapshot.submitted == 8192 {
            Some("finite recorder exhausted")
        } else if self
            .sender
            .as_ref()
            // Clone bounded content, not the Arc: caller-owned Vec/String and
            // packet payload allocations can have enormous spare capacity.
            .is_none_or(|tx| tx.try_send(Arc::new(record.as_ref().clone())).is_err())
        {
            Some("recording queue full or unavailable")
        } else {
            None
        };
        if let Some(why) = refusal {
            fail(&mut s, why);
            return Err(why.into());
        }
        s.snapshot.submitted += 1;
        Ok(())
    }
    /// Closing the sole sender is the ordered barrier: drain accepted records,
    /// then seal against this exact whole-attempt receipt. Never issues Stop.
    pub fn finish(
        &mut self,
        receipt: RxSessionV2Receipt,
    ) -> Result<RxSessionV2RecorderSnapshot, String> {
        {
            let mut s = self
                .handle
                .0
                .lock()
                .map_err(|_| "recorder state poisoned")?;
            if self.sender.is_none() {
                return Err("recording already closed".into());
            }
            if receipt.records.len() > 8192
                || receipt.first_fault.as_ref().is_some_and(|e| e.len() > 256)
                || receipt.records.iter().any(|r| !bounded_record(r))
            {
                fail(&mut s, "finish receipt exceeds finite bounds");
            }
            s.snapshot.accepting = false;
            if s.snapshot.first_failure.is_none() {
                // Rebuild the receipt container and nested owned content too;
                // moving a short Vec would preserve arbitrary spare capacity.
                s.finish = Some(RxSessionV2Receipt {
                    records: receipt.records.to_vec(),
                    first_fault: receipt.first_fault.as_deref().map(str::to_owned),
                    ..receipt
                });
            }
        }
        // Release caller spare allocations before a potentially blocked join.
        drop(receipt);
        self.close()
    }
    /// Close admission without waiting for storage. Accepted writes may drain;
    /// this intentionally incomplete prefix can no longer be whole-attempt sealed.
    pub fn close_submission(&mut self) -> Result<(), String> {
        self.sender.take();
        self.handle
            .0
            .lock()
            .map_err(|_| "recorder state poisoned")?
            .snapshot
            .accepting = false;
        Ok(())
    }
    /// Drain and join, without finalization unless finish supplied a receipt.
    /// Call only outside all source/view/reservation locks. A blocked external
    /// sink bounds shutdown latency; there is no forced termination/retry.
    pub fn close(&mut self) -> Result<RxSessionV2RecorderSnapshot, String> {
        self.close_submission()?;
        if let Some(join) = self.join.take() {
            join.join().map_err(|_| "recording worker unavailable")?;
        }
        let s = self.handle.snapshot()?;
        match &s.first_failure {
            Some(e) => Err(e.clone()),
            None => Ok(s),
        }
    }
}
impl Drop for RxSessionV2RecorderWorker {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
fn drain(
    receiver: &Receiver<Arc<RxSessionV2Record>>,
    shared: &Mutex<State>,
    sink: &mut impl RxSessionV2RecordingSink,
) -> Result<(), String> {
    while let Ok(record) = receiver.recv() {
        if shared
            .lock()
            .map_err(|_| "recorder state poisoned")?
            .snapshot
            .first_failure
            .is_some()
        {
            return Ok(());
        }
        // No status/view/port lock spans append, read-back or file sync.
        sink.append(&record)?;
        shared
            .lock()
            .map_err(|_| "recorder state poisoned")?
            .snapshot
            .acknowledged += 1;
    }
    let receipt = {
        let mut s = shared.lock().map_err(|_| "recorder state poisoned")?;
        if s.snapshot.first_failure.is_some() {
            return Ok(());
        }
        s.finish.take()
    };
    if let Some(receipt) = receipt {
        sink.finish(&receipt)?;
        shared
            .lock()
            .map_err(|_| "recorder state poisoned")?
            .snapshot
            .finished = true;
    }
    Ok(())
}
