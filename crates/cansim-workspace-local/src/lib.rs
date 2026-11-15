#![forbid(unsafe_code)]

//! Local adapter for Cansim-owned workspace files, shared by CLI and desktop.
//! Imported DBC material remains separate in `cansim-definition`.

mod configured_measurement;
pub use configured_measurement::{
    ConfiguredOperation, MAX_CONFIGURED_OPERATIONS, configured_document_sha256,
    configured_measurement_json, run_configured_operations,
};

mod capture_workspace;
pub use capture_workspace::{
    MAX_CAPTURE_WORKSPACE_BYTES, parse_capture_workspace_json, serialize_capture_workspace_json,
};
mod panel_authoring;
mod servo_workbench;
pub use servo_workbench::{
    MAX_SERVO_WORKBENCH_BYTES, parse_servo_workbench_json, prepare_servo_workbench_json,
    serialize_servo_workbench_json, servo_workbench_virtual_json,
};
mod virtual_motor_project;
mod virtual_project;
pub use panel_authoring::{serialize_motor_panel_workspace_json, write_new_motor_panel_workspace};
pub use virtual_motor_project::{
    MAX_VIRTUAL_MOTOR_PROJECT_BYTES, parse_virtual_motor_project_json, read_virtual_motor_project,
    serialize_virtual_motor_project_json, write_new_virtual_motor_project,
};
pub use virtual_project::{parse_virtual_project_json, serialize_virtual_project_json};

use cansim_application::{
    MAX_MOTOR_WORKSPACE_DOCUMENT_BYTES, MotorWorkspaceAction, MotorWorkspaceCyclicCommand,
    MotorWorkspaceDefinition, MotorWorkspaceIndicatorSource, MotorWorkspacePanel,
    MotorWorkspaceSignal, MotorWorkspaceSpec, MotorWorkspaceValueSource, MotorWorkspaceWidget,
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
    #[serde(default, deserialize_with = "deserialize_panel")]
    panel: Option<PanelDocument>,
    #[serde(default, deserialize_with = "deserialize_cyclic")]
    cyclic_command: Option<CyclicDocument>,
}
fn deserialize_cyclic<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<CyclicDocument>, D::Error> {
    CyclicDocument::deserialize(deserializer).map(Some)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CyclicDocument {
    name: String,
    can_id: u32,
    extended: bool,
    frame_form: String,
    dlc: u8,
    period_ms: u64,
    signal: SignalDocument,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SignalDocument {
    name: String,
    start_bit: u16,
    bit_length: u16,
    byte_order: String,
    minimum: u16,
    maximum: u16,
}
impl CyclicDocument {
    fn into_application(self) -> MotorWorkspaceCyclicCommand {
        MotorWorkspaceCyclicCommand {
            name: self.name,
            can_id: self.can_id,
            extended: self.extended,
            frame_form: self.frame_form,
            dlc: self.dlc,
            period_ms: self.period_ms,
            signal: MotorWorkspaceSignal {
                name: self.signal.name,
                start_bit: self.signal.start_bit,
                bit_length: self.signal.bit_length,
                byte_order: self.signal.byte_order,
                minimum: self.signal.minimum,
                maximum: self.signal.maximum,
            },
        }
    }
}
// Missing is v1-compatible; explicit null is not a valid panel document.
fn deserialize_panel<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<PanelDocument>, D::Error> {
    PanelDocument::deserialize(deserializer).map(Some)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PanelDocument {
    title: String,
    widgets: Vec<WidgetDocument>,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum WidgetDocument {
    TargetInput {
        label: String,
        input_id: String,
        minimum: u16,
        maximum: u16,
        step: u16,
        initial: u16,
    },
    Gauge {
        label: String,
        source: String,
        minimum: u16,
        maximum: u16,
    },
    Button {
        label: String,
        action_id: String,
    },
    Value {
        label: String,
        source: String,
    },
    Indicator {
        label: String,
        source: String,
    },
}
impl PanelDocument {
    fn into_application(self) -> Result<MotorWorkspacePanel, String> {
        let widgets = self.widgets.into_iter().enumerate().map(|(index, widget)| {
            let unknown = || format!("panel.widgets[{index}].source: unknown source or wrong catalogue type; use motor.requested_target_ticks, motor.reported_target_ticks or motor.reported_actual_ticks for value; motor.status_available for indicator");
            Ok(match widget {
                WidgetDocument::TargetInput { label, input_id, minimum, maximum, step, initial } => MotorWorkspaceWidget::TargetInput { label, input_id, minimum, maximum, step, initial },
                WidgetDocument::Gauge { label, source, minimum, maximum } => MotorWorkspaceWidget::Gauge { label, source: MotorWorkspaceValueSource::from_id(&source).ok_or_else(unknown)?, minimum, maximum },
                WidgetDocument::Button { label, action_id } => MotorWorkspaceWidget::Button { label, action_id },
                WidgetDocument::Value { label, source } => MotorWorkspaceWidget::Value { label, source: MotorWorkspaceValueSource::from_id(&source).ok_or_else(unknown)? },
                WidgetDocument::Indicator { label, source } => MotorWorkspaceWidget::Indicator { label, source: MotorWorkspaceIndicatorSource::from_id(&source).ok_or_else(unknown)? },
            })
        }).collect::<Result<Vec<_>, String>>()?;
        Ok(MotorWorkspacePanel {
            title: self.title,
            widgets,
        })
    }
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
        cyclic_command: document
            .cyclic_command
            .map(CyclicDocument::into_application),
        panel: document
            .panel
            .map(PanelDocument::into_application)
            .transpose()?,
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

mod portable_project;
pub use portable_project::{PortableProject, load_portable_project};

mod shared_configured;
pub use shared_configured::{ConfiguredScopeDto, ConfiguredWorkspace};

mod configured_archive;

mod configured_scenario;
pub use configured_scenario::{MAX_SCENARIO_BYTES, run_scenario_json, validate_scenario_json};

mod configured_history;
pub use configured_history::{ConfiguredHistoryFilterDto, ConfiguredHistoryQueryDto};
