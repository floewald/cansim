//! Narrow declaration for the first rest-bus example, not a database codec.

use crate::{MotorWorkspaceError, motor_workspace::invalid, motor_workspace_panel::validate_text};
use cansim_motor_target_v1::validate_status_period_ms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorWorkspaceSignal {
    pub name: String,
    pub start_bit: u16,
    pub bit_length: u16,
    pub byte_order: String,
    pub minimum: u16,
    pub maximum: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorWorkspaceCyclicCommand {
    pub name: String,
    pub can_id: u32,
    pub extended: bool,
    pub frame_form: String,
    pub dlc: u8,
    pub period_ms: u64,
    pub signal: MotorWorkspaceSignal,
}

impl MotorWorkspaceCyclicCommand {
    pub(super) fn validate(&self) -> Result<(), MotorWorkspaceError> {
        validate_text(&self.name, "cyclic_command.name")?;
        validate_text(&self.signal.name, "cyclic_command.signal.name")?;
        // Match the entire supported wire identity, not only displayed ID.
        // Reserved bits/enable are owned by the existing fixture encoder.
        if self.can_id != 0x100
            || self.extended
            || self.frame_form != "classic_data"
            || self.dlc != 3
        {
            return Err(invalid(
                "cyclic_command",
                "this tracer supports standard Classic CAN data 0x100, DLC3 only",
            ));
        }
        if self.signal.start_bit != 0
            || self.signal.bit_length != 16
            || self.signal.byte_order != "little_endian"
            || self.signal.minimum != 0
            || self.signal.maximum != 1000
        {
            return Err(invalid(
                "cyclic_command.signal",
                "this tracer supports target u16 little-endian at bit0, range0..1000 ticks only",
            ));
        }
        validate_status_period_ms(self.period_ms).map_err(|_| {
            invalid(
                "cyclic_command.period_ms",
                "use10..1000 ms in10 ms increments",
            )
        })
    }
}
