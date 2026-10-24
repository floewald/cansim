#![forbid(unsafe_code)]

//! Local adapter for Cansim-owned workspace files, shared by CLI and desktop.
//! Imported DBC material remains separate in `cansim-definition`.

use cansim_application::{
    MAX_MOTOR_WORKSPACE_DOCUMENT_BYTES, MotorWorkspaceAction, MotorWorkspaceDefinition,
    MotorWorkspaceSpec,
};
use serde::Deserialize;
use std::{fs::File, io::Read, path::Path};

// Direct strict deserialization preserves duplicate-key rejection. A Value
// intermediary would collapse duplicates before semantic validation.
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

/// Reads inert regular-file data only, never source code. Symlinks/devices/FIFOs
/// are preflight-refused; this is not a hostile pathname-race sandbox.
pub fn read_motor_workspace(path: &Path) -> Result<MotorWorkspaceDefinition, String> {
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
    parse_motor_workspace_json(&bytes)
}

/// Parses a supplied inert definition (including the bundled generated example).
pub fn parse_motor_workspace_json(bytes: &[u8]) -> Result<MotorWorkspaceDefinition, String> {
    if bytes.len() > MAX_MOTOR_WORKSPACE_DOCUMENT_BYTES {
        return Err("workspace document exceeds 16384 bytes".into());
    }
    let document: WorkspaceDocument =
        serde_json::from_slice(bytes).map_err(|error| format!("workspace JSON: {error}"))?;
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
