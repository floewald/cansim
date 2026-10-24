//! Local inert-file adapter for the virtual motor workspace tracer.

use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

use cansim_application::{
    MAX_MOTOR_WORKSPACE_DOCUMENT_BYTES, MotorWorkspaceAction, MotorWorkspaceDefinition,
    MotorWorkspaceReport, MotorWorkspaceSpec,
};
use serde::Deserialize;
use serde_json::json;

use crate::{CliCommand, CliParseError};

// Deserialize directly into strict structs: parsing through a JSON Value first
// would silently collapse duplicate keys before validation could reject them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkspaceDocument {
    version: u32,
    profile: String,
    mode: String,
    name: String,
    status_period_ms: u64,
    actions: Vec<ActionDocument>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActionDocument {
    id: String,
    target_ticks: u16,
}

/// Reads at most 16 KiB + a sentinel byte, and never evaluates source code.
pub fn read_motor_workspace(path: &Path) -> Result<MotorWorkspaceDefinition, String> {
    // Check before open: opening a serial device can change control lines and
    // opening a FIFO can block. Reject symlinks too; do not follow a project
    // link to a device. The descriptor check below covers ordinary replacement
    // with another file type, not a hostile concurrent pathname-swap sandbox.
    if !std::fs::symlink_metadata(path)
        .map_err(|error| format!("{}: {error}", path.display()))?
        .is_file()
    {
        return Err(
            "workspace input must be a regular local file (not a symlink or device)".into(),
        );
    }
    let file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if !file
        .metadata()
        .map_err(|error| error.to_string())?
        .is_file()
    {
        return Err("workspace input must be a regular local file".into());
    }
    let mut bytes = Vec::new();
    file.take((MAX_MOTOR_WORKSPACE_DOCUMENT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > MAX_MOTOR_WORKSPACE_DOCUMENT_BYTES {
        return Err("workspace document exceeds 16384 bytes".into());
    }
    let document: WorkspaceDocument =
        serde_json::from_slice(&bytes).map_err(|error| format!("workspace JSON: {error}"))?;
    MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
        version: document.version,
        profile: document.profile,
        mode: document.mode,
        name: document.name,
        status_period_ms: document.status_period_ms,
        actions: document
            .actions
            .into_iter()
            .map(|action| MotorWorkspaceAction {
                id: action.id,
                target_ticks: action.target_ticks,
            })
            .collect(),
    })
    .map_err(|error| error.to_string())
}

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
        "observations": observations, "status_samples": samples,
    }))
    .expect("workspace report contains serializable values")
}
