#![forbid(unsafe_code)]

//! The synthetic `motor-v1` fixture kept separate from Cansim's generic core.

/// Pure deterministic position and end-stop mechanics for the fixture.
pub mod plant;

pub use plant::{
    MotorCommand, MotorCommandError, MotorDirection, MotorPlant, MotorPlantError, MotorPlantState,
};
