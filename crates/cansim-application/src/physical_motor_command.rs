//! Narrow, non-actuating command preparation for the H2 motor tracer bullet.
//!
//! This module validates the one fixture command before any future physical
//! adapter boundary. It cannot arm a gateway, open a port, or send CAN.

use cansim_core::CanFrame;
use cansim_motor_target_v1::{TargetCommand, TargetCommandError, encode_motor_command};

/// A staged enabled target for the fixed `motor-target-v1` physical demo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StagedMotorTarget {
    command: TargetCommand,
}

impl StagedMotorTarget {
    /// Stages one target in the fixture's declared `0..=1000` range.
    pub fn move_to(target_ticks: u16) -> Result<Self, TargetCommandError> {
        TargetCommand::move_to(target_ticks).map(|command| Self { command })
    }

    /// Returns the human-facing staged target.
    #[must_use]
    pub const fn target_ticks(self) -> u16 {
        self.command.target_ticks()
    }

    /// Creates only the exact, validated fixture frame for a later guarded
    /// transmit request. Creating it grants no physical authority.
    #[must_use]
    pub fn frame(self) -> CanFrame {
        encode_motor_command(self.command)
    }
}
