//! Discrete, deterministic time for a virtual Cansim session.
//!
//! These values deliberately do not use `std::time::Instant`, `SystemTime`,
//! timers, or sleeps. A caller advances a [`VirtualClock`] explicitly, which
//! lets the simulator reproduce a scenario without waiting for wall time.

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
