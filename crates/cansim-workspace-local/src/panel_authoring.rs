//! Serialization and explicit create-new storage for owned v2 panel workspaces.
use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::Path,
};

use cansim_application::{
    MAX_MOTOR_WORKSPACE_DOCUMENT_BYTES, MotorWorkspaceDefinition, MotorWorkspaceWidget,
};
use serde_json::json;

/// Encode validated v2 panel data; refuse other versions rather than dropping fields.
pub fn serialize_motor_panel_workspace_json(
    definition: &MotorWorkspaceDefinition,
) -> Result<Vec<u8>, String> {
    let spec = definition.spec();
    if spec.version != 2 || spec.cyclic_command.is_some() {
        return Err("panel export supports version 2 only".into());
    }
    let panel = spec.panel.as_ref().ok_or("version 2 panel is missing")?;
    let widgets: Vec<_> = panel
        .widgets
        .iter()
        .map(|widget| match widget {
            MotorWorkspaceWidget::TargetInput { label, input_id, minimum, maximum, step, initial } => json!({"kind":"target_input","label":label,"input_id":input_id,"minimum":minimum,"maximum":maximum,"step":step,"initial":initial}),
            MotorWorkspaceWidget::Gauge { label, source, minimum, maximum } => json!({"kind":"gauge","label":label,"source":source.id(),"minimum":minimum,"maximum":maximum}),
            MotorWorkspaceWidget::Button { label, action_id } => {
                json!({"kind":"button","label":label,"action_id":action_id})
            }
            MotorWorkspaceWidget::Value { label, source } => {
                json!({"kind":"value","label":label,"source":source.id()})
            }
            MotorWorkspaceWidget::Indicator { label, source } => {
                json!({"kind":"indicator","label":label,"source":source.id()})
            }
        })
        .collect();
    let value = json!({"version":spec.version,"profile":spec.profile,"mode":spec.mode,"name":spec.name,
        "status_period_ms":spec.status_period_ms,"actions":spec.actions.iter().map(|a|json!({"id":a.id,"target_ticks":a.target_ticks})).collect::<Vec<_>>(),
        "panel":{"title":panel.title,"widgets":widgets}});
    let bytes =
        serde_json::to_vec_pretty(&value).map_err(|error| format!("panel JSON: {error}"))?;
    if bytes.len() > MAX_MOTOR_WORKSPACE_DOCUMENT_BYTES {
        return Err("panel document exceeds 16384 bytes".into());
    }
    Ok(bytes)
}

/// Write a new user-selected file. Existing paths are never opened or replaced.
/// A failure after creation may leave an incomplete file; inspect it, do not
/// automatically retry or assume that a failed write created no file.
pub fn write_new_motor_panel_workspace(
    path: &Path,
    definition: &MotorWorkspaceDefinition,
) -> Result<(), String> {
    if !path.is_absolute() || path.as_os_str().as_encoded_bytes().len() > 4096 {
        return Err("use an absolute new file path of at most 4096 bytes".into());
    }
    let bytes = serialize_motor_panel_workspace_json(definition)?;
    write_new_bytes(path, &bytes, |file, data| {
        file.write_all(data)?;
        file.sync_all()
    })
}

pub(crate) fn write_new_bytes(
    path: &Path,
    bytes: &[u8],
    write: impl FnOnce(&mut File, &[u8]) -> std::io::Result<()>,
) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("could not create new workspace file: {error}"))?;
    write(&mut file, bytes)
        .map_err(|error| format!("workspace file was created but may be incomplete; inspect it before another save: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_write_failure_reports_existing_incomplete_file_without_overwriting() {
        let root = (0..1000)
            .find_map(|n| {
                let path = std::env::temp_dir()
                    .join(format!("cansim-panel-partial-{}-{n}", std::process::id()));
                std::fs::create_dir(&path).ok().map(|()| path)
            })
            .unwrap();
        let destination = root.join("new.json");
        let error = write_new_bytes(&destination, b"first then more", |file, bytes| {
            file.write_all(&bytes[..5])?;
            Err(std::io::Error::other("simulated short write"))
        })
        .unwrap_err();
        assert!(error.contains("created") && error.contains("incomplete"));
        assert_eq!(std::fs::read(&destination).unwrap(), b"first");
        assert!(
            write_new_bytes(&destination, b"replacement", |file, bytes| file
                .write_all(bytes))
            .is_err()
        );
        assert_eq!(std::fs::read(&destination).unwrap(), b"first");
        std::fs::remove_dir_all(root).unwrap();
    }
}
