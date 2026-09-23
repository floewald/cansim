//! The deliberately small, synthetic wire contract for `motor-v1`.
//!
//! It is fixture data rather than a generic DBC/ARXML implementation. Keeping
//! the rules here makes every byte used by the first virtual ECU inspectable
//! and lets malformed addressed commands be rejected before they reach the
//! mechanical plant.

use std::error::Error;
use std::fmt;

use cansim_core::{CanFdFlags, CanFrame, CanFrameForm, CanIdentifier, ErrorStateIndicator};

use crate::{MotorCommand, MotorDirection, MotorPlantState};

/// Standard identifier of a Classic-CAN command sent to the synthetic motor.
pub const MOTOR_COMMAND_ID: u32 = 0x100;
/// Standard identifier of a CAN-FD status sent by the synthetic motor.
pub const MOTOR_STATUS_FD_ID: u32 = 0x101;

const MOTOR_COMMAND_LENGTH: usize = 3;
const MOTOR_STATUS_FD_LENGTH: usize = 16;
const STATUS_MOVING_BIT: u8 = 1 << 0;
const STATUS_DIRECTION_SHIFT: u8 = 1;
const STATUS_DIRECTION_MASK: u8 = 0b0000_0110;
const STATUS_AT_MIN_END_STOP_BIT: u8 = 1 << 3;
const STATUS_AT_MAX_END_STOP_BIT: u8 = 1 << 4;
const STATUS_RESERVED_MASK: u8 = 0b1110_0000;

/// The fixed CAN-FD flags used by the first virtual status publisher.
///
/// Bit-rate switching is intentionally off for this learning fixture. The
/// error-state indicator is raw frame evidence, and the virtual actor reports
/// its initial error-active state.
pub const MOTOR_STATUS_FD_FLAGS: CanFdFlags =
    CanFdFlags::new(false, ErrorStateIndicator::ErrorActive);

/// Result of examining one incoming frame for a `MotorCommand`.
///
/// A frame for another identifier is harmless fixture traffic and is ignored.
/// A frame using the command identifier but violating the command contract is
/// explicitly rejected and must not change ECU or plant state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorCommandFrameDisposition {
    /// The frame is not addressed to this fixture ECU.
    Ignored,
    /// The exact three-byte Classic-CAN command decoded successfully.
    Accepted(MotorCommand),
    /// The command identifier was addressed to this ECU but its form or bytes
    /// are invalid.
    Rejected(MotorCommandFrameError),
}

/// Why an addressed `MotorCommand` frame was rejected by the fixture codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorCommandFrameError {
    /// The command identifier appeared in a non-Classic-data frame.
    WrongFrameForm {
        /// The actual raw CAN frame form.
        actual: CanFrameForm,
    },
    /// The Classic data frame did not have the exact command payload length.
    UnexpectedPayloadLength {
        /// The actual number of payload bytes.
        actual: usize,
    },
    /// The enable field was not exactly zero or one.
    InvalidEnabled {
        /// The rejected raw byte.
        value: u8,
    },
    /// The direction field was not stop, forward, or reverse.
    InvalidDirection {
        /// The rejected raw byte.
        value: u8,
    },
    /// The requested speed was outside the inclusive 0 through 100 range.
    SpeedPercentOutOfRange {
        /// The rejected raw byte.
        value: u8,
    },
}

impl fmt::Display for MotorCommandFrameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongFrameForm { actual } => write!(
                formatter,
                "motor command {MOTOR_COMMAND_ID:#x} must be Classic CAN data, not {actual:?}"
            ),
            Self::UnexpectedPayloadLength { actual } => write!(
                formatter,
                "motor command {MOTOR_COMMAND_ID:#x} must contain {MOTOR_COMMAND_LENGTH} bytes, not {actual}"
            ),
            Self::InvalidEnabled { value } => {
                write!(
                    formatter,
                    "motor command enable byte must be 0 or 1, not {value}"
                )
            }
            Self::InvalidDirection { value } => write!(
                formatter,
                "motor command direction byte must be 0 (stop), 1 (forward), or 2 (reverse), not {value}"
            ),
            Self::SpeedPercentOutOfRange { value } => write!(
                formatter,
                "motor command speed percentage {value} is outside the range 0..=100"
            ),
        }
    }
}

impl Error for MotorCommandFrameError {}

/// A decoded and semantically valid synthetic motor status publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorStatus {
    position_ticks: u16,
    moving: bool,
    direction: MotorDirection,
    speed_percent: u8,
    at_min_end_stop: bool,
    at_max_end_stop: bool,
    rolling_counter: u8,
}

impl MotorStatus {
    /// Builds a status from the pure plant's effective physical state.
    ///
    /// A stopped plant always publishes effective stop/zero speed, even when
    /// its last requested command remains forward or reverse at an end stop.
    #[must_use]
    pub(crate) const fn from_plant_state(
        state: MotorPlantState,
        speed_percent: u8,
        rolling_counter: u8,
    ) -> Self {
        let moving = state.moving();
        Self {
            position_ticks: state.position_ticks(),
            moving,
            direction: if moving {
                state.direction()
            } else {
                MotorDirection::Stop
            },
            speed_percent: if moving { speed_percent } else { 0 },
            at_min_end_stop: state.at_min_end_stop(),
            at_max_end_stop: state.at_max_end_stop(),
            rolling_counter,
        }
    }

    /// Returns the floored published position in full synthetic ticks.
    #[must_use]
    pub const fn position_ticks(self) -> u16 {
        self.position_ticks
    }

    /// Returns whether the motor was physically moving at publication time.
    #[must_use]
    pub const fn moving(self) -> bool {
        self.moving
    }

    /// Returns the effective physical direction at publication time.
    #[must_use]
    pub const fn direction(self) -> MotorDirection {
        self.direction
    }

    /// Returns the effective speed percentage at publication time.
    #[must_use]
    pub const fn speed_percent(self) -> u8 {
        self.speed_percent
    }

    /// Returns whether the minimum mechanical end stop is currently reached.
    #[must_use]
    pub const fn at_min_end_stop(self) -> bool {
        self.at_min_end_stop
    }

    /// Returns whether the maximum mechanical end stop is currently reached.
    #[must_use]
    pub const fn at_max_end_stop(self) -> bool {
        self.at_max_end_stop
    }

    /// Returns the eight-bit status rolling counter.
    #[must_use]
    pub const fn rolling_counter(self) -> u8 {
        self.rolling_counter
    }
}

/// Why a received `MotorStatusFd` frame cannot be decoded by this fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorStatusFrameError {
    /// The status decoder was given a frame with another identifier.
    UnexpectedIdentifier {
        /// The actual raw CAN identifier.
        actual: CanIdentifier,
    },
    /// The status identifier appeared in a non-FD-data frame.
    WrongFrameForm {
        /// The actual raw CAN frame form.
        actual: CanFrameForm,
    },
    /// The FD data frame did not have the exact status payload length.
    UnexpectedPayloadLength {
        /// The actual number of payload bytes.
        actual: usize,
    },
    /// The CAN-FD flags differ from the declared fixture contract.
    UnexpectedFdFlags {
        /// The actual FD flags.
        actual: CanFdFlags,
    },
    /// The encoded direction did not identify stop, forward, or reverse.
    InvalidDirection {
        /// The rejected two-bit value.
        value: u8,
    },
    /// The status byte's reserved bits were non-zero.
    ReservedStatusBitsNonZero {
        /// The full raw status byte.
        value: u8,
    },
    /// Reserved payload bytes 5 through 15 were not all zero.
    ReservedPayloadBytesNonZero,
    /// A status publication carried a speed above 100 percent.
    SpeedPercentOutOfRange {
        /// The rejected raw byte.
        value: u8,
    },
}

impl fmt::Display for MotorStatusFrameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedIdentifier { actual } => write!(
                formatter,
                "motor status decoder expects {MOTOR_STATUS_FD_ID:#x}, not {:#x}",
                actual.raw()
            ),
            Self::WrongFrameForm { actual } => write!(
                formatter,
                "motor status {MOTOR_STATUS_FD_ID:#x} must be CAN FD data, not {actual:?}"
            ),
            Self::UnexpectedPayloadLength { actual } => write!(
                formatter,
                "motor status {MOTOR_STATUS_FD_ID:#x} must contain {MOTOR_STATUS_FD_LENGTH} bytes, not {actual}"
            ),
            Self::UnexpectedFdFlags { actual } => write!(
                formatter,
                "motor status uses unexpected CAN FD flags: BRS={}, ESI={:?}",
                actual.bit_rate_switch(),
                actual.error_state_indicator()
            ),
            Self::InvalidDirection { value } => {
                write!(formatter, "motor status direction field {value} is invalid")
            }
            Self::ReservedStatusBitsNonZero { value } => write!(
                formatter,
                "motor status reserved status bits are non-zero in {value:#010b}"
            ),
            Self::ReservedPayloadBytesNonZero => {
                write!(
                    formatter,
                    "motor status reserved payload bytes 5 through 15 must be zero"
                )
            }
            Self::SpeedPercentOutOfRange { value } => write!(
                formatter,
                "motor status speed percentage {value} is outside the range 0..=100"
            ),
        }
    }
}

impl Error for MotorStatusFrameError {}

/// Encodes one validated logical command as the fixture's three-byte Classic
/// CAN `MotorCommand` frame.
#[must_use]
pub fn encode_motor_command(command: MotorCommand) -> CanFrame {
    let enabled = u8::from(command.enabled());
    let direction = encode_direction(command.direction());
    CanFrame::classic_data(
        motor_command_identifier(),
        &[enabled, direction, command.speed_percent()],
    )
    .expect("the fixed three-byte motor command is a valid Classic CAN frame")
}

/// Decodes a received frame only when it is addressed to the synthetic motor.
#[must_use]
pub fn decode_motor_command(frame: &CanFrame) -> MotorCommandFrameDisposition {
    if frame.identifier() != motor_command_identifier() {
        return MotorCommandFrameDisposition::Ignored;
    }

    let payload = match frame {
        CanFrame::ClassicData(classic_data) => classic_data.payload(),
        _ => {
            return MotorCommandFrameDisposition::Rejected(
                MotorCommandFrameError::WrongFrameForm {
                    actual: frame.form(),
                },
            );
        }
    };

    if payload.len() != MOTOR_COMMAND_LENGTH {
        return MotorCommandFrameDisposition::Rejected(
            MotorCommandFrameError::UnexpectedPayloadLength {
                actual: payload.len(),
            },
        );
    }

    let enabled = match payload[0] {
        0 => false,
        1 => true,
        value => {
            return MotorCommandFrameDisposition::Rejected(
                MotorCommandFrameError::InvalidEnabled { value },
            );
        }
    };
    let direction = match decode_direction(payload[1]) {
        Ok(direction) => direction,
        Err(value) => {
            return MotorCommandFrameDisposition::Rejected(
                MotorCommandFrameError::InvalidDirection { value },
            );
        }
    };
    let speed_percent = payload[2];
    if speed_percent > 100 {
        return MotorCommandFrameDisposition::Rejected(
            MotorCommandFrameError::SpeedPercentOutOfRange {
                value: speed_percent,
            },
        );
    }

    let command = MotorCommand::new(enabled, direction, speed_percent)
        .expect("the codec validated the complete MotorCommand domain");
    MotorCommandFrameDisposition::Accepted(command)
}

/// Encodes a fixture status as the exact 16-byte CAN-FD `MotorStatusFd` frame.
#[must_use]
pub fn encode_motor_status(status: MotorStatus) -> CanFrame {
    let [position_low, position_high] = status.position_ticks().to_le_bytes();
    let mut status_bits = encode_direction(status.direction()) << STATUS_DIRECTION_SHIFT;
    if status.moving() {
        status_bits |= STATUS_MOVING_BIT;
    }
    if status.at_min_end_stop() {
        status_bits |= STATUS_AT_MIN_END_STOP_BIT;
    }
    if status.at_max_end_stop() {
        status_bits |= STATUS_AT_MAX_END_STOP_BIT;
    }

    let payload = [
        position_low,
        position_high,
        status_bits,
        status.speed_percent(),
        status.rolling_counter(),
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    CanFrame::fd_data(motor_status_identifier(), &payload, MOTOR_STATUS_FD_FLAGS)
        .expect("the fixed sixteen-byte motor status is a valid CAN FD frame")
}

/// Decodes the exact CAN-FD status form published by this synthetic fixture.
pub fn decode_motor_status(frame: &CanFrame) -> Result<MotorStatus, MotorStatusFrameError> {
    if frame.identifier() != motor_status_identifier() {
        return Err(MotorStatusFrameError::UnexpectedIdentifier {
            actual: frame.identifier(),
        });
    }

    let fd_data = match frame {
        CanFrame::FdData(fd_data) => fd_data,
        _ => {
            return Err(MotorStatusFrameError::WrongFrameForm {
                actual: frame.form(),
            });
        }
    };
    let payload = fd_data.payload();
    if payload.len() != MOTOR_STATUS_FD_LENGTH {
        return Err(MotorStatusFrameError::UnexpectedPayloadLength {
            actual: payload.len(),
        });
    }
    if fd_data.flags() != MOTOR_STATUS_FD_FLAGS {
        return Err(MotorStatusFrameError::UnexpectedFdFlags {
            actual: fd_data.flags(),
        });
    }
    if payload[2] & STATUS_RESERVED_MASK != 0 {
        return Err(MotorStatusFrameError::ReservedStatusBitsNonZero { value: payload[2] });
    }
    if payload[5..].iter().any(|byte| *byte != 0) {
        return Err(MotorStatusFrameError::ReservedPayloadBytesNonZero);
    }

    let direction_value = (payload[2] & STATUS_DIRECTION_MASK) >> STATUS_DIRECTION_SHIFT;
    let direction = decode_direction(direction_value)
        .map_err(|value| MotorStatusFrameError::InvalidDirection { value })?;
    let speed_percent = payload[3];
    if speed_percent > 100 {
        return Err(MotorStatusFrameError::SpeedPercentOutOfRange {
            value: speed_percent,
        });
    }

    Ok(MotorStatus {
        position_ticks: u16::from_le_bytes([payload[0], payload[1]]),
        moving: payload[2] & STATUS_MOVING_BIT != 0,
        direction,
        speed_percent,
        at_min_end_stop: payload[2] & STATUS_AT_MIN_END_STOP_BIT != 0,
        at_max_end_stop: payload[2] & STATUS_AT_MAX_END_STOP_BIT != 0,
        rolling_counter: payload[4],
    })
}

fn motor_command_identifier() -> CanIdentifier {
    CanIdentifier::standard(MOTOR_COMMAND_ID)
        .expect("the fixture's motor command identifier is a valid standard CAN identifier")
}

fn motor_status_identifier() -> CanIdentifier {
    CanIdentifier::standard(MOTOR_STATUS_FD_ID)
        .expect("the fixture's motor status identifier is a valid standard CAN identifier")
}

const fn encode_direction(direction: MotorDirection) -> u8 {
    match direction {
        MotorDirection::Stop => 0,
        MotorDirection::Forward => 1,
        MotorDirection::Reverse => 2,
    }
}

const fn decode_direction(value: u8) -> Result<MotorDirection, u8> {
    match value {
        0 => Ok(MotorDirection::Stop),
        1 => Ok(MotorDirection::Forward),
        2 => Ok(MotorDirection::Reverse),
        invalid => Err(invalid),
    }
}
