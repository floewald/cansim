//! Deterministic virtual CAN transport for the first tracer bullet.
//!
//! A [`VirtualCanSession`] owns the one virtual clock and one canonical journal
//! shared by all of its virtual buses. The transport models logical delivery
//! only. It intentionally does not model arbitration, frame duration, CAN ACK,
//! wire faults, controller state, or physical adapter behavior.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use crate::virtual_time::VirtualScheduler;
use crate::{
    CanCapturePoint, CanEndpointId, CanFrame, CanFrameObserved, CanJournal, CanJournalEntry,
    CanJournalError, CanJournalPayload, CanObservationProvenance, CanTransmitIntent,
    CanTransmitOrigin, CanTxAccepted, CanTxCompleted, CanTxCompletionEvidence, CanTxId,
    CanTxRejectReason, CanTxRejected, VirtualActorId, VirtualClock, VirtualDuration,
    VirtualInstant, VirtualPhase, VirtualScheduleId, VirtualScheduleStep, VirtualSchedulerError,
    VirtualTimeError,
};

/// A deterministic virtual CAN session with a shared clock and journal.
#[derive(Debug, Default)]
pub struct VirtualCanSession {
    clock: VirtualClock,
    journal: CanJournal,
    buses: BTreeMap<CanEndpointId, VirtualBusState>,
    scheduler: VirtualScheduler,
    last_tx_id: u64,
}

impl VirtualCanSession {
    /// Creates an empty virtual session at virtual time zero.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a named-by-ID virtual CAN bus to this session.
    pub fn add_bus(&mut self, endpoint: CanEndpointId) -> Result<(), VirtualCanSessionError> {
        if self.buses.contains_key(&endpoint) {
            return Err(VirtualCanSessionError::BusAlreadyRegistered { endpoint });
        }

        self.buses.insert(endpoint, VirtualBusState::default());
        Ok(())
    }

    /// Returns the session-wide virtual time used for every emitted journal fact.
    #[must_use]
    pub const fn now(&self) -> VirtualInstant {
        self.clock.now()
    }

    /// Advances the one session-wide virtual clock to an explicit target.
    ///
    /// If scheduled work is due at or before `target`, use
    /// [`Self::advance_to_next_due`] instead so the fixture cannot silently skip
    /// its deterministic wake-up.
    pub fn advance_to(&mut self, target: VirtualInstant) -> Result<(), VirtualCanSessionError> {
        let now = self.now();
        self.scheduler.ensure_manual_advance_allowed(now, target)?;
        self.clock.advance_to(target)?;
        Ok(())
    }

    /// Advances the one session-wide virtual clock by a duration.
    ///
    /// Scheduled work is never skipped; see [`Self::advance_to`].
    pub fn advance_by(&mut self, duration: VirtualDuration) -> Result<(), VirtualCanSessionError> {
        let now = self.now();
        let target = now
            .checked_add(duration)
            .ok_or(VirtualTimeError::Overflow { now, duration })?;
        self.advance_to(target)
    }

    /// Schedules one fixture-owned wake-up at an exact virtual instant.
    pub fn schedule_at(
        &mut self,
        due: VirtualInstant,
        phase: VirtualPhase,
    ) -> Result<VirtualScheduleId, VirtualCanSessionError> {
        let now = self.now();
        Ok(self.scheduler.schedule_at(now, due, phase)?)
    }

    /// Schedules recurring fixture-owned wake-ups from an exact first instant.
    ///
    /// Recurrence is calculated from the prior due time and therefore does not
    /// drift when a caller advances through a large virtual-time interval.
    pub fn schedule_periodic_at(
        &mut self,
        first_due: VirtualInstant,
        period: VirtualDuration,
        phase: VirtualPhase,
    ) -> Result<VirtualScheduleId, VirtualCanSessionError> {
        let now = self.now();
        Ok(self
            .scheduler
            .schedule_periodic_at(now, first_due, period, phase)?)
    }

    /// Advances only far enough to release the next due fixture wake-up.
    ///
    /// Call this repeatedly until it returns [`VirtualScheduleStep::ReachedTarget`].
    /// Between `Due` steps the fixture may send frames or schedule same-time
    /// work; it may not manually advance the session clock.
    pub fn advance_to_next_due(
        &mut self,
        target: VirtualInstant,
    ) -> Result<VirtualScheduleStep, VirtualCanSessionError> {
        let now = self.now();
        let step = self.scheduler.next_step(now, target)?;
        match step {
            VirtualScheduleStep::Due(work) => self.clock.advance_to(work.due())?,
            VirtualScheduleStep::ReachedTarget => self.clock.advance_to(target)?,
        }
        Ok(step)
    }

    /// Returns the number of fixture wake-ups still waiting in this session.
    #[must_use]
    pub fn pending_scheduled_work_count(&self) -> usize {
        self.scheduler.pending_count()
    }

    /// Registers one simulated actor as a logical receiver on a virtual bus.
    ///
    /// Registering a receiver does not add trace rows or affect time. An actor
    /// may transmit without also being registered as a receiver.
    pub fn register_receiver(
        &mut self,
        endpoint: CanEndpointId,
        actor: VirtualActorId,
    ) -> Result<(), VirtualCanSessionError> {
        let bus = self
            .buses
            .get_mut(&endpoint)
            .ok_or(VirtualCanSessionError::UnknownEndpoint { endpoint })?;
        if bus.receivers.contains_key(&actor) {
            return Err(VirtualCanSessionError::ReceiverAlreadyRegistered { endpoint, actor });
        }

        bus.receivers.insert(actor, Vec::new());
        Ok(())
    }

    /// Returns immutable received frames for a registered simulated actor.
    ///
    /// Each accepted transmission is delivered once to every registered actor
    /// other than its sender; a receiver mailbox is not another trace capture
    /// point. A future named loopback mode can opt into self-delivery.
    pub fn received_by(
        &self,
        endpoint: CanEndpointId,
        actor: VirtualActorId,
    ) -> Result<&[CanFrame], VirtualCanSessionError> {
        let bus = self
            .buses
            .get(&endpoint)
            .ok_or(VirtualCanSessionError::UnknownEndpoint { endpoint })?;
        bus.receivers
            .get(&actor)
            .map(Vec::as_slice)
            .ok_or(VirtualCanSessionError::UnknownReceiver { endpoint, actor })
    }

    /// Removes and returns frames delivered to one fixture receiver mailbox.
    ///
    /// Draining only consumes the fixture-facing logical-delivery queue. It
    /// never alters the canonical journal or creates/removes trace observations.
    pub fn drain_received_by(
        &mut self,
        endpoint: CanEndpointId,
        actor: VirtualActorId,
    ) -> Result<Vec<CanFrame>, VirtualCanSessionError> {
        let bus = self
            .buses
            .get_mut(&endpoint)
            .ok_or(VirtualCanSessionError::UnknownEndpoint { endpoint })?;
        let mailbox = bus
            .receivers
            .get_mut(&actor)
            .ok_or(VirtualCanSessionError::UnknownReceiver { endpoint, actor })?;
        Ok(std::mem::take(mailbox))
    }

    /// Returns the one canonical in-memory journal shared by all virtual buses.
    #[must_use]
    pub const fn journal(&self) -> &CanJournal {
        &self.journal
    }

    pub(crate) fn release_recorded_journal(&mut self) -> usize {
        self.journal.release_retained()
    }

    pub(crate) fn recording_preflight_for_transmit(
        &self,
        endpoint: CanEndpointId,
        frame: &CanFrame,
    ) -> VirtualRecordingPreflight {
        self.transmit_journal_plan(endpoint)
            .recording_preflight(frame)
    }

    /// Appends recorder-owned health evidence at the current virtual instant.
    ///
    /// This is crate-private so a recording coordinator can preserve typed
    /// session order without exposing arbitrary journal mutation to fixtures,
    /// UI code, or adapters.
    pub(crate) fn append_recording_fact(
        &mut self,
        payload: CanJournalPayload,
    ) -> Result<(), VirtualCanSessionError> {
        self.journal.append(self.now(), payload)?;
        Ok(())
    }

    /// Transmits one already-validated raw CAN frame on the selected virtual bus.
    ///
    /// For a registered bus, successful virtual transport emits at the current
    /// virtual instant: intent, acceptance, exactly one `VirtualBusMonitor`
    /// observation, logical receiver delivery, then completion. For an unknown
    /// endpoint it emits intent then terminal rejection, with no observation or
    /// receiver delivery. Neither outcome asserts wire timing, CAN ACK, ECU
    /// semantic acceptance, or mechanical movement.
    pub fn transmit(
        &mut self,
        endpoint: CanEndpointId,
        sender: VirtualActorId,
        frame: CanFrame,
    ) -> Result<VirtualTransmitResult, VirtualCanSessionError> {
        let plan = self.transmit_journal_plan(endpoint);
        self.journal
            .ensure_capacity_for(plan.journal_fact_count())?;
        let tx_id = self.allocate_tx_id()?;
        let at = self.now();

        self.journal.append(
            at,
            CanJournalPayload::TransmitIntent(CanTransmitIntent::new(
                tx_id,
                endpoint,
                CanTransmitOrigin::VirtualActor(sender),
                frame.clone(),
            )),
        )?;

        if matches!(plan, VirtualTransmitJournalPlan::RejectedUnknownEndpoint) {
            let reason = CanTxRejectReason::UnknownEndpoint;
            self.journal.append(
                at,
                CanJournalPayload::TransmitRejected(CanTxRejected::new(tx_id, endpoint, reason)),
            )?;
            return Ok(VirtualTransmitResult::Rejected { tx_id, reason });
        }

        self.journal.append(
            at,
            CanJournalPayload::TransmitAccepted(CanTxAccepted::new(tx_id, endpoint)),
        )?;
        self.journal.append(
            at,
            CanJournalPayload::FrameObserved(CanFrameObserved::new(
                endpoint,
                frame.clone(),
                CanCapturePoint::VirtualBusMonitor,
                CanObservationProvenance::VirtualActor(sender),
                Some(tx_id),
            )),
        )?;

        let bus = self
            .buses
            .get_mut(&endpoint)
            .expect("endpoint existence was checked before virtual delivery");
        for (receiver, mailbox) in &mut bus.receivers {
            if *receiver != sender {
                mailbox.push(frame.clone());
            }
        }

        self.journal.append(
            at,
            CanJournalPayload::TransmitCompleted(CanTxCompleted::new(
                tx_id,
                endpoint,
                CanTxCompletionEvidence::VirtualBusDelivered,
            )),
        )?;

        Ok(VirtualTransmitResult::Delivered(tx_id))
    }

    fn transmit_journal_plan(&self, endpoint: CanEndpointId) -> VirtualTransmitJournalPlan {
        if self.buses.contains_key(&endpoint) {
            VirtualTransmitJournalPlan::Delivered
        } else {
            VirtualTransmitJournalPlan::RejectedUnknownEndpoint
        }
    }

    fn allocate_tx_id(&mut self) -> Result<CanTxId, VirtualCanSessionError> {
        let next = self
            .last_tx_id
            .checked_add(1)
            .ok_or(VirtualCanSessionError::TransmissionIdExhausted)?;
        self.last_tx_id = next;
        Ok(CanTxId::new(next))
    }
}

/// The recorder-relevant, transport-owned effect of one virtual transmission.
///
/// This deliberately derives queue admission from the same lifecycle plan used
/// by [`VirtualCanSession::transmit`]. It is crate-private until a later
/// recording contract selects an external operation budget representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct VirtualRecordingPreflight {
    pub(crate) event_count: usize,
    pub(crate) byte_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VirtualTransmitJournalPlan {
    Delivered,
    RejectedUnknownEndpoint,
}

impl VirtualTransmitJournalPlan {
    const fn journal_fact_count(self) -> u64 {
        match self {
            Self::Delivered => 4,
            Self::RejectedUnknownEndpoint => 2,
        }
    }

    fn recording_preflight(self, frame: &CanFrame) -> VirtualRecordingPreflight {
        let frame_fact_bytes = CanJournalEntry::recording_queue_byte_len_for_frame(frame);
        let metadata_fact_bytes = CanJournalEntry::recording_queue_metadata_only_byte_len();
        match self {
            Self::Delivered => VirtualRecordingPreflight {
                event_count: 4,
                byte_count: frame_fact_bytes * 2 + metadata_fact_bytes * 2,
            },
            Self::RejectedUnknownEndpoint => VirtualRecordingPreflight {
                event_count: 2,
                byte_count: frame_fact_bytes + metadata_fact_bytes,
            },
        }
    }
}

#[derive(Debug, Default)]
struct VirtualBusState {
    receivers: BTreeMap<VirtualActorId, Vec<CanFrame>>,
}

/// The terminal virtual transport result for one attempted transmission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualTransmitResult {
    /// The virtual bus completed its logical receiver-delivery step.
    Delivered(CanTxId),
    /// The virtual transport rejected the request before observation or delivery.
    Rejected {
        /// The journal correlation identifier for this attempted transmission.
        tx_id: CanTxId,
        /// The exact preflight rejection reason.
        reason: CanTxRejectReason,
    },
}

impl VirtualTransmitResult {
    /// Returns the unique transmission correlation identifier for either result.
    #[must_use]
    pub const fn tx_id(self) -> CanTxId {
        match self {
            Self::Delivered(tx_id) | Self::Rejected { tx_id, .. } => tx_id,
        }
    }
}

/// Failure while operating the deliberately small virtual CAN session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VirtualCanSessionError {
    /// A bus with this endpoint identity is already present in the session.
    BusAlreadyRegistered {
        /// The duplicate bus endpoint.
        endpoint: CanEndpointId,
    },
    /// The selected endpoint has not been added to this virtual session.
    UnknownEndpoint {
        /// The missing bus endpoint.
        endpoint: CanEndpointId,
    },
    /// The requested receiver is already attached to the selected virtual bus.
    ReceiverAlreadyRegistered {
        /// The bus endpoint.
        endpoint: CanEndpointId,
        /// The duplicate receiver identity.
        actor: VirtualActorId,
    },
    /// The requested receiver is not attached to the selected virtual bus.
    UnknownReceiver {
        /// The bus endpoint.
        endpoint: CanEndpointId,
        /// The missing receiver identity.
        actor: VirtualActorId,
    },
    /// The session cannot allocate another unique logical transmission ID.
    TransmissionIdExhausted,
    /// The virtual clock rejected a requested time movement.
    Time(VirtualTimeError),
    /// The deterministic schedule rejected a wake-up or time movement.
    Scheduler(VirtualSchedulerError),
    /// The canonical in-memory journal cannot append the required lifecycle.
    Journal(CanJournalError),
}

impl fmt::Display for VirtualCanSessionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BusAlreadyRegistered { endpoint } => write!(
                formatter,
                "virtual CAN endpoint {} is already registered",
                endpoint.value()
            ),
            Self::UnknownEndpoint { endpoint } => write!(
                formatter,
                "virtual CAN endpoint {} is not registered",
                endpoint.value()
            ),
            Self::ReceiverAlreadyRegistered { endpoint, actor } => write!(
                formatter,
                "virtual receiver {} is already registered on endpoint {}",
                actor.value(),
                endpoint.value()
            ),
            Self::UnknownReceiver { endpoint, actor } => write!(
                formatter,
                "virtual receiver {} is not registered on endpoint {}",
                actor.value(),
                endpoint.value()
            ),
            Self::TransmissionIdExhausted => {
                write!(
                    formatter,
                    "virtual CAN transmission identifier is exhausted"
                )
            }
            Self::Time(error) => write!(formatter, "virtual CAN time error: {error}"),
            Self::Scheduler(error) => write!(formatter, "virtual CAN scheduler error: {error}"),
            Self::Journal(error) => write!(formatter, "virtual CAN journal error: {error}"),
        }
    }
}

impl Error for VirtualCanSessionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Journal(error) => Some(error),
            Self::Time(error) => Some(error),
            Self::Scheduler(error) => Some(error),
            Self::BusAlreadyRegistered { .. }
            | Self::UnknownEndpoint { .. }
            | Self::ReceiverAlreadyRegistered { .. }
            | Self::UnknownReceiver { .. }
            | Self::TransmissionIdExhausted => None,
        }
    }
}

impl From<CanJournalError> for VirtualCanSessionError {
    fn from(error: CanJournalError) -> Self {
        Self::Journal(error)
    }
}

impl From<VirtualTimeError> for VirtualCanSessionError {
    fn from(error: VirtualTimeError) -> Self {
        Self::Time(error)
    }
}

impl From<VirtualSchedulerError> for VirtualCanSessionError {
    fn from(error: VirtualSchedulerError) -> Self {
        Self::Scheduler(error)
    }
}
