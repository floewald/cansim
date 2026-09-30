//! Exact Classic-CAN byte contract for the `motor-target-v1` fixture.

use std::error::Error;
use std::fmt;

use cansim_core::{CanFrame, CanFrameForm, CanIdentifier};

use crate::plant::{MAX_POSITION_TICKS, MotorPlantState, TargetCommand};

/// Standard Classic-CAN command identifier.
pub const MOTOR_COMMAND_ID: u32 = 0x100;
/// Standard Classic-CAN status identifier.
pub const MOTOR_STATUS_CLASSIC_ID: u32 = 0x101;
/// Standard Classic-CAN heartbeat identifier.
pub const MOTOR_HEARTBEAT_ID: u32 = 0x102;

const COMMAND_LENGTH: usize = 3;
const STATUS_LENGTH: usize = 8;
const HEARTBEAT_LENGTH: usize = 2;
const ENABLED_BIT: u8 = 1;
const STATUS_ENABLED_BIT: u8 = 1;
const STATUS_MOVING_BIT: u8 = 1 << 1;
const STATUS_AT_MIN_BIT: u8 = 1 << 2;
const STATUS_AT_MAX_BIT: u8 = 1 << 3;
const STATUS_RESERVED_MASK: u8 = 0b1111_0000;
const FIXED_RATE_TICKS_PER_SECOND: u8 = 100;
const READY_STATE: u8 = 0x01;

fn standard_identifier(raw: u32) -> CanIdentifier {
    CanIdentifier::standard(raw).expect("fixed fixture identifiers are valid standard CAN IDs")
}

/// Decoding result for an incoming command frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorCommandFrameDisposition {
    /// The frame is not addressed to this fixture.
    Ignored,
    /// The addressed frame is a valid target command.
    Accepted(TargetCommand),
    /// The addressed frame is malformed and has no plant effect.
    Rejected(MotorCommandFrameError),
}

/// Reason an addressed command failed fixture validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorCommandFrameError {
    /// The command ID appeared in a non-Classic-data form.
    WrongFrameForm { actual: CanFrameForm },
    /// The command did not use exactly three bytes.
    UnexpectedPayloadLength { actual: usize },
    /// Control bits other than enable were set.
    ReservedControlBits { value: u8 },
    /// The enabled target exceeds the fixture's range.
    TargetOutOfRange { value: u16 },
    /// Disabled commands must encode the zero target, making Stop unambiguous.
    DisabledTargetMustBeZero { value: u16 },
}

impl fmt::Display for MotorCommandFrameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongFrameForm { actual } => write!(
                formatter,
                "motor target command {MOTOR_COMMAND_ID:#x} must be Classic data, not {actual:?}"
            ),
            Self::UnexpectedPayloadLength { actual } => write!(
                formatter,
                "motor target command {MOTOR_COMMAND_ID:#x} must contain {COMMAND_LENGTH} bytes, not {actual}"
            ),
            Self::ReservedControlBits { value } => write!(
                formatter,
                "motor target command control byte has reserved bits set: {value:#010b}"
            ),
            Self::TargetOutOfRange { value } => write!(
                formatter,
                "motor target command target {value} is outside 0..={MAX_POSITION_TICKS}"
            ),
            Self::DisabledTargetMustBeZero { value } => write!(
                formatter,
                "disabled motor target command must encode target zero, not {value}"
            ),
        }
    }
}

impl Error for MotorCommandFrameError {}

/// A decoded Classic-CAN status publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorStatus {
    actual_position_ticks: u16,
    target_position_ticks: u16,
    enabled: bool,
    moving: bool,
    at_min_end_stop: bool,
    at_max_end_stop: bool,
    rolling_counter: u8,
}

impl MotorStatus {
    pub(crate) const fn from_plant_state(
        state: MotorPlantState,
        target_position_ticks: u16,
        enabled: bool,
        rolling_counter: u8,
    ) -> Self {
        Self {
            actual_position_ticks: state.position_ticks(),
            target_position_ticks,
            enabled,
            moving: state.moving(),
            at_min_end_stop: state.at_min_end_stop(),
            at_max_end_stop: state.at_max_end_stop(),
            rolling_counter,
        }
    }

    #[must_use]
    pub const fn actual_position_ticks(self) -> u16 {
        self.actual_position_ticks
    }
    #[must_use]
    pub const fn target_position_ticks(self) -> u16 {
        self.target_position_ticks
    }
    #[must_use]
    pub const fn enabled(self) -> bool {
        self.enabled
    }
    #[must_use]
    pub const fn moving(self) -> bool {
        self.moving
    }
    #[must_use]
    pub const fn at_min_end_stop(self) -> bool {
        self.at_min_end_stop
    }
    #[must_use]
    pub const fn at_max_end_stop(self) -> bool {
        self.at_max_end_stop
    }
    #[must_use]
    pub const fn rolling_counter(self) -> u8 {
        self.rolling_counter
    }
}

/// Reason a status frame does not match the fixed fixture contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorStatusFrameError {
    /// A caller asked the status decoder to decode another ID.
    UnexpectedIdentifier { actual: CanIdentifier },
    /// Status is not a Classic data frame.
    WrongFrameForm { actual: CanFrameForm },
    /// Status does not have its exact DLC.
    UnexpectedPayloadLength { actual: usize },
    /// The raw positions cannot exist in this fixture.
    PositionOutOfRange { actual: u16, target: u16 },
    /// High status flag bits must remain zero.
    ReservedFlagsNonZero { value: u8 },
    /// This profile has one declared fixed plant rate.
    UnexpectedFixedRate { actual: u8 },
    /// The final status byte is declared zero.
    ReservedByteNonZero { value: u8 },
}

impl fmt::Display for MotorStatusFrameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedIdentifier { actual } => write!(
                formatter,
                "motor target status expects {MOTOR_STATUS_CLASSIC_ID:#x}, not {:#x}",
                actual.raw()
            ),
            Self::WrongFrameForm { actual } => write!(
                formatter,
                "motor target status must be Classic data, not {actual:?}"
            ),
            Self::UnexpectedPayloadLength { actual } => write!(
                formatter,
                "motor target status must contain {STATUS_LENGTH} bytes, not {actual}"
            ),
            Self::PositionOutOfRange { actual, target } => write!(
                formatter,
                "motor target status positions actual={actual}, target={target} exceed {MAX_POSITION_TICKS}"
            ),
            Self::ReservedFlagsNonZero { value } => write!(
                formatter,
                "motor target status reserved flag bits are non-zero in {value:#010b}"
            ),
            Self::UnexpectedFixedRate { actual } => write!(
                formatter,
                "motor target status fixed rate must be {FIXED_RATE_TICKS_PER_SECOND}, not {actual}"
            ),
            Self::ReservedByteNonZero { value } => write!(
                formatter,
                "motor target status final reserved byte must be zero, not {value}"
            ),
        }
    }
}

impl Error for MotorStatusFrameError {}

/// A decoded fixed-rate ready heartbeat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorHeartbeat {
    counter: u8,
}

impl MotorHeartbeat {
    #[must_use]
    pub const fn ready(counter: u8) -> Self {
        Self { counter }
    }
    #[must_use]
    pub const fn counter(self) -> u8 {
        self.counter
    }
}

/// Reason a heartbeat frame is not the fixed fixture contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorHeartbeatFrameError {
    UnexpectedIdentifier { actual: CanIdentifier },
    WrongFrameForm { actual: CanFrameForm },
    UnexpectedPayloadLength { actual: usize },
    UnexpectedState { actual: u8 },
}

impl fmt::Display for MotorHeartbeatFrameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedIdentifier { actual } => write!(
                formatter,
                "motor target heartbeat expects {MOTOR_HEARTBEAT_ID:#x}, not {:#x}",
                actual.raw()
            ),
            Self::WrongFrameForm { actual } => write!(
                formatter,
                "motor target heartbeat must be Classic data, not {actual:?}"
            ),
            Self::UnexpectedPayloadLength { actual } => write!(
                formatter,
                "motor target heartbeat must contain {HEARTBEAT_LENGTH} bytes, not {actual}"
            ),
            Self::UnexpectedState { actual } => write!(
                formatter,
                "motor target heartbeat state must be {READY_STATE:#04x}, not {actual:#04x}"
            ),
        }
    }
}

impl Error for MotorHeartbeatFrameError {}

/// Encodes an exact three-byte target command.
#[must_use]
pub fn encode_motor_command(command: TargetCommand) -> CanFrame {
    let [low, high] = command.target_ticks().to_le_bytes();
    CanFrame::classic_data(
        standard_identifier(MOTOR_COMMAND_ID),
        &[low, high, u8::from(command.enabled())],
    )
    .expect("fixed target command is a valid Classic CAN frame")
}

/// Decodes only a valid, addressed target command.
#[must_use]
pub fn decode_motor_command(frame: &CanFrame) -> MotorCommandFrameDisposition {
    if frame.identifier() != standard_identifier(MOTOR_COMMAND_ID) {
        return MotorCommandFrameDisposition::Ignored;
    }
    let payload = match frame {
        CanFrame::ClassicData(data) => data.payload(),
        _ => {
            return MotorCommandFrameDisposition::Rejected(
                MotorCommandFrameError::WrongFrameForm {
                    actual: frame.form(),
                },
            );
        }
    };
    if payload.len() != COMMAND_LENGTH {
        return MotorCommandFrameDisposition::Rejected(
            MotorCommandFrameError::UnexpectedPayloadLength {
                actual: payload.len(),
            },
        );
    }
    let target = u16::from_le_bytes([payload[0], payload[1]]);
    let control = payload[2];
    if control & !ENABLED_BIT != 0 {
        return MotorCommandFrameDisposition::Rejected(
            MotorCommandFrameError::ReservedControlBits { value: control },
        );
    }
    if control == 0 {
        return if target == 0 {
            MotorCommandFrameDisposition::Accepted(TargetCommand::stop())
        } else {
            MotorCommandFrameDisposition::Rejected(
                MotorCommandFrameError::DisabledTargetMustBeZero { value: target },
            )
        };
    }
    match TargetCommand::move_to(target) {
        Ok(command) => MotorCommandFrameDisposition::Accepted(command),
        Err(_) => {
            MotorCommandFrameDisposition::Rejected(MotorCommandFrameError::TargetOutOfRange {
                value: target,
            })
        }
    }
}

/// Encodes one exact eight-byte Classic-CAN status publication.
#[must_use]
pub fn encode_motor_status(status: MotorStatus) -> CanFrame {
    let [actual_low, actual_high] = status.actual_position_ticks().to_le_bytes();
    let [target_low, target_high] = status.target_position_ticks().to_le_bytes();
    let mut flags = 0;
    if status.enabled() {
        flags |= STATUS_ENABLED_BIT;
    }
    if status.moving() {
        flags |= STATUS_MOVING_BIT;
    }
    if status.at_min_end_stop() {
        flags |= STATUS_AT_MIN_BIT;
    }
    if status.at_max_end_stop() {
        flags |= STATUS_AT_MAX_BIT;
    }
    CanFrame::classic_data(
        standard_identifier(MOTOR_STATUS_CLASSIC_ID),
        &[
            actual_low,
            actual_high,
            target_low,
            target_high,
            flags,
            status.rolling_counter(),
            FIXED_RATE_TICKS_PER_SECOND,
            0,
        ],
    )
    .expect("fixed target status is a valid Classic CAN frame")
}

/// Decodes an exact eight-byte status frame.
pub fn decode_motor_status(frame: &CanFrame) -> Result<MotorStatus, MotorStatusFrameError> {
    if frame.identifier() != standard_identifier(MOTOR_STATUS_CLASSIC_ID) {
        return Err(MotorStatusFrameError::UnexpectedIdentifier {
            actual: frame.identifier(),
        });
    }
    let payload = match frame {
        CanFrame::ClassicData(data) => data.payload(),
        _ => {
            return Err(MotorStatusFrameError::WrongFrameForm {
                actual: frame.form(),
            });
        }
    };
    if payload.len() != STATUS_LENGTH {
        return Err(MotorStatusFrameError::UnexpectedPayloadLength {
            actual: payload.len(),
        });
    }
    let actual = u16::from_le_bytes([payload[0], payload[1]]);
    let target = u16::from_le_bytes([payload[2], payload[3]]);
    if actual > MAX_POSITION_TICKS || target > MAX_POSITION_TICKS {
        return Err(MotorStatusFrameError::PositionOutOfRange { actual, target });
    }
    let flags = payload[4];
    if flags & STATUS_RESERVED_MASK != 0 {
        return Err(MotorStatusFrameError::ReservedFlagsNonZero { value: flags });
    }
    if payload[6] != FIXED_RATE_TICKS_PER_SECOND {
        return Err(MotorStatusFrameError::UnexpectedFixedRate { actual: payload[6] });
    }
    if payload[7] != 0 {
        return Err(MotorStatusFrameError::ReservedByteNonZero { value: payload[7] });
    }
    Ok(MotorStatus {
        actual_position_ticks: actual,
        target_position_ticks: target,
        enabled: flags & STATUS_ENABLED_BIT != 0,
        moving: flags & STATUS_MOVING_BIT != 0,
        at_min_end_stop: flags & STATUS_AT_MIN_BIT != 0,
        at_max_end_stop: flags & STATUS_AT_MAX_BIT != 0,
        rolling_counter: payload[5],
    })
}

/// Encodes a ready heartbeat.
#[must_use]
pub fn encode_motor_heartbeat(heartbeat: MotorHeartbeat) -> CanFrame {
    CanFrame::classic_data(
        standard_identifier(MOTOR_HEARTBEAT_ID),
        &[READY_STATE, heartbeat.counter()],
    )
    .expect("fixed target heartbeat is a valid Classic CAN frame")
}

/// Decodes an exact ready heartbeat.
pub fn decode_motor_heartbeat(
    frame: &CanFrame,
) -> Result<MotorHeartbeat, MotorHeartbeatFrameError> {
    if frame.identifier() != standard_identifier(MOTOR_HEARTBEAT_ID) {
        return Err(MotorHeartbeatFrameError::UnexpectedIdentifier {
            actual: frame.identifier(),
        });
    }
    let payload = match frame {
        CanFrame::ClassicData(data) => data.payload(),
        _ => {
            return Err(MotorHeartbeatFrameError::WrongFrameForm {
                actual: frame.form(),
            });
        }
    };
    if payload.len() != HEARTBEAT_LENGTH {
        return Err(MotorHeartbeatFrameError::UnexpectedPayloadLength {
            actual: payload.len(),
        });
    }
    if payload[0] != READY_STATE {
        return Err(MotorHeartbeatFrameError::UnexpectedState { actual: payload[0] });
    }
    Ok(MotorHeartbeat::ready(payload[1]))
}
