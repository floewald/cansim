//! Validated, finite virtual workspace over the existing target-position fixture.
//!
//! This application boundary accepts data, never Python code or device handles.
//! Serialization belongs to the CLI/native adapter, not the simulation engine.

use std::{error::Error, fmt};

use crate::{
    MotorWorkspaceCyclicCommand, MotorWorkspacePanel, motor_workspace_panel::validate_text,
};
use cansim_core::{CanFrameObserved, CanIdentifier, CanJournalPayload, VirtualInstant};
use cansim_motor_target_v1::{
    MOTOR_STATUS_CLASSIC_ID, MotorTargetScenario, TargetCommand, decode_motor_status,
    validate_status_period_ms,
};

/// Original schema, retained for callers generating the no-panel definition.
pub const MOTOR_WORKSPACE_VERSION: u32 = 1;
pub const MOTOR_WORKSPACE_PROFILE: &str = "motor-target-v1";
pub const MAX_MOTOR_WORKSPACE_DOCUMENT_BYTES: usize = 16_384;
pub const MAX_MOTOR_WORKSPACE_DURATION_MS: u64 = 60_000;

/// Untrusted definition data. Only `validate` can create an executable definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorWorkspaceSpec {
    pub version: u32,
    pub profile: String,
    pub mode: String,
    pub name: String,
    pub status_period_ms: u64,
    pub actions: Vec<MotorWorkspaceAction>,
    pub panel: Option<MotorWorkspacePanel>,
    pub cyclic_command: Option<MotorWorkspaceCyclicCommand>,
}

/// A named, fixed target, not an arbitrary frame sender or physical permission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorWorkspaceAction {
    pub id: String,
    pub target_ticks: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorWorkspaceDefinition {
    spec: MotorWorkspaceSpec,
}

impl MotorWorkspaceDefinition {
    /// Validates the entire supported profile without constructing a session.
    pub fn validate(spec: MotorWorkspaceSpec) -> Result<Self, MotorWorkspaceError> {
        if !matches!(
            (spec.version, &spec.panel, &spec.cyclic_command),
            (1, None, None) | (2, Some(_), None) | (3, Some(_), Some(_))
        ) {
            return Err(invalid(
                "version/panel/cyclic_command",
                "use version1 without panel/cyclic, version2 with panel only, or version3 with panel and cyclic_command",
            ));
        }
        if spec.profile != MOTOR_WORKSPACE_PROFILE {
            return Err(invalid(
                "profile",
                "expected motor-target-v1 (not motor-v1)",
            ));
        }
        if spec.mode != "virtual" {
            return Err(invalid(
                "mode",
                "only virtual workspaces are supported; no physical permission",
            ));
        }
        validate_text(&spec.name, "name")?;
        validate_status_period_ms(spec.status_period_ms)
            .map_err(|error| invalid("status_period_ms", error.to_string()))?;
        if spec.actions.len() != 2 {
            return Err(invalid(
                "actions",
                "this tracer requires exactly two named fixed-target actions",
            ));
        }
        for (index, action) in spec.actions.iter().enumerate() {
            if !valid_action_id(&action.id) {
                return Err(invalid(
                    format!("actions[{index}].id"),
                    "use 1..=64 ASCII characters: start with a letter, then letters, digits, '_' or '-'",
                ));
            }
            if spec.actions[..index]
                .iter()
                .any(|other| other.id == action.id)
            {
                return Err(invalid(
                    format!("actions[{index}].id"),
                    format!("duplicate action {:?}", action.id),
                ));
            }
            TargetCommand::move_to(action.target_ticks).map_err(|error| {
                invalid(format!("actions[{index}].target_ticks"), error.to_string())
            })?;
        }
        if let Some(panel) = &spec.panel {
            panel.validate(&spec.actions)?;
        }
        if let Some(command) = &spec.cyclic_command {
            command.validate()?;
        }
        Ok(Self { spec })
    }

    #[must_use]
    pub const fn spec(&self) -> &MotorWorkspaceSpec {
        &self.spec
    }

    pub(super) fn create_scenario(&self) -> Result<MotorTargetScenario, MotorWorkspaceError> {
        let result = if let Some(command) = &self.spec.cyclic_command {
            MotorTargetScenario::with_cyclic_command_ms(
                self.spec.status_period_ms,
                command.period_ms,
            )
        } else {
            MotorTargetScenario::with_status_period_ms(self.spec.status_period_ms)
        };
        result.map_err(|error| invalid("start", error.to_string()))
    }

    /// Runs one fresh finite scenario. There are no threads, clocks, callbacks,
    /// serial owners or previous-run state to inherit through this operation.
    pub fn run(
        &self,
        action_id: &str,
        duration_ms: u64,
    ) -> Result<MotorWorkspaceReport, MotorWorkspaceError> {
        let action = self
            .spec
            .actions
            .iter()
            .find(|action| action.id == action_id)
            .ok_or_else(|| {
                invalid(
                    "action",
                    format!(
                        "unknown action {action_id:?}; available: {}, {}",
                        self.spec.actions[0].id, self.spec.actions[1].id
                    ),
                )
            })?;
        if !(1..=MAX_MOTOR_WORKSPACE_DURATION_MS).contains(&duration_ms) {
            return Err(invalid(
                "duration_ms",
                "must be 1..=60000 virtual milliseconds",
            ));
        }
        let mut scenario = self.create_scenario()?;
        let command = TargetCommand::move_to(action.target_ticks)
            .map_err(|error| invalid("action", error.to_string()))?;
        if self.spec.cyclic_command.is_some() {
            scenario
                .stage_cyclic_command(command)
                .map_err(|error| invalid("execution", error.to_string()))?;
        } else {
            scenario
                .send_controller_command(command)
                .map_err(|error| invalid("execution", error.to_string()))?;
        }
        scenario
            .advance_to(VirtualInstant::from_nanos(duration_ms * 1_000_000))
            .map_err(|error| invalid("execution", error.to_string()))?;

        let mut observations = Vec::new();
        let mut statuses = Vec::new();
        for entry in scenario.journal().entries() {
            if let CanJournalPayload::FrameObserved(observation) = entry.payload() {
                let sequence = entry.sequence().value();
                let at_ns = entry.at().as_nanos();
                // Match the full identifier, then use the strict fixture codec;
                // never reinterpret an extended-ID or wrong-form near miss.
                if observation.frame().identifier()
                    == CanIdentifier::standard(MOTOR_STATUS_CLASSIC_ID).expect("fixture ID")
                {
                    let status = decode_motor_status(observation.frame())
                        .map_err(|error| invalid("status", error.to_string()))?;
                    statuses.push(MotorWorkspaceStatus {
                        raw_sequence: sequence,
                        at_ns,
                        target_ticks: status.target_position_ticks(),
                        actual_ticks: status.actual_position_ticks(),
                        enabled: status.enabled(),
                        moving: status.moving(),
                        rolling_counter: status.rolling_counter(),
                    });
                }
                observations.push(MotorWorkspaceObservation {
                    sequence,
                    at_ns,
                    observation: observation.clone(),
                });
            }
        }
        Ok(MotorWorkspaceReport {
            workspace_name: self.spec.name.clone(),
            action_id: action.id.clone(),
            requested_target_ticks: action.target_ticks,
            elapsed_ms: duration_ms,
            final_simulated_position_ticks: scenario.motor_state().position_ticks(),
            observations,
            statuses,
            cyclic_command: self.spec.cyclic_command.clone(),
        })
    }
}

fn valid_action_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.as_bytes()[0].is_ascii_alphabetic()
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

/// Original logical observation, retaining its core-owned capture/provenance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorWorkspaceObservation {
    pub sequence: u64,
    pub at_ns: u64,
    pub observation: CanFrameObserved,
}

/// Derived fixture values linked to an original observation, not shaft feedback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorWorkspaceStatus {
    pub raw_sequence: u64,
    pub at_ns: u64,
    pub target_ticks: u16,
    pub actual_ticks: u16,
    pub enabled: bool,
    pub moving: bool,
    pub rolling_counter: u8,
}

/// Historical result of a completed finite run, not a live session handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorWorkspaceReport {
    pub workspace_name: String,
    pub action_id: String,
    pub requested_target_ticks: u16,
    pub elapsed_ms: u64,
    pub final_simulated_position_ticks: u16,
    pub observations: Vec<MotorWorkspaceObservation>,
    pub statuses: Vec<MotorWorkspaceStatus>,
    pub cyclic_command: Option<MotorWorkspaceCyclicCommand>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorWorkspaceError {
    pub field: String,
    pub detail: String,
}

pub(super) fn invalid(field: impl Into<String>, detail: impl Into<String>) -> MotorWorkspaceError {
    MotorWorkspaceError {
        field: field.into(),
        detail: detail.into(),
    }
}

impl fmt::Display for MotorWorkspaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.field, self.detail)
    }
}
impl Error for MotorWorkspaceError {}
