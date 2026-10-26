//! Local inert-file adapter for the virtual motor workspace tracer.

use cansim_application::MotorWorkspaceReport;
pub use cansim_workspace_local::read_motor_workspace;
use serde_json::json;
use std::path::PathBuf;

use crate::{CliCommand, CliParseError};

pub(crate) fn parse_workspace_arguments(arguments: &[String]) -> Result<CliCommand, CliParseError> {
    let invalid = || CliParseError::InvalidWorkspaceArguments;
    let operation = arguments.get(1).map(String::as_str).ok_or_else(invalid)?;
    if !matches!(operation, "validate" | "run") {
        return Err(invalid());
    }
    let mut input = None;
    let mut action = None;
    let mut duration_ms = None;
    let mut index = 2;
    while let Some(option) = arguments.get(index) {
        let value = arguments
            .get(index + 1)
            .filter(|value| !value.is_empty() && !value.starts_with("--"))
            .ok_or_else(invalid)?;
        match option.as_str() {
            "--input" if input.is_none() => input = Some(PathBuf::from(value)),
            "--action" if operation == "run" && action.is_none() => action = Some(value.clone()),
            "--duration-ms" if operation == "run" && duration_ms.is_none() => {
                duration_ms = Some(
                    value
                        .parse::<u64>()
                        .ok()
                        .filter(|value| (1..=60_000).contains(value))
                        .ok_or_else(invalid)?,
                );
            }
            _ => return Err(invalid()),
        }
        index += 2;
    }
    let input = input.ok_or_else(invalid)?;
    if operation == "validate" {
        Ok(CliCommand::ValidateMotorWorkspace { input })
    } else {
        Ok(CliCommand::RunMotorWorkspace {
            input,
            action: action.ok_or_else(invalid)?,
            duration_ms: duration_ms.ok_or_else(invalid)?,
        })
    }
}

/// Integers used as event references/timestamps remain decimal strings; values
/// in fixture ticks are small numbers. No observation is labeled physical CAN.
pub fn render_motor_workspace(report: &MotorWorkspaceReport) -> String {
    let observations: Vec<_> = report
        .observations
        .iter()
        .map(|raw| {
            json!({
                "sequence": raw.sequence.to_string(), "at_ns": raw.at_ns.to_string(),
                "endpoint": raw.observation.endpoint().value().to_string(),
                "source": "virtualLogicalDelivery",
                "standard_can_id": raw.observation.frame().identifier().raw(),
                "data": raw.observation.frame().payload(),
            })
        })
        .collect();
    let samples: Vec<_> = report.statuses.iter().map(|status| json!({
        "raw_sequence": status.raw_sequence.to_string(), "at_ns": status.at_ns.to_string(),
        "target_ticks": status.target_ticks, "actual_ticks": status.actual_ticks,
        "enabled": status.enabled, "moving": status.moving, "counter": status.rolling_counter,
    })).collect();
    serde_json::to_string_pretty(&json!({
        "format": "cansim-virtual-motor-workspace-report-v1",
        "mode": "virtual", "hardware_access": false,
        "profile": "motor-target-v1", "state": "finiteRunCompleted",
        "workspace_name": report.workspace_name, "action": report.action_id,
        "requested_target_ticks": report.requested_target_ticks, "elapsed_ms": report.elapsed_ms,
        "final_simulated_position_ticks": report.final_simulated_position_ticks,
        "position_meaning": "deterministic fixture ticks; not measured shaft feedback",
        "cyclic_command": report.cyclic_command.as_ref().map(|command| json!({
            "name": command.name, "signal_name": command.signal.name, "period_ms": command.period_ms,
            "transmitted_commands": report.observations.iter().filter(|raw| raw.observation.frame().identifier().raw() == 0x100).count().to_string(),
        })),
        "observations": observations, "status_samples": samples,
    }))
    .expect("workspace report contains serializable values")
}
