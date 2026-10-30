//! Strict, inert v1 motor-project wrapper around the existing CAN topology.
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};

use cansim_application::{MotorProjectBinding, VirtualMotorProjectDefinition};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    panel_authoring::write_new_bytes, parse_virtual_project_json, serialize_virtual_project_json,
};

/// Maximum size of the complete wrapper, not an independent topology allowance.
pub const MAX_VIRTUAL_MOTOR_PROJECT_BYTES: usize = 49_152;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    kind: String,
    profile: String,
    // RawValue is essential: Value would silently collapse nested duplicate
    // topology keys before the existing strict parser can reject them.
    topology: Box<RawValue>,
    bindings: Vec<Binding>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Binding {
    controller_participant: String,
    controller_port: String,
    motor_participant: String,
    motor_port: String,
    target_ticks: u16,
}

/// Parse complete inert data and validate through the shared application.
pub fn parse_virtual_motor_project_json(
    bytes: &[u8],
) -> Result<VirtualMotorProjectDefinition, String> {
    if bytes.len() > MAX_VIRTUAL_MOTOR_PROJECT_BYTES {
        return Err("motor project document exceeds 49152 bytes".into());
    }
    let doc: Document =
        serde_json::from_slice(bytes).map_err(|error| format!("motor project JSON: {error}"))?;
    if doc.version != 1 || doc.kind != "virtual-motor-project" || doc.profile != "motor-target-v1" {
        return Err(
            "motor project: only version 1 virtual-motor-project / motor-target-v1 is supported"
                .into(),
        );
    }
    let project = parse_virtual_project_json(doc.topology.get().as_bytes())?;
    let bindings = doc
        .bindings
        .into_iter()
        .map(|b| MotorProjectBinding {
            controller_participant: b.controller_participant,
            controller_port: b.controller_port,
            motor_participant: b.motor_participant,
            motor_port: b.motor_port,
            target_ticks: b.target_ticks,
        })
        .collect();
    VirtualMotorProjectDefinition::validate(project, bindings)
}

/// Serialize a validated definition without losing any topology or bindings.
pub fn serialize_virtual_motor_project_json(
    definition: &VirtualMotorProjectDefinition,
) -> Result<Vec<u8>, String> {
    let topology = String::from_utf8(serialize_virtual_project_json(definition.project())?)
        .map_err(|error| format!("motor project JSON: {error}"))?;
    let doc = Document {
        version: 1,
        kind: "virtual-motor-project".into(),
        profile: "motor-target-v1".into(),
        topology: RawValue::from_string(topology)
            .map_err(|error| format!("motor project JSON: {error}"))?,
        bindings: definition
            .bindings()
            .iter()
            .map(|b| Binding {
                controller_participant: b.controller_participant.clone(),
                controller_port: b.controller_port.clone(),
                motor_participant: b.motor_participant.clone(),
                motor_port: b.motor_port.clone(),
                target_ticks: b.target_ticks,
            })
            .collect(),
    };
    let bytes =
        serde_json::to_vec_pretty(&doc).map_err(|error| format!("motor project JSON: {error}"))?;
    if bytes.len() > MAX_VIRTUAL_MOTOR_PROJECT_BYTES {
        return Err("motor project document exceeds 49152 bytes".into());
    }
    Ok(bytes)
}

/// Open a bounded regular file only. This is not a hostile pathname sandbox.
pub fn read_virtual_motor_project(path: &Path) -> Result<VirtualMotorProjectDefinition, String> {
    if !std::fs::symlink_metadata(path)
        .map_err(|error| format!("{}: {error}", path.display()))?
        .is_file()
    {
        return Err(
            "motor project input must be a regular local file (not a symlink or device)".into(),
        );
    }
    let file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if !file
        .metadata()
        .map_err(|error| error.to_string())?
        .is_file()
    {
        return Err("motor project input must be a regular local file".into());
    }
    let mut bytes = Vec::new();
    file.take((MAX_VIRTUAL_MOTOR_PROJECT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    parse_virtual_motor_project_json(&bytes)
}

/// Create a new file only; a failed write may leave an incomplete new file.
pub fn write_new_virtual_motor_project(
    path: &Path,
    definition: &VirtualMotorProjectDefinition,
) -> Result<(), String> {
    if !path.is_absolute() || path.as_os_str().as_encoded_bytes().len() > 4096 {
        return Err("use an absolute new file path of at most 4096 bytes".into());
    }
    let bytes = serialize_virtual_motor_project_json(definition)?;
    write_new_bytes(path, &bytes, |file, data| {
        file.write_all(data)?;
        file.sync_all()
    })
}
