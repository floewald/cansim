//! Stateful fixture behavior that couples command decoding to the motor plant.

use cansim_core::CanFrame;

use crate::{
    MotorCommand, MotorCommandFrameDisposition, MotorCommandFrameError, MotorDirection, MotorPlant,
    MotorPlantState, MotorStatus, decode_motor_command, encode_motor_status,
};

/// The result of giving one received raw CAN frame to the synthetic motor ECU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorEcuCommandResult {
    /// The frame was not a motor command and had no fixture effect.
    Ignored,
    /// A valid command was stored for the next 10 ms plant update.
    Accepted,
    /// An addressed malformed command was rejected without changing ECU state.
    Rejected(MotorCommandFrameError),
}

/// A deterministic motor ECU with fixture-local command, plant, and status
/// counter state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorEcu {
    plant: MotorPlant,
    command: MotorCommand,
    next_rolling_counter: u8,
}

impl MotorEcu {
    /// Creates the initial stopped motor at its minimum end stop.
    #[must_use]
    pub fn new() -> Self {
        Self {
            plant: MotorPlant::new(),
            command: stopped_command(),
            next_rolling_counter: 0,
        }
    }

    /// Returns the currently stored command, which applies on the next plant
    /// update rather than changing mechanical position immediately.
    #[must_use]
    pub const fn command(&self) -> MotorCommand {
        self.command
    }

    /// Returns the latest effective mechanical plant state.
    #[must_use]
    pub const fn plant_state(&self) -> MotorPlantState {
        self.plant.state()
    }

    /// Processes a received raw CAN frame without advancing virtual time.
    pub fn receive_command_frame(&mut self, frame: &CanFrame) -> MotorEcuCommandResult {
        match decode_motor_command(frame) {
            MotorCommandFrameDisposition::Ignored => MotorEcuCommandResult::Ignored,
            MotorCommandFrameDisposition::Accepted(command) => {
                self.command = command;
                MotorEcuCommandResult::Accepted
            }
            MotorCommandFrameDisposition::Rejected(error) => MotorEcuCommandResult::Rejected(error),
        }
    }

    /// Performs exactly one fixture-owned 10 ms plant update.
    pub fn tick_10ms(&mut self) -> MotorPlantState {
        self.plant.tick(self.command)
    }

    /// Returns the status that the ECU would publish at its current state.
    #[must_use]
    pub const fn current_status(&self) -> MotorStatus {
        MotorStatus::from_plant_state(
            self.plant.state(),
            self.effective_speed_percent(),
            self.next_rolling_counter,
        )
    }

    /// Builds the next CAN-FD status frame and advances the fixture's rolling
    /// counter modulo 256. It does not advance the plant or virtual time.
    #[must_use]
    pub fn next_status_frame(&mut self) -> CanFrame {
        let frame = self.pending_status_frame();
        self.confirm_status_published();
        frame
    }

    /// Builds the status frame currently pending publication without consuming
    /// its rolling counter. The virtual scenario calls this before attempting
    /// transport so a rejected transport cannot silently skip a counter value.
    #[must_use]
    pub(crate) fn pending_status_frame(&self) -> CanFrame {
        encode_motor_status(self.current_status())
    }

    /// Confirms that the pending status frame was published and advances the
    /// fixture rolling counter modulo 256.
    pub(crate) fn confirm_status_published(&mut self) {
        self.next_rolling_counter = self.next_rolling_counter.wrapping_add(1);
    }

    const fn effective_speed_percent(&self) -> u8 {
        if self.plant.state().moving() {
            self.command.speed_percent()
        } else {
            0
        }
    }
}

impl Default for MotorEcu {
    fn default() -> Self {
        Self::new()
    }
}

fn stopped_command() -> MotorCommand {
    MotorCommand::new(false, MotorDirection::Stop, 0)
        .expect("the fixture's initial stopped command is valid")
}
