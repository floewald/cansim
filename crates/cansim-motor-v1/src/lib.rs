#![forbid(unsafe_code)]

//! The synthetic `motor-v1` fixture kept separate from Cansim's generic core.

/// Fixture-local CAN encoding and decoding for motor commands and status.
pub mod codec;
/// Fixture-local ECU behavior joining the codec to the pure motor plant.
pub mod ecu;
/// Pure deterministic position and end-stop mechanics for the fixture.
pub mod plant;
/// The deterministic virtual-bus composition of the synthetic motor fixture.
pub mod scenario;

pub use codec::{
    MOTOR_COMMAND_ID, MOTOR_STATUS_FD_FLAGS, MOTOR_STATUS_FD_ID, MotorCommandFrameDisposition,
    MotorCommandFrameError, MotorStatus, MotorStatusFrameError, decode_motor_command,
    decode_motor_status, encode_motor_command, encode_motor_status,
};
pub use ecu::{MotorEcu, MotorEcuCommandResult};
pub use plant::{
    MotorCommand, MotorCommandError, MotorDirection, MotorPlant, MotorPlantError, MotorPlantState,
};
pub use scenario::{
    MOTOR_V1_CONTROLLER_ACTOR, MOTOR_V1_ENDPOINT, MOTOR_V1_MOTOR_ACTOR, MotorScenario,
    MotorScenarioError,
};
