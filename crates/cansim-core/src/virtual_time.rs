//! Discrete, deterministic time and scheduling for a virtual Cansim session.
//!
//! These values deliberately do not use `std::time::Instant`, `SystemTime`,
//! timers, or sleeps. The virtual session advances time explicitly, which lets
//! a scenario reproduce its behavior without waiting for wall time.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

/// A nanosecond instant measured from the start of one virtual session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VirtualInstant(u64);

impl VirtualInstant {
    /// The initial instant of every virtual session.
    pub const ZERO: Self = Self(0);

    /// Creates an instant from nanoseconds since the virtual session began.
    #[must_use]
    pub const fn from_nanos(nanoseconds: u64) -> Self {
        Self(nanoseconds)
    }

    /// Returns nanoseconds since the virtual session began.
    #[must_use]
    pub const fn as_nanos(self) -> u64 {
        self.0
    }

    /// Adds a duration if the virtual time range is not exhausted.
    #[must_use]
    pub const fn checked_add(self, duration: VirtualDuration) -> Option<Self> {
        match self.0.checked_add(duration.0) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }

    /// Returns the elapsed virtual duration since an earlier instant.
    #[must_use]
    pub const fn checked_duration_since(self, earlier: Self) -> Option<VirtualDuration> {
        match self.0.checked_sub(earlier.0) {
            Some(value) => Some(VirtualDuration(value)),
            None => None,
        }
    }
}

/// A non-negative duration in virtual nanoseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VirtualDuration(u64);

impl VirtualDuration {
    /// A zero-length virtual duration.
    pub const ZERO: Self = Self(0);

    /// Creates a duration from nanoseconds.
    #[must_use]
    pub const fn from_nanos(nanoseconds: u64) -> Self {
        Self(nanoseconds)
    }

    /// Returns the duration in nanoseconds.
    #[must_use]
    pub const fn as_nanos(self) -> u64 {
        self.0
    }
}

/// A clock whose progress is controlled only by virtual-session operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualClock {
    now: VirtualInstant,
}

impl VirtualClock {
    /// Creates a clock at the virtual session epoch.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            now: VirtualInstant::ZERO,
        }
    }

    /// Returns the current virtual instant.
    #[must_use]
    pub const fn now(self) -> VirtualInstant {
        self.now
    }

    /// Advances to an explicit future (or equal) virtual instant.
    ///
    /// Moving backwards is rejected without changing the clock.
    pub fn advance_to(&mut self, target: VirtualInstant) -> Result<(), VirtualTimeError> {
        if target < self.now {
            return Err(VirtualTimeError::CannotMoveBackwards {
                now: self.now,
                target,
            });
        }

        self.now = target;
        Ok(())
    }

    /// Advances by a virtual duration using checked arithmetic.
    pub fn advance_by(&mut self, duration: VirtualDuration) -> Result<(), VirtualTimeError> {
        let target = self
            .now
            .checked_add(duration)
            .ok_or(VirtualTimeError::Overflow {
                now: self.now,
                duration,
            })?;
        self.now = target;
        Ok(())
    }
}

impl Default for VirtualClock {
    fn default() -> Self {
        Self::new()
    }
}

/// Failure to advance a virtual clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualTimeError {
    /// A caller attempted to move an already-progressed virtual clock backwards.
    CannotMoveBackwards {
        /// The clock's unchanged current time.
        now: VirtualInstant,
        /// The rejected earlier target.
        target: VirtualInstant,
    },
    /// Adding a duration would exceed the representable virtual time range.
    Overflow {
        /// The clock's unchanged current time.
        now: VirtualInstant,
        /// The duration that could not be applied.
        duration: VirtualDuration,
    },
}

impl fmt::Display for VirtualTimeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CannotMoveBackwards { now, target } => write!(
                formatter,
                "cannot move virtual time backwards from {} ns to {} ns",
                now.as_nanos(),
                target.as_nanos()
            ),
            Self::Overflow { now, duration } => write!(
                formatter,
                "advancing virtual time from {} ns by {} ns overflows",
                now.as_nanos(),
                duration.as_nanos()
            ),
        }
    }
}

impl Error for VirtualTimeError {}

/// A deterministic same-instant execution phase for a virtual scenario.
///
/// At a shared instant, input precedes plant evolution, which precedes
/// publication. Within one phase, registration sequence breaks ties.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum VirtualPhase {
    /// Scenario, panel, or received-command input is applied first.
    Input = 0,
    /// A plant or ECU state model updates after input.
    Plant = 1,
    /// Status and other externally visible publications happen last.
    Publish = 2,
}

/// An opaque identity for one scheduled logical wake-up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VirtualScheduleId(u64);

impl VirtualScheduleId {
    /// Returns the schedule identity for fixture-local dispatch or diagnostics.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// A deterministic virtual wake-up released to a fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScheduledVirtualWork {
    id: VirtualScheduleId,
    due: VirtualInstant,
    phase: VirtualPhase,
    registration_sequence: u64,
}

impl ScheduledVirtualWork {
    /// Returns the fixture-local schedule identity. Recurring work keeps it.
    #[must_use]
    pub const fn id(self) -> VirtualScheduleId {
        self.id
    }

    /// Returns the virtual instant at which the work is due.
    #[must_use]
    pub const fn due(self) -> VirtualInstant {
        self.due
    }

    /// Returns this wake-up's deterministic same-instant phase.
    #[must_use]
    pub const fn phase(self) -> VirtualPhase {
        self.phase
    }

    /// Returns the deterministic registration tie-break sequence.
    #[must_use]
    pub const fn registration_sequence(self) -> u64 {
        self.registration_sequence
    }
}

/// The result of advancing a virtual session's schedule toward a target instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualScheduleStep {
    /// One due wake-up was reached and the session clock now equals its due time.
    Due(ScheduledVirtualWork),
    /// No wake-up was due through the target and the session clock reached it.
    ReachedTarget,
}

/// A queue-only deterministic scheduler owned by a virtual session.
///
/// It stores no clock. Its owner supplies the current virtual time and advances
/// the one session clock when a [`VirtualScheduleStep`] is returned.
#[derive(Debug, Default)]
pub(crate) struct VirtualScheduler {
    queue: BTreeMap<ScheduledKey, QueuedSchedule>,
    last_schedule_id: u64,
    last_registration_sequence: u64,
    active_dispatch: Option<ActiveDispatch>,
    completed_phase: Option<ActiveDispatch>,
}

impl VirtualScheduler {
    pub(crate) fn schedule_at(
        &mut self,
        now: VirtualInstant,
        due: VirtualInstant,
        phase: VirtualPhase,
    ) -> Result<VirtualScheduleId, VirtualSchedulerError> {
        self.schedule(now, due, phase, None)
    }

    pub(crate) fn schedule_periodic_at(
        &mut self,
        now: VirtualInstant,
        first_due: VirtualInstant,
        period: VirtualDuration,
        phase: VirtualPhase,
    ) -> Result<VirtualScheduleId, VirtualSchedulerError> {
        if period == VirtualDuration::ZERO {
            return Err(VirtualSchedulerError::ZeroPeriod);
        }

        self.schedule(now, first_due, phase, Some(period))
    }

    pub(crate) fn pending_count(&self) -> usize {
        self.queue.len()
    }

    /// Refuses manual clock movement that would skip scheduled work.
    pub(crate) fn ensure_manual_advance_allowed(
        &self,
        now: VirtualInstant,
        target: VirtualInstant,
    ) -> Result<(), VirtualSchedulerError> {
        if target < now {
            return Err(VirtualSchedulerError::TargetBeforeNow { now, target });
        }
        if let Some(active) = self.active_dispatch
            && target != now
        {
            return Err(VirtualSchedulerError::ManualAdvanceDuringDispatch {
                at: active.due,
                target,
            });
        }
        if let Some((next, _)) = self.queue.first_key_value()
            && next.due <= target
        {
            return Err(VirtualSchedulerError::ManualAdvanceWouldSkipDueWork {
                due: next.due,
                target,
            });
        }

        Ok(())
    }

    /// Removes and returns the next due wake-up, or reports that the target is
    /// safe to reach directly. Calling this also marks any previous returned
    /// wake-up as handled, so same-time work can be scheduled between calls.
    pub(crate) fn next_step(
        &mut self,
        now: VirtualInstant,
        target: VirtualInstant,
    ) -> Result<VirtualScheduleStep, VirtualSchedulerError> {
        if target < now {
            return Err(VirtualSchedulerError::TargetBeforeNow { now, target });
        }
        if self
            .completed_phase
            .is_some_and(|completed| completed.due != now)
        {
            self.completed_phase = None;
        }
        if let Some(completed) = self.active_dispatch.take() {
            self.completed_phase = Some(completed);
        }

        let Some((first_key, first_schedule)) = self.queue.first_key_value() else {
            return Ok(VirtualScheduleStep::ReachedTarget);
        };
        if first_key.due > target {
            return Ok(VirtualScheduleStep::ReachedTarget);
        }

        let key = *first_key;
        let next_periodic_due =
            match first_schedule.period {
                Some(period) => key.due.checked_add(period).ok_or(
                    VirtualSchedulerError::PeriodicDueOverflow {
                        due: key.due,
                        period,
                    },
                )?,
                None => VirtualInstant::ZERO,
            };
        let (_, schedule) = self
            .queue
            .pop_first()
            .expect("first scheduled work existed before dispatch");

        if let Some(period) = schedule.period {
            self.queue.insert(
                ScheduledKey {
                    due: next_periodic_due,
                    phase: key.phase,
                    registration_sequence: key.registration_sequence,
                },
                QueuedSchedule {
                    id: schedule.id,
                    period: Some(period),
                },
            );
        }

        let work = ScheduledVirtualWork {
            id: schedule.id,
            due: key.due,
            phase: key.phase,
            registration_sequence: key.registration_sequence,
        };
        self.active_dispatch = Some(ActiveDispatch {
            due: work.due,
            phase: work.phase,
        });
        Ok(VirtualScheduleStep::Due(work))
    }

    fn schedule(
        &mut self,
        now: VirtualInstant,
        due: VirtualInstant,
        phase: VirtualPhase,
        period: Option<VirtualDuration>,
    ) -> Result<VirtualScheduleId, VirtualSchedulerError> {
        if due < now {
            return Err(VirtualSchedulerError::DueBeforeNow { now, due });
        }
        let active_phase = self
            .active_dispatch
            .filter(|active| due == active.due)
            .map(|active| active.phase);
        let completed_phase = self
            .completed_phase
            .filter(|completed| due == completed.due)
            .map(|completed| completed.phase);
        if let Some(watermark_phase) = active_phase.max(completed_phase)
            && phase < watermark_phase
        {
            return Err(VirtualSchedulerError::EarlierPhaseAtSameInstant {
                at: due,
                active_phase: watermark_phase,
                requested_phase: phase,
            });
        }

        let next_schedule_id = self
            .last_schedule_id
            .checked_add(1)
            .ok_or(VirtualSchedulerError::ScheduleIdExhausted)?;
        let next_registration_sequence = self
            .last_registration_sequence
            .checked_add(1)
            .ok_or(VirtualSchedulerError::RegistrationSequenceExhausted)?;
        let id = VirtualScheduleId(next_schedule_id);
        self.queue.insert(
            ScheduledKey {
                due,
                phase,
                registration_sequence: next_registration_sequence,
            },
            QueuedSchedule { id, period },
        );
        self.last_schedule_id = next_schedule_id;
        self.last_registration_sequence = next_registration_sequence;
        Ok(id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct ScheduledKey {
    due: VirtualInstant,
    phase: VirtualPhase,
    registration_sequence: u64,
}

#[derive(Debug, Clone, Copy)]
struct QueuedSchedule {
    id: VirtualScheduleId,
    period: Option<VirtualDuration>,
}

#[derive(Debug, Clone, Copy)]
struct ActiveDispatch {
    due: VirtualInstant,
    phase: VirtualPhase,
}

/// Failure to schedule or dispatch deterministic virtual work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualSchedulerError {
    /// A caller tried to advance virtual time backwards.
    TargetBeforeNow {
        /// The unchanged current virtual instant.
        now: VirtualInstant,
        /// The rejected earlier target.
        target: VirtualInstant,
    },
    /// A wake-up was requested before the current virtual instant.
    DueBeforeNow {
        /// The current virtual instant.
        now: VirtualInstant,
        /// The rejected past due instant.
        due: VirtualInstant,
    },
    /// A handler attempted same-time work in a phase that has already passed.
    EarlierPhaseAtSameInstant {
        /// The shared virtual instant.
        at: VirtualInstant,
        /// The phase currently being dispatched.
        active_phase: VirtualPhase,
        /// The rejected earlier phase.
        requested_phase: VirtualPhase,
    },
    /// Recurring work was configured with a zero-length period.
    ZeroPeriod,
    /// The scheduler cannot allocate another unique schedule identifier.
    ScheduleIdExhausted,
    /// The scheduler cannot allocate another registration tie-break sequence.
    RegistrationSequenceExhausted,
    /// The next recurrence would exceed the virtual time range.
    PeriodicDueOverflow {
        /// The current occurrence's due instant.
        due: VirtualInstant,
        /// The period that cannot be added.
        period: VirtualDuration,
    },
    /// Manual clock movement was attempted while a fixture handles a wake-up.
    ManualAdvanceDuringDispatch {
        /// The active wake-up instant.
        at: VirtualInstant,
        /// The rejected target.
        target: VirtualInstant,
    },
    /// Manual clock movement would skip the next due wake-up.
    ManualAdvanceWouldSkipDueWork {
        /// The wake-up that would have been skipped.
        due: VirtualInstant,
        /// The rejected target.
        target: VirtualInstant,
    },
}

impl fmt::Display for VirtualSchedulerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TargetBeforeNow { now, target } => write!(
                formatter,
                "cannot advance virtual schedule backwards from {} ns to {} ns",
                now.as_nanos(),
                target.as_nanos()
            ),
            Self::DueBeforeNow { now, due } => write!(
                formatter,
                "cannot schedule virtual work in the past: now is {} ns and due is {} ns",
                now.as_nanos(),
                due.as_nanos()
            ),
            Self::EarlierPhaseAtSameInstant {
                at,
                active_phase,
                requested_phase,
            } => write!(
                formatter,
                "cannot schedule phase {requested_phase:?} at {} ns after phase {active_phase:?} began",
                at.as_nanos()
            ),
            Self::ZeroPeriod => write!(
                formatter,
                "recurring virtual work requires a positive period"
            ),
            Self::ScheduleIdExhausted => {
                write!(formatter, "virtual schedule identifier is exhausted")
            }
            Self::RegistrationSequenceExhausted => write!(
                formatter,
                "virtual scheduler registration sequence is exhausted"
            ),
            Self::PeriodicDueOverflow { due, period } => write!(
                formatter,
                "recurring work due at {} ns cannot advance by {} ns",
                due.as_nanos(),
                period.as_nanos()
            ),
            Self::ManualAdvanceDuringDispatch { at, target } => write!(
                formatter,
                "cannot manually advance virtual time to {} ns while handling work due at {} ns",
                target.as_nanos(),
                at.as_nanos()
            ),
            Self::ManualAdvanceWouldSkipDueWork { due, target } => write!(
                formatter,
                "cannot manually advance virtual time to {} ns because work is due at {} ns",
                target.as_nanos(),
                due.as_nanos()
            ),
        }
    }
}

impl Error for VirtualSchedulerError {}
