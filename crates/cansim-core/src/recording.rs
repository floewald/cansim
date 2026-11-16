//! Recording-facing access to canonical journal facts.
//!
//! The in-memory journal is not durable or suitable for long capture. T2.1
//! adds only a deterministic virtual reference coordinator: it reserves a
//! bounded queue before one virtual transport operation runs, then drains that
//! queue into an inward-owned sink. It deliberately has no threads, wall time,
//! files, replay, physical-adapter path, or durable finalization claim.

use std::collections::VecDeque;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;
use std::sync::Arc;

use crate::virtual_bus::VirtualRecordingPreflight;
use crate::{
    CanEndpointId, CanFrame, CanJournal, CanJournalEntry, CanJournalError, CanJournalPayload,
    JournalSequence, RecordingBackpressureChanged, RecordingId, RecordingPersistenceGap,
    RecordingStarted, RecordingWriteFailed, RecordingWriteFailure, VirtualActorId,
    VirtualCanSession, VirtualCanSessionError, VirtualTransmitResult,
};

/// An inward-owned port for a recording adapter to receive canonical facts.
///
/// Implementations belong in an outer adapter layer. The port deliberately
/// receives the complete typed journal entry, not only raw frame observations:
/// transmit intent, lifecycle, controller/loss facts added later, and raw
/// observations retain their distinct analysis meaning.
pub trait CanJournalFactSink {
    /// Adapter-specific failure returned while accepting one fact.
    type Error;

    /// Reports whether an attempted append was accepted, rejected, or cannot
    /// be known after a writer-side fault.
    fn append(&mut self, entry: &CanJournalEntry) -> CanJournalFactSinkAppend<Self::Error>;
}

/// The result of one recording-writer append attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanJournalFactSinkAppend<E> {
    /// The writer definitely accepted the fact.
    Accepted,
    /// The writer definitely did not accept the fact, so a later retry is safe.
    Rejected(E),
    /// The writer may have accepted the fact before reporting a fault.
    ///
    /// Retrying could create duplicate evidence, so the T2.0 tap becomes
    /// terminal until later recorder-health/finalization work handles it.
    Indeterminate(E),
}

/// Failure while pumping one recording tap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanJournalFactTapError<E> {
    /// The caller attempted to use the tap with another journal/session.
    SourceChanged,
    /// The tap's next fact was released before this consumer accepted it.
    HistoryUnavailable,
    /// The sink definitely rejected the current fact; the tap remains retryable.
    Rejected(E),
    /// The sink may have accepted the current fact; the tap becomes terminal.
    Indeterminate(E),
    /// A prior append was indeterminate, so retrying would risk duplication.
    IndeterminatePreviousAppend,
}

/// Failure to start the virtual-only T2.0 tap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanJournalFactTapStartError {
    /// T2.0 permits recording only before the selected virtual journal has facts.
    JournalAlreadyContainsFacts,
}

/// A passive cursor over canonical session facts for one recording consumer.
///
/// The tap advances only after its sink accepts an entry. After a definite
/// rejection, the next call starts again at that entry; an indeterminate append
/// instead becomes terminal to avoid a duplicate. This cursor has no queue
/// limit or durable semantics; those are intentionally T2.1/T2.2 work.
#[derive(Debug)]
pub struct CanJournalFactTap {
    source_marker: Arc<()>,
    accepted_count: u64,
    terminal_after_indeterminate_append: bool,
}

impl CanJournalFactTap {
    /// Starts only for an empty, newly selected virtual session journal.
    ///
    /// Binding to the journal identity prevents a cursor from silently skipping
    /// facts when reused with another session. Starting after facts exist would
    /// record unmarked prehistory, which is intentionally deferred beyond T2.0.
    pub fn for_new_virtual_session(
        journal: &CanJournal,
    ) -> Result<Self, CanJournalFactTapStartError> {
        if journal.appended_count() != 0 {
            return Err(CanJournalFactTapStartError::JournalAlreadyContainsFacts);
        }

        Ok(Self {
            source_marker: Arc::clone(journal.source_marker()),
            accepted_count: 0,
            terminal_after_indeterminate_append: false,
        })
    }

    /// Offers all not-yet-accepted canonical facts to one sink in append order.
    ///
    /// Returns the number of entries accepted during this call. It neither
    /// changes the journal nor advances virtual time, receiver mailboxes, or
    /// fixture state.
    pub fn pump_into<S: CanJournalFactSink>(
        &mut self,
        journal: &CanJournal,
        sink: &mut S,
    ) -> Result<usize, CanJournalFactTapError<S::Error>> {
        if !Arc::ptr_eq(&self.source_marker, journal.source_marker()) {
            return Err(CanJournalFactTapError::SourceChanged);
        }
        if self.terminal_after_indeterminate_append {
            return Err(CanJournalFactTapError::IndeterminatePreviousAppend);
        }

        let offset = self
            .accepted_count
            .checked_sub(journal.released_count())
            .ok_or(CanJournalFactTapError::HistoryUnavailable)?;
        let offset =
            usize::try_from(offset).map_err(|_| CanJournalFactTapError::HistoryUnavailable)?;
        let entries = journal.entries();
        if offset > entries.len() {
            return Err(CanJournalFactTapError::HistoryUnavailable);
        }
        let mut accepted = 0;

        for entry in &entries[offset..] {
            match sink.append(entry) {
                CanJournalFactSinkAppend::Accepted => {
                    self.accepted_count += 1;
                    accepted += 1;
                }
                CanJournalFactSinkAppend::Rejected(error) => {
                    return Err(CanJournalFactTapError::Rejected(error));
                }
                CanJournalFactSinkAppend::Indeterminate(error) => {
                    self.terminal_after_indeterminate_append = true;
                    return Err(CanJournalFactTapError::Indeterminate(error));
                }
            }
        }

        Ok(accepted)
    }

    fn is_bound_to(&self, journal: &CanJournal) -> bool {
        Arc::ptr_eq(&self.source_marker, journal.source_marker())
    }

    fn is_caught_up_with(&self, journal: &CanJournal) -> bool {
        self.is_bound_to(journal) && self.accepted_count == journal.appended_count()
    }
}

/// The fixed queue limits of the virtual recorder reference implementation.
///
/// Bytes use T2.1's deterministic in-memory accounting units, not a durable
/// file-format size or an operating-system allocation measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualRecordingCapacity {
    max_events: usize,
    max_bytes: usize,
}

impl VirtualRecordingCapacity {
    /// Creates non-zero event and byte limits.
    pub fn new(max_events: usize, max_bytes: usize) -> Result<Self, VirtualRecordingCapacityError> {
        if max_events == 0 {
            return Err(VirtualRecordingCapacityError::ZeroEventLimit);
        }
        if max_bytes == 0 {
            return Err(VirtualRecordingCapacityError::ZeroByteLimit);
        }

        Ok(Self {
            max_events,
            max_bytes,
        })
    }
}

/// Invalid virtual-recorder capacity configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualRecordingCapacityError {
    /// A queue must have room for at least one fact.
    ZeroEventLimit,
    /// A queue must have a positive byte-accounting limit.
    ZeroByteLimit,
}

impl fmt::Display for VirtualRecordingCapacityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroEventLimit => {
                write!(formatter, "virtual recording event limit must be non-zero")
            }
            Self::ZeroByteLimit => {
                write!(formatter, "virtual recording byte limit must be non-zero")
            }
        }
    }
}

impl Error for VirtualRecordingCapacityError {}

/// Observable capture health of the virtual recorder reference.
///
/// The canonical journal retains transitions and writer-failure evidence when
/// the protected path can retain them. This snapshot says whether the current
/// attempt may ever receive a clean finalization marker; T2.1b does not create
/// such a marker or claim a durable commit horizon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualRecordingHealth {
    /// The queue and last sink interaction are healthy.
    Healthy,
    /// A declared source operation did not fit before it could mutate the session.
    Backpressured,
    /// Legacy coordinator-local retryable sink state without canonical facts.
    SinkRejected,
    /// Legacy coordinator-local indeterminate sink state without canonical facts.
    Indeterminate,
    /// A retryable writer failure was retained as canonical evidence.
    Degraded,
    /// A writer may have accepted a fact, so the recording is unfinalizable.
    Failed,
    /// Required protected health evidence could not itself be retained.
    Unclean,
    /// The transport produced facts that differed from its pre-admitted plan.
    ///
    /// This is a fail-closed programming-invariant state; T2.1a never queues
    /// beyond its limits and does not pretend those facts were recorded.
    AdmissionFailed,
}

/// One virtual recording attempt's identity and current truthful status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualRecordingStatus {
    recording_id: RecordingId,
    health: VirtualRecordingHealth,
    pending_fact_count: usize,
}

impl VirtualRecordingStatus {
    /// Returns the application-selected recording identity.
    #[must_use]
    pub const fn recording_id(self) -> RecordingId {
        self.recording_id
    }

    /// Returns the current virtual-reference health state.
    #[must_use]
    pub const fn health(self) -> VirtualRecordingHealth {
        self.health
    }

    /// Returns the number of canonical facts retained by this coordinator but
    /// not yet definitely accepted by its selected sink.
    #[must_use]
    pub const fn pending_fact_count(self) -> usize {
        self.pending_fact_count
    }
}

/// Failure while beginning an identified virtual recording attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualRecordingStartError {
    /// Zero is reserved for the legacy T2.1a coordinator without identity.
    ZeroRecordingId,
    /// Recording can only begin before this virtual journal has facts.
    JournalAlreadyContainsFacts,
    /// The canonical journal could not retain the required start fact.
    Journal(CanJournalError),
}

impl From<CanJournalFactTapStartError> for VirtualRecordingStartError {
    fn from(error: CanJournalFactTapStartError) -> Self {
        match error {
            CanJournalFactTapStartError::JournalAlreadyContainsFacts => {
                Self::JournalAlreadyContainsFacts
            }
        }
    }
}

impl From<CanJournalError> for VirtualRecordingStartError {
    fn from(error: CanJournalError) -> Self {
        Self::Journal(error)
    }
}

/// A virtual-only coordinator over a bounded queue of complete journal facts.
///
/// Its [`Self::transmit`] method is the sole declared journal-producing
/// operation in T2.1. It must be used from a new, otherwise untouched virtual
/// session. Directly mutating that session is detected before the next managed
/// operation, but cannot retroactively make those outside facts recorded.
#[derive(Debug)]
pub struct VirtualRecordingCoordinator {
    tap: CanJournalFactTap,
    capacity: VirtualRecordingCapacity,
    queued: VecDeque<CanJournalEntry>,
    queued_bytes: usize,
    protected: Option<CanJournalEntry>,
    recording_id: RecordingId,
    health: VirtualRecordingHealth,
    identified_drain_only: bool,
    accepted_through: Option<u64>,
}

impl VirtualRecordingCoordinator {
    /// Binds a recorder to a newly created, empty virtual session journal.
    pub fn for_new_virtual_session(
        journal: &CanJournal,
        capacity: VirtualRecordingCapacity,
    ) -> Result<Self, CanJournalFactTapStartError> {
        Ok(Self {
            tap: CanJournalFactTap::for_new_virtual_session(journal)?,
            capacity,
            queued: VecDeque::new(),
            queued_bytes: 0,
            protected: None,
            recording_id: RecordingId::new(0),
            health: VirtualRecordingHealth::Healthy,
            identified_drain_only: true,
            accepted_through: None,
        })
    }

    /// Starts an identified recording for a newly created virtual session.
    ///
    /// The start fact uses a one-fact protected in-memory path, separate from
    /// the bounded transport queue. A later durable recorder must still prove
    /// that this fact reached a committed artifact; T2.1b makes no such claim.
    pub fn start_new_virtual_session(
        session: &mut VirtualCanSession,
        recording_id: RecordingId,
        capacity: VirtualRecordingCapacity,
    ) -> Result<Self, VirtualRecordingStartError> {
        if recording_id.value() == 0 {
            return Err(VirtualRecordingStartError::ZeroRecordingId);
        }
        let mut tap = CanJournalFactTap::for_new_virtual_session(session.journal())?;
        session
            .append_recording_fact(CanJournalPayload::RecordingStarted(RecordingStarted::new(
                recording_id,
            )))
            .map_err(|error| match error {
                VirtualCanSessionError::Journal(error) => {
                    VirtualRecordingStartError::Journal(error)
                }
                _ => unreachable!("recording fact append only fails through the journal"),
            })?;
        let started = session
            .journal()
            .entries()
            .last()
            .expect("the just-appended recording-start fact must exist")
            .clone();
        tap.accepted_count = 1;

        Ok(Self {
            tap,
            capacity,
            queued: VecDeque::new(),
            queued_bytes: 0,
            protected: Some(started),
            recording_id,
            health: VirtualRecordingHealth::Healthy,
            identified_drain_only: true,
            accepted_through: None,
        })
    }

    /// Releases only a completely sink-accepted identified prefix. Acceptance is
    /// not proof of durable storage; the adapter owns its commit guarantee.
    pub fn release_accepted_prefix(
        &mut self,
        session: &mut VirtualCanSession,
    ) -> Result<usize, VirtualRecordingCoordinatorError<Infallible>> {
        if !self.tap.is_bound_to(session.journal()) {
            return Err(VirtualRecordingCoordinatorError::SourceChanged);
        }
        if !self.tap.is_caught_up_with(session.journal()) {
            return Err(VirtualRecordingCoordinatorError::UnmanagedJournalFactsPresent);
        }
        if self.recording_id.value() == 0
            || !self.identified_drain_only
            || self.health != VirtualRecordingHealth::Healthy
            || self.status().pending_fact_count() != 0
            || self.accepted_through != Some(session.journal().appended_count())
        {
            return Err(VirtualRecordingCoordinatorError::RecordingUnfinalized);
        }
        Ok(session.release_recorded_journal())
    }

    /// Returns the explicit coordinator-local capture state.
    #[must_use]
    pub const fn health(&self) -> VirtualRecordingHealth {
        self.health
    }

    /// Returns the recording identity, health, and coordinator-owned pending count.
    #[must_use]
    pub fn status(&self) -> VirtualRecordingStatus {
        VirtualRecordingStatus {
            recording_id: self.recording_id,
            health: self.health,
            pending_fact_count: self.queued.len() + usize::from(self.protected.is_some()),
        }
    }

    /// Returns status after checking the bound session has no facts that this
    /// coordinator failed to capture. This is the status API for any
    /// session-facing analysis decision. T2.1b has no finalization decision or
    /// positive durable-completion signal.
    pub fn status_for_session(
        &mut self,
        session: &VirtualCanSession,
    ) -> Result<VirtualRecordingStatus, VirtualRecordingCoordinatorError<Infallible>> {
        if !self.tap.is_bound_to(session.journal()) {
            self.health = VirtualRecordingHealth::Unclean;
            return Err(VirtualRecordingCoordinatorError::SourceChanged);
        }
        if !self.tap.is_caught_up_with(session.journal()) {
            self.health = VirtualRecordingHealth::Unclean;
            return Err(VirtualRecordingCoordinatorError::UnmanagedJournalFactsPresent);
        }
        Ok(self.status())
    }

    /// Returns the number of complete canonical facts awaiting sink acceptance.
    #[must_use]
    pub fn queued_event_count(&self) -> usize {
        self.queued.len()
    }

    /// Returns the deterministic T2.1 byte-accounting total awaiting acceptance.
    #[must_use]
    pub const fn queued_byte_count(&self) -> usize {
        self.queued_bytes
    }

    /// Pre-admits and performs one virtual transmission.
    ///
    /// The complete transport lifecycle is reserved before the virtual session
    /// receives the request. A rejection therefore leaves virtual time,
    /// journal sequence, logical mailboxes, and transmission-ID allocation
    /// unchanged. This reference only covers the current `transmit` operation;
    /// scheduler/fixture work and direct session mutation remain later work.
    pub fn transmit(
        &mut self,
        session: &mut VirtualCanSession,
        endpoint: CanEndpointId,
        sender: VirtualActorId,
        frame: CanFrame,
    ) -> Result<VirtualTransmitResult, VirtualRecordingCoordinatorError<Infallible>> {
        if self.health == VirtualRecordingHealth::Indeterminate {
            return Err(VirtualRecordingCoordinatorError::IndeterminatePreviousAppend);
        }
        if matches!(
            self.health,
            VirtualRecordingHealth::AdmissionFailed
                | VirtualRecordingHealth::Failed
                | VirtualRecordingHealth::Unclean
        ) {
            return Err(VirtualRecordingCoordinatorError::RecordingUnfinalized);
        }
        if !self.tap.is_bound_to(session.journal()) {
            return Err(VirtualRecordingCoordinatorError::SourceChanged);
        }
        if !self.tap.is_caught_up_with(session.journal()) {
            return Err(VirtualRecordingCoordinatorError::UnmanagedJournalFactsPresent);
        }
        if self.recording_id.value() != 0
            && matches!(
                self.protected.as_ref().map(CanJournalEntry::payload),
                Some(CanJournalPayload::RecordingStarted(_))
            )
        {
            return Err(VirtualRecordingCoordinatorError::RecordingStartPending);
        }

        let required = session.recording_preflight_for_transmit(endpoint, &frame);
        let available_events = self.capacity.max_events - self.queued.len();
        let available_bytes = self.capacity.max_bytes - self.queued_bytes;
        if required.event_count > available_events || required.byte_count > available_bytes {
            if self.recording_id.value() != 0
                && self.health != VirtualRecordingHealth::Backpressured
                && !self.append_protected_fact(
                    session,
                    CanJournalPayload::RecordingBackpressureChanged(
                        RecordingBackpressureChanged::new(self.recording_id, true),
                    ),
                )
            {
                return Err(VirtualRecordingCoordinatorError::RecordingUnfinalized);
            }
            self.health = VirtualRecordingHealth::Backpressured;
            return Err(VirtualRecordingCoordinatorError::Backpressured {
                required_events: required.event_count,
                available_events,
                required_bytes: required.byte_count,
                available_bytes,
            });
        }

        if self.recording_id.value() != 0 && self.health == VirtualRecordingHealth::Backpressured {
            if !self.append_protected_fact(
                session,
                CanJournalPayload::RecordingBackpressureChanged(RecordingBackpressureChanged::new(
                    self.recording_id,
                    false,
                )),
            ) {
                return Err(VirtualRecordingCoordinatorError::RecordingUnfinalized);
            }
            self.health = VirtualRecordingHealth::Healthy;
        }

        let result = session.transmit(endpoint, sender, frame)?;
        self.capture_new_facts(session, required)?;
        Ok(result)
    }

    /// Offers queued facts to one inward-owned sink in canonical append order.
    ///
    /// A definite rejection keeps the current fact queued and remains retryable.
    /// An indeterminate result is terminal because retry could duplicate it.
    pub fn drain_into<S: CanJournalFactSink>(
        &mut self,
        sink: &mut S,
    ) -> Result<usize, VirtualRecordingCoordinatorError<S::Error>> {
        if self.recording_id.value() != 0 {
            self.identified_drain_only = false;
        }
        if self.health == VirtualRecordingHealth::Indeterminate {
            return Err(VirtualRecordingCoordinatorError::IndeterminatePreviousAppend);
        }

        let mut accepted = 0;
        while let Some(entry) = self.queued.front() {
            match sink.append(entry) {
                CanJournalFactSinkAppend::Accepted => {
                    let entry = self
                        .queued
                        .pop_front()
                        .expect("a queued front was just observed");
                    self.queued_bytes -= entry.recording_queue_byte_len();
                    accepted += 1;
                }
                CanJournalFactSinkAppend::Rejected(error) => {
                    self.health = VirtualRecordingHealth::SinkRejected;
                    return Err(VirtualRecordingCoordinatorError::SinkRejected(error));
                }
                CanJournalFactSinkAppend::Indeterminate(error) => {
                    self.health = VirtualRecordingHealth::Indeterminate;
                    return Err(VirtualRecordingCoordinatorError::SinkIndeterminate(error));
                }
            }
        }

        if self.health != VirtualRecordingHealth::AdmissionFailed {
            self.health = VirtualRecordingHealth::Healthy;
        }
        Ok(accepted)
    }

    /// Drains an identified virtual recording while retaining canonical health
    /// evidence at the current session sequence.
    ///
    /// This method is the T2.1b path. It does not establish durable writer or
    /// artifact continuity across calls; T2.2 must define that boundary. The
    /// old [`Self::drain_into`] remains only for the coordinator-local T2.1a
    /// seam.
    pub fn drain_into_recording<S: CanJournalFactSink>(
        &mut self,
        session: &mut VirtualCanSession,
        sink: &mut S,
    ) -> Result<usize, VirtualRecordingCoordinatorError<S::Error>> {
        if !self.tap.is_bound_to(session.journal()) {
            self.health = VirtualRecordingHealth::Unclean;
            return Err(VirtualRecordingCoordinatorError::SourceChanged);
        }
        if !self.tap.is_caught_up_with(session.journal()) {
            self.health = VirtualRecordingHealth::Unclean;
            return Err(VirtualRecordingCoordinatorError::UnmanagedJournalFactsPresent);
        }
        if matches!(
            self.health,
            VirtualRecordingHealth::Failed
                | VirtualRecordingHealth::Unclean
                | VirtualRecordingHealth::AdmissionFailed
                | VirtualRecordingHealth::Indeterminate
        ) {
            return Err(VirtualRecordingCoordinatorError::RecordingUnfinalized);
        }

        let mut accepted = 0;
        while let Some(entry) = self.next_pending_entry() {
            match sink.append(entry) {
                CanJournalFactSinkAppend::Accepted => {
                    self.pop_next_pending_entry()
                        .expect("the just-observed pending entry must still exist");
                    accepted += 1;
                }
                CanJournalFactSinkAppend::Rejected(error) => {
                    if self.recording_id.value() != 0
                        && !self.append_protected_fact(
                            session,
                            CanJournalPayload::RecordingWriteFailed(RecordingWriteFailed::new(
                                self.recording_id,
                                RecordingWriteFailure::SinkRejected,
                            )),
                        )
                    {
                        self.health = VirtualRecordingHealth::Unclean;
                    } else {
                        self.health = VirtualRecordingHealth::Degraded;
                    }
                    return Err(VirtualRecordingCoordinatorError::SinkRejected(error));
                }
                CanJournalFactSinkAppend::Indeterminate(error) => {
                    if self.recording_id.value() != 0
                        && self.append_protected_fact(
                            session,
                            CanJournalPayload::RecordingWriteFailed(RecordingWriteFailed::new(
                                self.recording_id,
                                RecordingWriteFailure::SinkIndeterminate,
                            )),
                        )
                    {
                        self.health = VirtualRecordingHealth::Failed;
                    } else {
                        self.health = VirtualRecordingHealth::Unclean;
                    }
                    return Err(VirtualRecordingCoordinatorError::SinkIndeterminate(error));
                }
            }
        }

        if self.recording_id.value() != 0
            && self.identified_drain_only
            && self.health == VirtualRecordingHealth::Healthy
        {
            self.accepted_through = Some(session.journal().appended_count());
        }
        Ok(accepted)
    }

    /// Emits a confirmed recorder-persistence gap for facts Cansim already
    /// journaled but an inward recorder can establish it did not retain.
    ///
    /// This is deliberately not used for virtual pre-admission backpressure or
    /// an indeterminate writer result: neither proves an omitted range. It
    /// cannot describe adapter-ingress loss because Cansim has no journal range
    /// for source traffic it never received.
    pub fn report_confirmed_persistence_gap(
        &mut self,
        session: &mut VirtualCanSession,
        first_missing: JournalSequence,
        last_missing: JournalSequence,
    ) -> Result<(), VirtualRecordingCoordinatorError<Infallible>> {
        if matches!(
            self.health,
            VirtualRecordingHealth::Failed
                | VirtualRecordingHealth::Unclean
                | VirtualRecordingHealth::AdmissionFailed
                | VirtualRecordingHealth::Indeterminate
        ) {
            return Err(VirtualRecordingCoordinatorError::RecordingUnfinalized);
        }
        let last_known = JournalSequence::from_recorded(session.journal().appended_count())
            .ok_or(VirtualRecordingCoordinatorError::RecordingUnfinalized)?;
        if first_missing.value() == 0 || first_missing > last_missing || last_missing > last_known {
            return Err(
                VirtualRecordingCoordinatorError::InvalidPersistenceGapRange {
                    first_missing,
                    last_missing,
                    last_known,
                },
            );
        }
        if !self.append_protected_fact(
            session,
            CanJournalPayload::RecordingPersistenceGap(RecordingPersistenceGap::new(
                self.recording_id,
                first_missing,
                last_missing,
            )),
        ) {
            return Err(VirtualRecordingCoordinatorError::RecordingUnfinalized);
        }
        self.health = VirtualRecordingHealth::Degraded;
        Ok(())
    }

    fn next_pending_entry(&self) -> Option<&CanJournalEntry> {
        match (&self.protected, self.queued.front()) {
            (Some(protected), Some(queued)) => {
                if protected.sequence() < queued.sequence() {
                    Some(protected)
                } else {
                    Some(queued)
                }
            }
            (Some(protected), None) => Some(protected),
            (None, Some(queued)) => Some(queued),
            (None, None) => None,
        }
    }

    fn pop_next_pending_entry(&mut self) -> Option<CanJournalEntry> {
        let protected_is_next = matches!(
            (&self.protected, self.queued.front()),
            (Some(protected), Some(queued)) if protected.sequence() < queued.sequence()
        ) || (self.protected.is_some() && self.queued.is_empty());
        if protected_is_next {
            self.protected.take()
        } else {
            let entry = self.queued.pop_front()?;
            self.queued_bytes -= entry.recording_queue_byte_len();
            Some(entry)
        }
    }

    /// Appends exactly one protected health fact without using normal bounded
    /// transport capacity. If the one-fact path is occupied or the journal is
    /// no longer caught up, this recording becomes unclean rather than silently
    /// losing the health fact or fabricating a gap.
    fn append_protected_fact(
        &mut self,
        session: &mut VirtualCanSession,
        payload: CanJournalPayload,
    ) -> bool {
        if self.protected.is_some()
            || !self.tap.is_bound_to(session.journal())
            || !self.tap.is_caught_up_with(session.journal())
            || session.append_recording_fact(payload).is_err()
        {
            self.health = VirtualRecordingHealth::Unclean;
            return false;
        }

        let entry = session
            .journal()
            .entries()
            .last()
            .expect("the just-appended protected recording fact must exist")
            .clone();
        self.tap.accepted_count += 1;
        self.protected = Some(entry);
        true
    }

    fn capture_new_facts(
        &mut self,
        session: &VirtualCanSession,
        expected: VirtualRecordingPreflight,
    ) -> Result<(), VirtualRecordingCoordinatorError<Infallible>> {
        let offset = self
            .tap
            .accepted_count
            .checked_sub(session.journal().released_count())
            .and_then(|offset| usize::try_from(offset).ok())
            .filter(|offset| *offset <= session.journal().entries().len())
            .ok_or(VirtualRecordingCoordinatorError::UnmanagedJournalFactsPresent)?;
        let pending_entries = &session.journal().entries()[offset..];
        let actual = VirtualRecordingPreflight {
            event_count: pending_entries.len(),
            byte_count: pending_entries
                .iter()
                .map(CanJournalEntry::recording_queue_byte_len)
                .sum(),
        };
        let available_events = self.capacity.max_events - self.queued.len();
        let available_bytes = self.capacity.max_bytes - self.queued_bytes;
        if actual != expected
            || actual.event_count > available_events
            || actual.byte_count > available_bytes
        {
            self.health = VirtualRecordingHealth::AdmissionFailed;
            return Err(VirtualRecordingCoordinatorError::PostAdmissionMismatch {
                expected_events: expected.event_count,
                actual_events: actual.event_count,
                expected_bytes: expected.byte_count,
                actual_bytes: actual.byte_count,
            });
        }

        let mut sink = QueuedFactSink {
            queued: &mut self.queued,
            queued_bytes: &mut self.queued_bytes,
        };
        match self.tap.pump_into(session.journal(), &mut sink) {
            Ok(accepted) if accepted == expected.event_count => Ok(()),
            Ok(accepted) => {
                self.health = VirtualRecordingHealth::AdmissionFailed;
                Err(VirtualRecordingCoordinatorError::PostAdmissionMismatch {
                    expected_events: expected.event_count,
                    actual_events: accepted,
                    expected_bytes: expected.byte_count,
                    actual_bytes: actual.byte_count,
                })
            }
            Err(CanJournalFactTapError::HistoryUnavailable) => {
                self.health = VirtualRecordingHealth::Unclean;
                Err(VirtualRecordingCoordinatorError::UnmanagedJournalFactsPresent)
            }
            Err(CanJournalFactTapError::SourceChanged) => {
                Err(VirtualRecordingCoordinatorError::SourceChanged)
            }
            Err(CanJournalFactTapError::IndeterminatePreviousAppend) => {
                Err(VirtualRecordingCoordinatorError::IndeterminatePreviousAppend)
            }
            Err(CanJournalFactTapError::Rejected(never))
            | Err(CanJournalFactTapError::Indeterminate(never)) => match never {},
        }
    }
}

struct QueuedFactSink<'a> {
    queued: &'a mut VecDeque<CanJournalEntry>,
    queued_bytes: &'a mut usize,
}

impl CanJournalFactSink for QueuedFactSink<'_> {
    type Error = Infallible;

    fn append(&mut self, entry: &CanJournalEntry) -> CanJournalFactSinkAppend<Self::Error> {
        *self.queued_bytes += entry.recording_queue_byte_len();
        self.queued.push_back(entry.clone());
        CanJournalFactSinkAppend::Accepted
    }
}

/// Failure while managing one virtual recorder queue or its sink.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VirtualRecordingCoordinatorError<E> {
    /// The protected canonical start fact has not yet reached the selected sink.
    /// No virtual source operation is admitted before the recording identity.
    RecordingStartPending,
    /// The next declared operation did not fit before it could mutate the source.
    Backpressured {
        /// Event slots required for the operation.
        required_events: usize,
        /// Event slots still available before the rejected operation.
        available_events: usize,
        /// Deterministic queue bytes required for the operation.
        required_bytes: usize,
        /// Deterministic queue bytes still available before the rejected operation.
        available_bytes: usize,
    },
    /// A coordinator was used with a different session journal.
    SourceChanged,
    /// Facts appeared outside T2.1's managed virtual operation.
    UnmanagedJournalFactsPresent,
    /// The sink definitely did not accept its current fact; retry is safe.
    SinkRejected(E),
    /// The sink may have accepted its current fact; retry would risk a duplicate.
    SinkIndeterminate(E),
    /// A previous sink result was indeterminate, so the coordinator is terminal.
    IndeterminatePreviousAppend,
    /// Canonical health evidence could not be retained, or a writer outcome
    /// made this attempt ineligible for a future clean finalization marker.
    RecordingUnfinalized,
    /// A requested persistence gap did not name an existing contiguous
    /// canonical range preceding its own detection fact.
    InvalidPersistenceGapRange {
        /// First claimed missing canonical sequence.
        first_missing: JournalSequence,
        /// Last claimed missing canonical sequence.
        last_missing: JournalSequence,
        /// Last canonical sequence known when the report was requested.
        last_known: JournalSequence,
    },
    /// The post-operation facts did not match the transport's reserved plan.
    ///
    /// This fail-closed invariant error leaves the queue within its configured
    /// bounds but cannot undo already-created canonical source facts.
    PostAdmissionMismatch {
        /// Fact count the transport declared before source mutation.
        expected_events: usize,
        /// Fact count actually produced by that operation.
        actual_events: usize,
        /// Deterministic queue bytes declared before source mutation.
        expected_bytes: usize,
        /// Deterministic queue bytes actually produced by that operation.
        actual_bytes: usize,
    },
    /// A prior admission-plan mismatch made the coordinator fail closed.
    AdmissionInvariantFailed,
    /// The virtual session itself rejected the requested operation.
    VirtualSession(VirtualCanSessionError),
}

impl<E> From<VirtualCanSessionError> for VirtualRecordingCoordinatorError<E> {
    fn from(error: VirtualCanSessionError) -> Self {
        Self::VirtualSession(error)
    }
}
