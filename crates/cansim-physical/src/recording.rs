//! Physical recording coordination, independent of serial, storage and UI.
//!
//! Unlike virtual work, incoming physical traffic cannot be pre-admitted or
//! paused by this queue. Overflow stops this recording, not the electrical bus.

use std::collections::VecDeque;

use cansim_core::RecordingId;

use crate::{PhysicalHistoryFact, PhysicalHistorySequence, PhysicalHistorySource};

/// Stable recording identity and origin passed to every writer operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalRecordingContext {
    pub recording_id: RecordingId,
    pub source: PhysicalHistorySource,
}

/// Writer acknowledgement, not a universal filesystem durability guarantee.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysicalRecordingSinkResult<E> {
    Accepted,
    /// The operation definitely did not commit. This checkpoint still stops
    /// on rejection; it has no retry/recovery policy.
    Rejected(E),
    /// The operation may have committed. Never automatically replay it.
    Indeterminate(E),
}

/// Inward-owned port implemented by a future incremental storage adapter.
///
/// Implementations must bind and validate the supplied context, append exactly
/// one unchanged fact on success, and confirm completion only after all facts.
/// `finish` receives the exact acknowledged count, including zero. Concrete
/// adapters must document their own sync/recovery guarantees.
pub trait PhysicalRecordingSink {
    type Error;

    fn append(
        &mut self,
        context: PhysicalRecordingContext,
        fact: &PhysicalHistoryFact,
    ) -> PhysicalRecordingSinkResult<Self::Error>;

    fn finish(
        &mut self,
        context: PhysicalRecordingContext,
        fact_count: u64,
    ) -> PhysicalRecordingSinkResult<Self::Error>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalRecordingConfigError {
    ZeroCapacity,
}

/// Stable failure kind for diagnostics; operation errors retain writer detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalRecordingFailure {
    QueueOverflow,
    AppendRejected,
    AppendIndeterminate,
    FinishRejected,
    FinishIndeterminate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalRecordingState {
    Capturing,
    Stopping,
    /// Only writer-confirmed structural completion, not source fidelity,
    /// hardware communication, or power-loss durability.
    Complete,
    Failed(PhysicalRecordingFailure),
}

/// Bounded status outside the queue, so overflow cannot erase its own evidence.
/// This checkpoint's status is in memory, not a durable recording-health fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalRecordingStatus {
    pub context: PhysicalRecordingContext,
    pub state: PhysicalRecordingState,
    pub admitted_facts: u64,
    pub sink_accepted_facts: u64,
    pub pending_facts: usize,
    /// First fact refused for queue exhaustion, not a count of lost CAN frames.
    pub first_refused_sequence: Option<PhysicalHistorySequence>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysicalRecordingError<E> {
    InvalidState,
    PendingFacts,
    ForeignSource,
    NonContiguousSequence { expected: Option<u64>, actual: u64 },
    QueueFull,
    WriterRejected(E),
    WriterIndeterminate(E),
}

/// Single-owner deterministic coordinator for an already accepted fact stream.
///
/// Local append order starts at one for a new recording. This does not reset or
/// reinterpret gateway stream sequence, timestamps, boot/configuration or raw
/// source loss. The caller must handle admission errors and stop intake after
/// failure. No method grants hardware transmission or opens an adapter.
pub struct PhysicalRecordingCoordinator<S: PhysicalRecordingSink> {
    context: PhysicalRecordingContext,
    capacity: usize,
    state: PhysicalRecordingState,
    admitted_facts: u64,
    sink_accepted_facts: u64,
    first_refused_sequence: Option<PhysicalHistorySequence>,
    pending: VecDeque<PhysicalHistoryFact>,
    sink: S,
}

impl<S: PhysicalRecordingSink> PhysicalRecordingCoordinator<S> {
    /// Owns the sink for the entire capture; callers cannot swap writers
    /// between acknowledgement and finalization.
    pub fn new(
        context: PhysicalRecordingContext,
        capacity: usize,
        sink: S,
    ) -> Result<Self, PhysicalRecordingConfigError> {
        if capacity == 0 {
            return Err(PhysicalRecordingConfigError::ZeroCapacity);
        }
        Ok(Self {
            context,
            capacity,
            state: PhysicalRecordingState::Capturing,
            admitted_facts: 0,
            sink_accepted_facts: 0,
            first_refused_sequence: None,
            pending: VecDeque::new(),
            sink,
        })
    }

    #[must_use]
    pub fn status(&self) -> PhysicalRecordingStatus {
        PhysicalRecordingStatus {
            context: self.context,
            state: self.state,
            admitted_facts: self.admitted_facts,
            sink_accepted_facts: self.sink_accepted_facts,
            pending_facts: self.pending.len(),
            first_refused_sequence: self.first_refused_sequence,
        }
    }

    /// Read-only writer inspection, useful for adapter diagnostics/test receipts.
    #[must_use]
    pub const fn sink(&self) -> &S {
        &self.sink
    }

    /// Enqueues one unchanged fact; success is not a persistence receipt.
    pub fn accept(
        &mut self,
        fact: &PhysicalHistoryFact,
    ) -> Result<(), PhysicalRecordingError<S::Error>> {
        if self.state != PhysicalRecordingState::Capturing {
            return Err(PhysicalRecordingError::InvalidState);
        }
        let matches_scope = |scope: crate::PhysicalEventScope| {
            scope.adapter() == self.context.source.adapter()
                && scope.channel() == self.context.source.channel()
        };
        let event = fact.event();
        if !event
            .gateway_metadata()
            .is_none_or(|m| matches_scope(m.scope()))
            || !event
                .host_metadata()
                .is_none_or(|m| m.last_known_scope().is_none_or(matches_scope))
        {
            return Err(PhysicalRecordingError::ForeignSource);
        }
        let expected = self.admitted_facts.checked_add(1);
        let actual = fact.append_sequence().value();
        if expected != Some(actual) {
            return Err(PhysicalRecordingError::NonContiguousSequence { expected, actual });
        }
        if self.pending.len() == self.capacity {
            // A physical producer cannot be rolled back. Preserve refusal
            // separately from the full queue and never finalize this as clean.
            self.first_refused_sequence = Some(fact.append_sequence());
            self.state = PhysicalRecordingState::Failed(PhysicalRecordingFailure::QueueOverflow);
            return Err(PhysicalRecordingError::QueueFull);
        }
        self.pending.push_back(fact.clone());
        self.admitted_facts = actual;
        Ok(())
    }

    /// Writes at most one fact. Overflow may drain its accepted prefix, but
    /// any writer failure disables all further writer operations.
    pub fn pump_one(&mut self) -> Result<bool, PhysicalRecordingError<S::Error>> {
        if !matches!(
            self.state,
            PhysicalRecordingState::Capturing
                | PhysicalRecordingState::Stopping
                | PhysicalRecordingState::Failed(PhysicalRecordingFailure::QueueOverflow)
        ) {
            return Err(PhysicalRecordingError::InvalidState);
        }
        let Some(fact) = self.pending.front() else {
            return Ok(false);
        };
        match self.sink.append(self.context, fact) {
            PhysicalRecordingSinkResult::Accepted => {
                self.pending.pop_front();
                self.sink_accepted_facts += 1;
                Ok(true)
            }
            PhysicalRecordingSinkResult::Rejected(error) => {
                self.state =
                    PhysicalRecordingState::Failed(PhysicalRecordingFailure::AppendRejected);
                Err(PhysicalRecordingError::WriterRejected(error))
            }
            PhysicalRecordingSinkResult::Indeterminate(error) => {
                // Keep the uncertain front fact for diagnostics, not for retry.
                self.state =
                    PhysicalRecordingState::Failed(PhysicalRecordingFailure::AppendIndeterminate);
                Err(PhysicalRecordingError::WriterIndeterminate(error))
            }
        }
    }

    /// Stops admission without discarding pending facts or confirming storage.
    pub fn stop(&mut self) -> Result<(), PhysicalRecordingError<S::Error>> {
        if self.state != PhysicalRecordingState::Capturing {
            return Err(PhysicalRecordingError::InvalidState);
        }
        self.state = PhysicalRecordingState::Stopping;
        Ok(())
    }

    /// Completes only a stopped, drained recording after writer confirmation.
    pub fn finish(&mut self) -> Result<(), PhysicalRecordingError<S::Error>> {
        if self.state != PhysicalRecordingState::Stopping {
            return Err(PhysicalRecordingError::InvalidState);
        }
        if !self.pending.is_empty() {
            return Err(PhysicalRecordingError::PendingFacts);
        }
        match self.sink.finish(self.context, self.sink_accepted_facts) {
            PhysicalRecordingSinkResult::Accepted => {
                self.state = PhysicalRecordingState::Complete;
                Ok(())
            }
            PhysicalRecordingSinkResult::Rejected(error) => {
                self.state =
                    PhysicalRecordingState::Failed(PhysicalRecordingFailure::FinishRejected);
                Err(PhysicalRecordingError::WriterRejected(error))
            }
            PhysicalRecordingSinkResult::Indeterminate(error) => {
                self.state =
                    PhysicalRecordingState::Failed(PhysicalRecordingFailure::FinishIndeterminate);
                Err(PhysicalRecordingError::WriterIndeterminate(error))
            }
        }
    }
}
