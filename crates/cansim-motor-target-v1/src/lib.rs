#![forbid(unsafe_code)]

//! Target-position Classic-CAN fixture for the first physical motor demo.

pub mod codec;
pub mod ecu;
pub mod plant;

pub use codec::{
    MOTOR_COMMAND_ID, MOTOR_HEARTBEAT_ID, MOTOR_STATUS_CLASSIC_ID, MotorCommandFrameDisposition,
    MotorCommandFrameError, MotorHeartbeat, MotorHeartbeatFrameError, MotorStatus,
    MotorStatusFrameError, decode_motor_command, decode_motor_heartbeat, decode_motor_status,
    encode_motor_command, encode_motor_heartbeat, encode_motor_status,
};
pub use ecu::{MotorEcu, MotorEcuCommandResult};
pub use plant::{MotorPlant, MotorPlantError, MotorPlantState, TargetCommand, TargetCommandError};
