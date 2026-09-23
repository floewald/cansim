#![forbid(unsafe_code)]

//! Application-facing orchestration for Cansim's early virtual demos.
//!
//! This crate intentionally returns structured presentation-neutral report
//! values. The command-line demo renders them today; a desktop UI can reuse the
//! same application operation instead of owning simulation timing or CAN truth.

use std::error::Error;
use std::fmt;

use cansim_core::{CanFrameForm, CanFrameObserved, CanJournalPayload, VirtualInstant};
use cansim_motor_v1::{
    MOTOR_COMMAND_ID, MOTOR_STATUS_FD_ID, MotorCommand, MotorCommandFrameDisposition,
    MotorDirection, MotorScenario, MotorScenarioError, MotorStatusFrameError, decode_motor_command,
    decode_motor_status,
};

/// Virtual duration used by Cansim's built-in initial motor demonstration.
pub const MOTOR_DEMO_DURATION_NANOS: u64 = 1_000_000_000;

/// Runs the built-in all-virtual forward motor tracer demonstration.
///
/// The controller sends one enabled 100% forward Classic-CAN command at time
/// zero. The scenario advances to one virtual second and returns a structured
/// report of the final mechanics plus every observed command/status frame.
pub fn run_motor_demo() -> Result<MotorDemoReport, MotorDemoError> {
    let mut scenario = MotorScenario::new();
    let command = MotorCommand::new(true, MotorDirection::Forward, 100)
        .expect("the built-in motor demo command is valid");
    scenario.send_controller_command(command)?;
    scenario.advance_to(VirtualInstant::from_nanos(MOTOR_DEMO_DURATION_NANOS))?;

    let trace_rows = scenario
        .journal()
        .entries()
        .iter()
        .filter_map(|entry| match entry.payload() {
            CanJournalPayload::FrameObserved(observation) => Some(
                MotorDemoTraceRow::from_observation(entry.at().as_nanos(), observation),
            ),
            CanJournalPayload::TransmitIntent(_)
            | CanJournalPayload::TransmitAccepted(_)
            | CanJournalPayload::TransmitRejected(_)
            | CanJournalPayload::TransmitCompleted(_) => None,
        })
        .collect::<Result<Vec<_>, _>>()?;
    let state = scenario.motor_state();

    Ok(MotorDemoReport {
        duration_nanos: MOTOR_DEMO_DURATION_NANOS,
        final_state: MotorDemoMotorState {
            position_ticks: state.position_ticks(),
            moving: state.moving(),
            direction: state.direction(),
            at_min_end_stop: state.at_min_end_stop(),
            at_max_end_stop: state.at_max_end_stop(),
        },
        trace_rows,
    })
}

/// A structured result for the built-in virtual motor tracer demonstration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorDemoReport {
    duration_nanos: u64,
    final_state: MotorDemoMotorState,
    trace_rows: Vec<MotorDemoTraceRow>,
}

impl MotorDemoReport {
    /// Returns the explicit virtual duration advanced by the demonstration.
    #[must_use]
    pub const fn duration_nanos(&self) -> u64 {
        self.duration_nanos
    }

    /// Returns the final effective mechanical state.
    #[must_use]
    pub const fn final_state(&self) -> MotorDemoMotorState {
        self.final_state
    }

    /// Returns command and status observations in canonical trace order.
    #[must_use]
    pub fn trace_rows(&self) -> &[MotorDemoTraceRow] {
        &self.trace_rows
    }
}

/// Presentation-neutral final motor state returned by the demo application
/// operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorDemoMotorState {
    position_ticks: u16,
    moving: bool,
    direction: MotorDirection,
    at_min_end_stop: bool,
    at_max_end_stop: bool,
}

impl MotorDemoMotorState {
    /// Returns the floored published mechanical position.
    #[must_use]
    pub const fn position_ticks(self) -> u16 {
        self.position_ticks
    }

    /// Returns whether the motor was physically moving after the demo.
    #[must_use]
    pub const fn moving(self) -> bool {
        self.moving
    }

    /// Returns the effective physical direction after the demo.
    #[must_use]
    pub const fn direction(self) -> MotorDirection {
        self.direction
    }

    /// Returns whether the final state is at the minimum end stop.
    #[must_use]
    pub const fn at_min_end_stop(self) -> bool {
        self.at_min_end_stop
    }

    /// Returns whether the final state is at the maximum end stop.
    #[must_use]
    pub const fn at_max_end_stop(self) -> bool {
        self.at_max_end_stop
    }
}

/// One raw-and-decoded trace row returned by the built-in motor demonstration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorDemoTraceRow {
    at_nanos: u64,
    identifier: u32,
    raw_form: MotorDemoRawFrameForm,
    raw_payload: Box<[u8]>,
    kind: MotorDemoTraceKind,
}

impl MotorDemoTraceRow {
    fn from_observation(
        at_nanos: u64,
        observation: &CanFrameObserved,
    ) -> Result<Self, MotorDemoError> {
        let identifier = observation.frame().identifier().raw();
        let kind = match identifier {
            MOTOR_COMMAND_ID => match decode_motor_command(observation.frame()) {
                MotorCommandFrameDisposition::Accepted(command) => {
                    MotorDemoTraceKind::Command(MotorDemoCommand {
                        enabled: command.enabled(),
                        direction: command.direction(),
                        speed_percent: command.speed_percent(),
                    })
                }
                disposition => {
                    return Err(MotorDemoError::UnexpectedMotorCommandDisposition { disposition });
                }
            },
            MOTOR_STATUS_FD_ID => {
                let status = decode_motor_status(observation.frame())?;
                MotorDemoTraceKind::Status(MotorDemoStatus {
                    position_ticks: status.position_ticks(),
                    moving: status.moving(),
                    direction: status.direction(),
                    speed_percent: status.speed_percent(),
                    at_min_end_stop: status.at_min_end_stop(),
                    at_max_end_stop: status.at_max_end_stop(),
                    rolling_counter: status.rolling_counter(),
                })
            }
            _ => return Err(MotorDemoError::UnexpectedTraceIdentifier { identifier }),
        };
        let raw_form = match observation.frame().form() {
            CanFrameForm::ClassicData => MotorDemoRawFrameForm::ClassicCanData,
            CanFrameForm::FdData => MotorDemoRawFrameForm::CanFdData,
            actual => return Err(MotorDemoError::UnexpectedTraceFrameForm { actual }),
        };
        let raw_payload = observation
            .frame()
            .payload()
            .ok_or(MotorDemoError::UnexpectedPayloadlessTraceFrame { identifier })?
            .into();

        Ok(Self {
            at_nanos,
            identifier,
            raw_form,
            raw_payload,
            kind,
        })
    }

    /// Returns the virtual timestamp of this observation in nanoseconds.
    #[must_use]
    pub const fn at_nanos(&self) -> u64 {
        self.at_nanos
    }

    /// Returns the raw standard CAN identifier used by this fixture row.
    #[must_use]
    pub const fn identifier(&self) -> u32 {
        self.identifier
    }

    /// Returns the original validated raw frame form.
    #[must_use]
    pub const fn raw_form(&self) -> MotorDemoRawFrameForm {
        self.raw_form
    }

    /// Returns the exact immutable raw CAN payload bytes.
    #[must_use]
    pub fn raw_payload(&self) -> &[u8] {
        &self.raw_payload
    }

    /// Returns the decoded, fixture-local row meaning.
    #[must_use]
    pub const fn kind(&self) -> &MotorDemoTraceKind {
        &self.kind
    }
}

/// Raw CAN frame form represented in the closed built-in demo trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorDemoRawFrameForm {
    /// A Classic CAN data frame.
    ClassicCanData,
    /// A CAN FD data frame.
    CanFdData,
}

/// Decoded meaning for one motor-demo trace row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorDemoTraceKind {
    /// A Classic-CAN controller command.
    Command(MotorDemoCommand),
    /// A CAN-FD motor status publication.
    Status(MotorDemoStatus),
}

/// Decoded logical fields of the Classic-CAN motor command row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorDemoCommand {
    enabled: bool,
    direction: MotorDirection,
    speed_percent: u8,
}

impl MotorDemoCommand {
    /// Returns the decoded command enable bit.
    #[must_use]
    pub const fn enabled(self) -> bool {
        self.enabled
    }

    /// Returns the decoded requested direction.
    #[must_use]
    pub const fn direction(self) -> MotorDirection {
        self.direction
    }

    /// Returns the decoded requested speed percentage.
    #[must_use]
    pub const fn speed_percent(self) -> u8 {
        self.speed_percent
    }
}

/// Decoded logical fields of the CAN-FD motor-status row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotorDemoStatus {
    position_ticks: u16,
    moving: bool,
    direction: MotorDirection,
    speed_percent: u8,
    at_min_end_stop: bool,
    at_max_end_stop: bool,
    rolling_counter: u8,
}

impl MotorDemoStatus {
    /// Returns the decoded published position.
    #[must_use]
    pub const fn position_ticks(self) -> u16 {
        self.position_ticks
    }

    /// Returns whether the motor was physically moving when published.
    #[must_use]
    pub const fn moving(self) -> bool {
        self.moving
    }

    /// Returns the effective physical direction when published.
    #[must_use]
    pub const fn direction(self) -> MotorDirection {
        self.direction
    }

    /// Returns the effective published speed percentage.
    #[must_use]
    pub const fn speed_percent(self) -> u8 {
        self.speed_percent
    }

    /// Returns the minimum end-stop indicator.
    #[must_use]
    pub const fn at_min_end_stop(self) -> bool {
        self.at_min_end_stop
    }

    /// Returns the maximum end-stop indicator.
    #[must_use]
    pub const fn at_max_end_stop(self) -> bool {
        self.at_max_end_stop
    }

    /// Returns the decoded eight-bit rolling counter.
    #[must_use]
    pub const fn rolling_counter(self) -> u8 {
        self.rolling_counter
    }
}

/// A failure while building the known-good built-in motor demo report.
#[derive(Debug)]
pub enum MotorDemoError {
    /// The deterministic virtual scenario could not advance or transmit.
    Scenario(MotorScenarioError),
    /// A trace row using the command identifier failed fixture decoding.
    UnexpectedMotorCommandDisposition {
        /// The unexpected fixture decoder result.
        disposition: MotorCommandFrameDisposition,
    },
    /// A trace row using the status identifier failed fixture decoding.
    Status(MotorStatusFrameError),
    /// The closed built-in demo produced a frame outside its two known IDs.
    UnexpectedTraceIdentifier {
        /// The raw unrecognized identifier.
        identifier: u32,
    },
    /// The closed built-in demo produced a raw frame form it does not expose.
    UnexpectedTraceFrameForm {
        /// The unexpected raw CAN frame form.
        actual: CanFrameForm,
    },
    /// The closed built-in demo produced a payloadless frame observation.
    UnexpectedPayloadlessTraceFrame {
        /// The raw identifier on the invalid observation.
        identifier: u32,
    },
}

impl fmt::Display for MotorDemoError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scenario(error) => write!(formatter, "motor demo scenario error: {error}"),
            Self::UnexpectedMotorCommandDisposition { disposition } => write!(
                formatter,
                "built-in motor demo produced an unexpected command decode result: {disposition:?}"
            ),
            Self::Status(error) => write!(formatter, "motor demo status decode error: {error}"),
            Self::UnexpectedTraceIdentifier { identifier } => write!(
                formatter,
                "built-in motor demo produced unexpected CAN identifier {identifier:#x}"
            ),
            Self::UnexpectedTraceFrameForm { actual } => write!(
                formatter,
                "built-in motor demo produced unexpected CAN frame form {actual:?}"
            ),
            Self::UnexpectedPayloadlessTraceFrame { identifier } => write!(
                formatter,
                "built-in motor demo produced payloadless CAN frame {identifier:#x}"
            ),
        }
    }
}

impl Error for MotorDemoError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Scenario(error) => Some(error),
            Self::Status(error) => Some(error),
            Self::UnexpectedMotorCommandDisposition { .. }
            | Self::UnexpectedTraceIdentifier { .. }
            | Self::UnexpectedTraceFrameForm { .. }
            | Self::UnexpectedPayloadlessTraceFrame { .. } => None,
        }
    }
}

impl From<MotorScenarioError> for MotorDemoError {
    fn from(error: MotorScenarioError) -> Self {
        Self::Scenario(error)
    }
}

impl From<MotorStatusFrameError> for MotorDemoError {
    fn from(error: MotorStatusFrameError) -> Self {
        Self::Status(error)
    }
}
