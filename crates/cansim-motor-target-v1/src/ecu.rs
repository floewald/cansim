//! Stateful target fixture ECU that joins its codec and pure plant.

use cansim_core::CanFrame;

use crate::{
    MotorCommandFrameDisposition, MotorCommandFrameError, MotorHeartbeat, MotorPlant,
    MotorPlantState, MotorStatus, TargetCommand, decode_motor_command, encode_motor_heartbeat,
    encode_motor_status,
};

/// Result of delivering a raw CAN frame to the target fixture ECU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorEcuCommandResult {
    Ignored,
    Accepted,
    Rejected(MotorCommandFrameError),
}

/// Deterministic ECU state for the target-position learning fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorEcu {
    plant: MotorPlant,
    enabled: bool,
    stored_target_ticks: u16,
    next_status_counter: u8,
    next_heartbeat_counter: u8,
}

impl MotorEcu {
    /// Creates a disabled ECU holding at the minimum end stop.
    #[must_use]
    pub fn new() -> Self {
        Self {
            plant: MotorPlant::new(),
            enabled: false,
            stored_target_ticks: 0,
            next_status_counter: 0,
            next_heartbeat_counter: 0,
        }
    }

    #[must_use]
    pub const fn plant_state(&self) -> MotorPlantState {
        self.plant.state()
    }

    /// Decodes one input. A valid Stop holds the present position rather than
    /// retaining the previous moving target.
    pub fn receive_command_frame(&mut self, frame: &CanFrame) -> MotorEcuCommandResult {
        match decode_motor_command(frame) {
            MotorCommandFrameDisposition::Ignored => MotorEcuCommandResult::Ignored,
            MotorCommandFrameDisposition::Rejected(error) => MotorEcuCommandResult::Rejected(error),
            MotorCommandFrameDisposition::Accepted(command) => {
                self.apply_command(command);
                MotorEcuCommandResult::Accepted
            }
        }
    }

    /// Advances exactly one 10 ms target-following plant step.
    pub fn tick_10ms(&mut self) -> MotorPlantState {
        self.plant
            .tick_toward(self.enabled, self.stored_target_ticks)
            .expect("the ECU only stores validated target-position commands")
    }

    #[must_use]
    pub const fn current_status(&self) -> MotorStatus {
        MotorStatus::from_plant_state(
            self.plant.state(),
            self.stored_target_ticks,
            self.enabled,
            self.next_status_counter,
        )
    }

    /// Returns the next status frame and increments its rolling counter.
    #[must_use]
    pub fn next_status_frame(&mut self) -> CanFrame {
        let frame = encode_motor_status(self.current_status());
        self.next_status_counter = self.next_status_counter.wrapping_add(1);
        frame
    }

    /// Returns the next ready heartbeat and increments its rolling counter.
    #[must_use]
    pub fn next_heartbeat_frame(&mut self) -> CanFrame {
        let frame = encode_motor_heartbeat(MotorHeartbeat::ready(self.next_heartbeat_counter));
        self.next_heartbeat_counter = self.next_heartbeat_counter.wrapping_add(1);
        frame
    }

    fn apply_command(&mut self, command: TargetCommand) {
        if command.enabled() {
            self.enabled = true;
            self.stored_target_ticks = command.target_ticks();
        } else {
            self.enabled = false;
            self.stored_target_ticks = self.plant.state().position_ticks();
            self.plant.hold();
        }
    }
}

impl Default for MotorEcu {
    fn default() -> Self {
        Self::new()
    }
}
