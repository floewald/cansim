//! Pure, fixed-step target-position mechanics for `motor-target-v1`.

use std::error::Error;
use std::fmt;

/// The fixture's inclusive position range in visible full ticks.
pub const MAX_POSITION_TICKS: u16 = 1_000;
const CENTI_TICKS_PER_TICK: u32 = 100;
const MAX_POSITION_CENTI_TICKS: u32 = (MAX_POSITION_TICKS as u32) * CENTI_TICKS_PER_TICK;
const CENTI_TICKS_PER_10MS: u32 = 100;

/// One valid command decoded from the target fixture's wire contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetCommand {
    enabled: bool,
    target_ticks: u16,
}

impl TargetCommand {
    /// Creates an enabled command that moves toward `target_ticks`.
    pub fn move_to(target_ticks: u16) -> Result<Self, TargetCommandError> {
        if target_ticks > MAX_POSITION_TICKS {
            return Err(TargetCommandError::TargetOutOfRange { target_ticks });
        }
        Ok(Self {
            enabled: true,
            target_ticks,
        })
    }

    /// Creates the exact disabled wire command. The ECU converts it into a
    /// hold at its current plant position when it accepts the command.
    #[must_use]
    pub const fn stop() -> Self {
        Self {
            enabled: false,
            target_ticks: 0,
        }
    }

    /// Returns whether motion toward the target is enabled.
    #[must_use]
    pub const fn enabled(self) -> bool {
        self.enabled
    }

    /// Returns the command's wire target. It is zero for a disabled command.
    #[must_use]
    pub const fn target_ticks(self) -> u16 {
        self.target_ticks
    }
}

/// Failure to construct a fixture-local target command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetCommandError {
    /// The target is beyond the fixture's two mechanical end stops.
    TargetOutOfRange {
        /// The rejected target.
        target_ticks: u16,
    },
}

impl fmt::Display for TargetCommandError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TargetOutOfRange { target_ticks } => write!(
                formatter,
                "motor target {target_ticks} is outside the range 0..={MAX_POSITION_TICKS}"
            ),
        }
    }
}

impl Error for TargetCommandError {}

/// Deterministic position-only plant with no CAN or scheduler dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorPlant {
    position_centi_ticks: u32,
    moving: bool,
}

impl MotorPlant {
    /// Creates a stopped plant at the minimum end stop.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            position_centi_ticks: 0,
            moving: false,
        }
    }

    /// Returns the latest observable mechanical state.
    #[must_use]
    pub const fn state(&self) -> MotorPlantState {
        MotorPlantState {
            position_centi_ticks: self.position_centi_ticks,
            moving: self.moving,
        }
    }

    /// Runs one exact 10 ms tick. At the fixed rate of 100 visible ticks per
    /// second, the plant moves at most one visible tick per invocation.
    pub fn tick_toward(
        &mut self,
        enabled: bool,
        target_ticks: u16,
    ) -> Result<MotorPlantState, MotorPlantError> {
        if target_ticks > MAX_POSITION_TICKS {
            return Err(MotorPlantError::TargetOutOfRange { target_ticks });
        }
        if !enabled {
            self.moving = false;
            return Ok(self.state());
        }

        let target_centi_ticks = u32::from(target_ticks) * CENTI_TICKS_PER_TICK;
        if self.position_centi_ticks < target_centi_ticks {
            self.position_centi_ticks = self
                .position_centi_ticks
                .saturating_add(CENTI_TICKS_PER_10MS)
                .min(target_centi_ticks)
                .min(MAX_POSITION_CENTI_TICKS);
        } else if self.position_centi_ticks > target_centi_ticks {
            self.position_centi_ticks = self
                .position_centi_ticks
                .saturating_sub(CENTI_TICKS_PER_10MS)
                .max(target_centi_ticks);
        }
        self.moving = self.position_centi_ticks != target_centi_ticks;
        Ok(self.state())
    }

    /// Immediately holds the current position. This is used when a valid Stop
    /// reaches the ECU between periodic plant ticks, so a status published in
    /// that interval cannot contradict the command.
    pub(crate) fn hold(&mut self) -> MotorPlantState {
        self.moving = false;
        self.state()
    }
}

impl Default for MotorPlant {
    fn default() -> Self {
        Self::new()
    }
}

/// Failure to advance the bounded target-position plant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorPlantError {
    /// The requested target is outside fixture bounds.
    TargetOutOfRange {
        /// The rejected full-tick target.
        target_ticks: u16,
    },
}

impl fmt::Display for MotorPlantError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TargetOutOfRange { target_ticks } => write!(
                formatter,
                "motor target {target_ticks} is outside the range 0..={MAX_POSITION_TICKS}"
            ),
        }
    }
}

impl Error for MotorPlantError {}

/// Observable state after a plant tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorPlantState {
    position_centi_ticks: u32,
    moving: bool,
}

impl MotorPlantState {
    /// Returns exact internal position for deterministic tests.
    #[must_use]
    pub const fn position_centi_ticks(self) -> u32 {
        self.position_centi_ticks
    }

    /// Returns the visible full-tick position.
    #[must_use]
    pub const fn position_ticks(self) -> u16 {
        (self.position_centi_ticks / CENTI_TICKS_PER_TICK) as u16
    }

    /// Returns whether the plant is still moving toward its stored target.
    #[must_use]
    pub const fn moving(self) -> bool {
        self.moving
    }

    /// Returns whether the plant is at the minimum end stop.
    #[must_use]
    pub const fn at_min_end_stop(self) -> bool {
        self.position_centi_ticks == 0
    }

    /// Returns whether the plant is at the maximum end stop.
    #[must_use]
    pub const fn at_max_end_stop(self) -> bool {
        self.position_centi_ticks == MAX_POSITION_CENTI_TICKS
    }
}
