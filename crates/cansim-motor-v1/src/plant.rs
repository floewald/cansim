//! Pure, fixed-step mechanical behavior for the synthetic `motor-v1` fixture.
//!
//! This module knows no CAN identifiers, byte layout, scheduler, or transport.
//! The fixture ECU supplies one validated logical command for each canonical
//! 10 ms plant wake-up.

use std::error::Error;
use std::fmt;

/// The synthetic motor's maximum mechanical position in centi-ticks.
pub const MAX_POSITION_CENTI_TICKS: u32 = 100_000;

/// The synthetic motor's commanded or reported motion direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotorDirection {
    /// No motion is commanded or the plant is stopped at an end stop.
    Stop,
    /// Motion toward the maximum mechanical end stop.
    Forward,
    /// Motion toward the minimum mechanical end stop.
    Reverse,
}

/// One logical command decoded by the fixture ECU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorCommand {
    enabled: bool,
    direction: MotorDirection,
    speed_percent: u8,
}

impl MotorCommand {
    /// Creates a command with a speed in the inclusive range 0 through 100.
    pub fn new(
        enabled: bool,
        direction: MotorDirection,
        speed_percent: u8,
    ) -> Result<Self, MotorCommandError> {
        if speed_percent > 100 {
            return Err(MotorCommandError::SpeedPercentOutOfRange { speed_percent });
        }

        Ok(Self {
            enabled,
            direction,
            speed_percent,
        })
    }

    /// Returns whether motor movement is enabled.
    #[must_use]
    pub const fn enabled(self) -> bool {
        self.enabled
    }

    /// Returns the requested direction.
    #[must_use]
    pub const fn direction(self) -> MotorDirection {
        self.direction
    }

    /// Returns the requested speed percentage in the range 0 through 100.
    #[must_use]
    pub const fn speed_percent(self) -> u8 {
        self.speed_percent
    }

    const fn effective_direction(self) -> MotorDirection {
        if !self.enabled || self.speed_percent == 0 {
            MotorDirection::Stop
        } else {
            self.direction
        }
    }
}

/// Failure to create a valid synthetic logical motor command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorCommandError {
    /// The command speed was outside the inclusive percentage range 0 through 100.
    SpeedPercentOutOfRange {
        /// The rejected percentage.
        speed_percent: u8,
    },
}

impl fmt::Display for MotorCommandError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SpeedPercentOutOfRange { speed_percent } => write!(
                formatter,
                "motor speed percentage {speed_percent} is outside the range 0..=100"
            ),
        }
    }
}

impl Error for MotorCommandError {}

/// A bounded, deterministic motor position model with no CAN dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorPlant {
    position_centi_ticks: u32,
    moving: bool,
    direction: MotorDirection,
}

impl MotorPlant {
    /// Creates a plant at the minimum mechanical end stop.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            position_centi_ticks: 0,
            moving: false,
            direction: MotorDirection::Stop,
        }
    }

    /// Creates a plant at an exact bounded position for a fixture test/setup.
    pub fn at_position_centi_ticks(position_centi_ticks: u32) -> Result<Self, MotorPlantError> {
        if position_centi_ticks > MAX_POSITION_CENTI_TICKS {
            return Err(MotorPlantError::PositionOutOfRange {
                position_centi_ticks,
            });
        }

        Ok(Self {
            position_centi_ticks,
            moving: false,
            direction: MotorDirection::Stop,
        })
    }

    /// Returns the current observable mechanical state.
    #[must_use]
    pub const fn state(&self) -> MotorPlantState {
        MotorPlantState {
            position_centi_ticks: self.position_centi_ticks,
            moving: self.moving,
            direction: self.direction,
        }
    }

    /// Applies one command for one canonical 10 ms plant tick.
    ///
    /// At 100%, movement is 100 centi-ticks per tick, equal to 100 ticks per
    /// virtual second. A 1% command advances exactly one centi-tick per tick.
    /// Reaching either end stop clamps position and reports stopped motion.
    pub fn tick(&mut self, command: MotorCommand) -> MotorPlantState {
        let direction = command.effective_direction();
        let delta = u32::from(command.speed_percent);

        match direction {
            MotorDirection::Stop => self.stop(),
            MotorDirection::Forward => {
                self.position_centi_ticks = self
                    .position_centi_ticks
                    .saturating_add(delta)
                    .min(MAX_POSITION_CENTI_TICKS);
                if self.position_centi_ticks == MAX_POSITION_CENTI_TICKS {
                    self.stop()
                } else {
                    self.move_in(MotorDirection::Forward)
                }
            }
            MotorDirection::Reverse => {
                self.position_centi_ticks = self.position_centi_ticks.saturating_sub(delta);
                if self.position_centi_ticks == 0 {
                    self.stop()
                } else {
                    self.move_in(MotorDirection::Reverse)
                }
            }
        }
    }

    fn stop(&mut self) -> MotorPlantState {
        self.moving = false;
        self.direction = MotorDirection::Stop;
        self.state()
    }

    fn move_in(&mut self, direction: MotorDirection) -> MotorPlantState {
        self.moving = true;
        self.direction = direction;
        self.state()
    }
}

impl Default for MotorPlant {
    fn default() -> Self {
        Self::new()
    }
}

/// Failure to create a bounded synthetic motor position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorPlantError {
    /// The requested position was beyond the synthetic mechanical range.
    PositionOutOfRange {
        /// The rejected centi-tick position.
        position_centi_ticks: u32,
    },
}

impl fmt::Display for MotorPlantError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PositionOutOfRange {
                position_centi_ticks,
            } => write!(
                formatter,
                "motor position {position_centi_ticks} is outside the range 0..={MAX_POSITION_CENTI_TICKS} centi-ticks"
            ),
        }
    }
}

impl Error for MotorPlantError {}

/// Observable state produced by one plant tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorPlantState {
    position_centi_ticks: u32,
    moving: bool,
    direction: MotorDirection,
}

impl MotorPlantState {
    /// Returns the exact synthetic position in centi-ticks.
    #[must_use]
    pub const fn position_centi_ticks(self) -> u32 {
        self.position_centi_ticks
    }

    /// Returns the published integer position rounded down to full ticks.
    #[must_use]
    pub const fn position_ticks(self) -> u16 {
        (self.position_centi_ticks / 100) as u16
    }

    /// Returns whether the plant actually moved during the latest tick.
    #[must_use]
    pub const fn moving(self) -> bool {
        self.moving
    }

    /// Returns the current reported motion direction.
    #[must_use]
    pub const fn direction(self) -> MotorDirection {
        self.direction
    }

    /// Returns whether the plant is at the minimum mechanical end stop.
    #[must_use]
    pub const fn at_min_end_stop(self) -> bool {
        self.position_centi_ticks == 0
    }

    /// Returns whether the plant is at the maximum mechanical end stop.
    #[must_use]
    pub const fn at_max_end_stop(self) -> bool {
        self.position_centi_ticks == MAX_POSITION_CENTI_TICKS
    }
}
