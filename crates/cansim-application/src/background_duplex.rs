//! Single-owner H2 intake/command scheduling, independent of windows and storage.
use crate::{
    ConnectionReservation, LiveMotorH2CommandError, LiveMotorH2Reader, LiveMotorH2Snapshot,
    LiveMotorH2State, LiveMotorH2StateError, LivePhysicalFeedCursor, LivePhysicalFeedError,
    LivePhysicalFeedId, LivePhysicalFeedPage, PhysicalMotorH2CommandError,
    PhysicalMotorH2ControlPort, StagedMotorTarget,
};
use cansim_physical::{
    GatewayRequestId, GatewayTxResponse, HostReceiptTimeUs, PhysicalGatewayEvent,
    PhysicalHistorySource,
};
use std::{
    fmt,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub const MAX_DUPLEX_BATCH: usize = 256;
pub const MAX_DUPLEX_MAILBOX: usize = 32;
#[derive(Debug, Clone)]
pub enum MotorH2Intake {
    Observation(PhysicalGatewayEvent),
    Response(GatewayTxResponse),
    Fault(String),
}
/// Implementations bound each read (<=50ms), preserve item order and validate
/// wire correlation/scope/sequence before returning responses. Retained error
/// detail is bounded by the owner to 1024 UTF-8 bytes.
/// Control writes also need finite adapter deadlines: this worker cannot
/// preempt an external read/write that violates the port contract.
pub trait MotorH2DuplexPort: PhysicalMotorH2ControlPort + Send + 'static {
    fn poll(&mut self, time: HostReceiptTimeUs) -> Result<Vec<MotorH2Intake>, String>;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorH2Command {
    Arm,
    MoveTo(StagedMotorTarget),
    Disarm,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DuplexCommandContext {
    pub session: LivePhysicalFeedId,
    pub revision: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplexSnapshot {
    pub motor: LiveMotorH2Snapshot,
    pub context: DuplexCommandContext,
    pub closed: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DuplexSubmitError {
    Full,
    Closed,
    StaleContext,
    Poisoned,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DuplexDispatchError {
    Closed,
    StaleContext,
    /// Dispatch panicked after entering the transport; bytes may have escaped.
    OutcomeUnknown,
    Command(LiveMotorH2CommandError<String>),
}
/// Successful receipt proves dispatch only, not gateway/controller/ECU ACK.
pub type DuplexDispatchResult = Result<GatewayRequestId, DuplexDispatchError>;
#[derive(Debug)]
pub enum DuplexOwnerError {
    State(LiveMotorH2StateError),
    InvalidMailbox,
    Poisoned,
    WorkerUnavailable,
    WorkerCreation(String),
}
pub struct MotorH2CommandTicket(Receiver<DuplexDispatchResult>);
impl MotorH2CommandTicket {
    pub fn try_result(&self) -> Result<Option<DuplexDispatchResult>, DuplexOwnerError> {
        match self.0.try_recv() {
            Ok(result) => Ok(Some(result)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(DuplexOwnerError::WorkerUnavailable),
        }
    }
}
struct Queued {
    context: DuplexCommandContext,
    command: MotorH2Command,
    reply: SyncSender<DuplexDispatchResult>,
}
#[derive(Clone)]
pub struct MotorH2ConnectionHandle {
    shared: Arc<Mutex<DuplexSnapshot>>,
    reader: LiveMotorH2Reader,
    sender: SyncSender<Queued>,
    cancel: Arc<AtomicBool>,
    thread: thread::Thread,
}
impl MotorH2ConnectionHandle {
    pub fn snapshot(&self) -> Result<DuplexSnapshot, DuplexOwnerError> {
        Ok(self
            .shared
            .lock()
            .map_err(|_| DuplexOwnerError::Poisoned)?
            .clone())
    }
    pub fn page(
        &self,
        cursor: Option<LivePhysicalFeedCursor>,
        limit: usize,
    ) -> Result<LivePhysicalFeedPage, LivePhysicalFeedError> {
        self.reader.page(cursor, limit)
    }
    pub fn submit(
        &self,
        context: DuplexCommandContext,
        command: MotorH2Command,
    ) -> Result<MotorH2CommandTicket, DuplexSubmitError> {
        let (reply, receiver) = mpsc::sync_channel(1);
        {
            let snapshot = self
                .shared
                .lock()
                .map_err(|_| DuplexSubmitError::Poisoned)?;
            if snapshot.closed || self.cancel.load(Ordering::Acquire) {
                return Err(DuplexSubmitError::Closed);
            }
            if context != snapshot.context {
                return Err(DuplexSubmitError::StaleContext);
            }
            // Atomic with publishing Closed: nonblocking queue admission cannot
            // race past the final queue drain. No external I/O runs here.
            self.sender
                .try_send(Queued {
                    context,
                    command,
                    reply,
                })
                .map_err(|error| match error {
                    TrySendError::Full(_) => DuplexSubmitError::Full,
                    TrySendError::Disconnected(_) => DuplexSubmitError::Closed,
                })?;
        }
        self.thread.unpark();
        Ok(MotorH2CommandTicket(receiver))
    }
}
/// Reservation stays with the outer owner after worker failure, until join.
pub struct BackgroundMotorH2Owner {
    handle: MotorH2ConnectionHandle,
    join: Option<JoinHandle<()>>,
    reservation: Option<ConnectionReservation>,
}
impl BackgroundMotorH2Owner {
    pub fn start<P: MotorH2DuplexPort>(
        source: PhysicalHistorySource,
        raw_capacity: usize,
        response_capacity: usize,
        mailbox_capacity: usize,
        reservation: ConnectionReservation,
        factory: impl FnOnce() -> Result<P, String> + Send + 'static,
    ) -> Result<Self, DuplexOwnerError>
    where
        P::Error: fmt::Display,
    {
        if !(1..=MAX_DUPLEX_MAILBOX).contains(&mailbox_capacity) {
            return Err(DuplexOwnerError::InvalidMailbox);
        }
        let mut state = LiveMotorH2State::new(source, raw_capacity, response_capacity)
            .map_err(DuplexOwnerError::State)?;
        let reader = state.reader();
        let initial = state.snapshot();
        let shared = Arc::new(Mutex::new(DuplexSnapshot {
            context: DuplexCommandContext {
                session: initial.session,
                revision: 1,
            },
            motor: initial,
            closed: false,
        }));
        let cancel = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::sync_channel(mailbox_capacity);
        let worker_shared = shared.clone();
        let worker_cancel = cancel.clone();
        let join = thread::Builder::new()
            .name("cansim-h2-duplex".into())
            .spawn(move || {
                if catch_unwind(AssertUnwindSafe(|| {
                    run(
                        &mut state,
                        &worker_shared,
                        &worker_cancel,
                        &receiver,
                        factory,
                    )
                }))
                .is_err()
                {
                    state.note_transport_failure(
                        "duplex worker panicked; control outcome may be unknown",
                    );
                }
                // The run owns the transport; unwind/return drops it before Closed.
                // Shutdown never manufactures a confirmed Disarmed state.
                publish(&mut state, &worker_shared, true, false);
                while let Ok(queued) = receiver.try_recv() {
                    let _ = queued.reply.send(Err(DuplexDispatchError::Closed));
                }
            })
            .map_err(|error| DuplexOwnerError::WorkerCreation(bounded(error.to_string())))?;
        let handle = MotorH2ConnectionHandle {
            shared,
            reader,
            sender,
            cancel,
            thread: join.thread().clone(),
        };
        Ok(Self {
            handle,
            join: Some(join),
            reservation: Some(reservation),
        })
    }
    pub fn handle(&self) -> MotorH2ConnectionHandle {
        self.handle.clone()
    }
    /// Resource cancellation, not UI Disconnect, Disarm or actuator-stop proof.
    /// Dispatch past its final cancel check is in flight and cannot be revoked;
    /// adapter deadlines govern shutdown latency.
    pub fn request_shutdown(&self) {
        self.handle.cancel.store(true, Ordering::Release);
        self.handle.thread.unpark();
    }
    pub fn stop(&mut self) -> Result<DuplexSnapshot, DuplexOwnerError> {
        self.request_shutdown();
        if let Some(join) = self.join.take() {
            join.join()
                .map_err(|_| DuplexOwnerError::WorkerUnavailable)?;
        }
        self.reservation.take();
        self.handle.snapshot()
    }
}
impl Drop for BackgroundMotorH2Owner {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

fn publish(
    state: &mut LiveMotorH2State,
    shared: &Mutex<DuplexSnapshot>,
    closed: bool,
    authority_changed: bool,
) -> bool {
    let Ok(mut snapshot) = shared.lock() else {
        state.note_transport_failure("duplex view poisoned");
        return false;
    };
    let mut motor = state.snapshot();
    if closed {
        motor.current_status = None;
    }
    if authority_changed || motor.authority() != snapshot.motor.authority() {
        let Some(next) = snapshot.context.revision.checked_add(1) else {
            state.note_transport_failure("duplex authority revision exhausted");
            snapshot.motor = state.snapshot();
            snapshot.closed = true;
            return false;
        };
        snapshot.context.revision = next;
    }
    // Copy bounded diagnostics only. Raw cache has its own lock; never hold
    // either view lock during factory/poll/write/join or external callbacks.
    std::mem::swap(&mut snapshot.motor, &mut motor);
    snapshot.closed = closed;
    true
}
fn run<P: MotorH2DuplexPort>(
    state: &mut LiveMotorH2State,
    shared: &Mutex<DuplexSnapshot>,
    cancel: &AtomicBool,
    receiver: &Receiver<Queued>,
    factory: impl FnOnce() -> Result<P, String>,
) where
    P::Error: fmt::Display,
{
    if cancel.load(Ordering::Acquire) {
        return;
    }
    let started = Instant::now();
    let mut port = match factory() {
        Ok(port) => port,
        Err(error) => {
            state.note_transport_failure(&error);
            return;
        }
    };
    while !cancel.load(Ordering::Acquire) {
        let time = HostReceiptTimeUs::new(
            u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX),
        );
        let batch = match port.poll(time) {
            Ok(batch) => batch,
            Err(error) => {
                state.note_transport_failure(&error);
                return;
            }
        };
        if batch.len() > MAX_DUPLEX_BATCH {
            state.note_transport_failure(
                "duplex batch exceeds admission bound; unavailable quantity unknown",
            );
            return;
        }
        let idle = batch.is_empty();
        let mut authority_changed = false;
        for item in batch {
            let before = state.authority();
            match item {
                MotorH2Intake::Observation(event) => {
                    let _ = state.ingest_gateway_event(event);
                }
                MotorH2Intake::Response(response) => {
                    let _ = state.ingest_control_response(response);
                }
                MotorH2Intake::Fault(detail) => state.note_transport_failure(&detail),
            }
            // Faults latch, but do not discard consumed tail evidence.
            // A change followed by restoration still makes queued intent stale.
            // Compare a constant-size key, not cloned response history per item.
            authority_changed |= before != state.authority();
        }
        if !publish(state, shared, false, authority_changed) {
            return;
        }
        if cancel.load(Ordering::Acquire) {
            return;
        }
        if let Ok(queued) = receiver.try_recv() {
            let context = match shared.lock() {
                Ok(snapshot) => snapshot.context,
                Err(_) => return,
            };
            let mut fatal_dispatch = false;
            let result = if queued.context != context {
                Err(DuplexDispatchError::StaleContext)
            } else if cancel.load(Ordering::Acquire) {
                Err(DuplexDispatchError::Closed)
            } else {
                // Sole worker revalidates using the shared no-retry reducer.
                match catch_unwind(AssertUnwindSafe(|| {
                    let dispatched = match queued.command {
                        MotorH2Command::Arm => state.request_arm(&mut port),
                        MotorH2Command::MoveTo(target) => state.request_move_to(&mut port, target),
                        MotorH2Command::Disarm => state.request_disarm(&mut port),
                    };
                    dispatched.map_err(|error| DuplexDispatchError::Command(string_error(error)))
                })) {
                    Ok(result) => result,
                    Err(_) => {
                        fatal_dispatch = true;
                        state.note_transport_failure(
                            "dispatch panicked; bytes and control outcome may be unknown",
                        );
                        Err(DuplexDispatchError::OutcomeUnknown)
                    }
                }
            };
            let published = publish(state, shared, false, false);
            // A failed view publication cannot turn an already-dispatched
            // request into a definite refusal. Preserve the actual receipt.
            let _ = queued.reply.send(result);
            if !published || fatal_dispatch {
                return;
            }
        }
        if idle {
            thread::park_timeout(Duration::from_millis(5));
        }
    }
}
fn bounded(mut text: String) -> String {
    let mut end = text.len().min(1024);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text
}
fn string_error<E: fmt::Display>(
    error: LiveMotorH2CommandError<E>,
) -> LiveMotorH2CommandError<String> {
    match error {
        LiveMotorH2CommandError::FaultLatched => LiveMotorH2CommandError::FaultLatched,
        LiveMotorH2CommandError::MissingCapability => LiveMotorH2CommandError::MissingCapability,
        LiveMotorH2CommandError::UnsupportedCapability => {
            LiveMotorH2CommandError::UnsupportedCapability
        }
        LiveMotorH2CommandError::Command(PhysicalMotorH2CommandError::Session(error)) => {
            LiveMotorH2CommandError::Command(PhysicalMotorH2CommandError::Session(error))
        }
        LiveMotorH2CommandError::Command(PhysicalMotorH2CommandError::Port(error)) => {
            LiveMotorH2CommandError::Command(PhysicalMotorH2CommandError::Port(bounded(
                error.to_string(),
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_core::AdapterId;
    use cansim_physical::{
        DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence,
        PhysicalAdapterCapabilities, PhysicalChannelId, PhysicalConfigEpoch, PhysicalEventMetadata,
        PhysicalTimeUs,
    };
    #[test]
    fn authority_revision_exhaustion_closes_without_reusing_context() {
        let adapter = AdapterId::new(1);
        let channel = PhysicalChannelId::new(0);
        let mut state = LiveMotorH2State::new(
            PhysicalHistorySource::FakeGatewayTest { adapter, channel },
            1,
            1,
        )
        .unwrap();
        let initial = state.snapshot();
        let shared = Mutex::new(DuplexSnapshot {
            context: DuplexCommandContext {
                session: initial.session,
                revision: u64::MAX,
            },
            motor: initial,
            closed: false,
        });
        let metadata = PhysicalEventMetadata::new(
            adapter,
            channel,
            GatewayBootId::new(1),
            PhysicalConfigEpoch::new(1),
            GatewayStreamSequence::new(1),
            DeviceTimestamp::new(
                PhysicalTimeUs::new(1),
                DeviceTimestampProvenance::SoftwareReceive,
            ),
            HostReceiptTimeUs::new(1),
        );
        state
            .ingest_gateway_event(PhysicalGatewayEvent::Capabilities(
                PhysicalAdapterCapabilities::new(metadata, 500_000, true, false).unwrap(),
            ))
            .unwrap();
        assert!(!publish(&mut state, &shared, false, false));
        let snapshot = shared.lock().unwrap();
        assert!(snapshot.closed);
        assert!(snapshot.motor.fault.is_some());
        assert_eq!(snapshot.context.revision, u64::MAX);
    }
}
