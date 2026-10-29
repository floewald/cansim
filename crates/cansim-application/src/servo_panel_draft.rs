//! Application-owned, inert authoring template for the virtual servo panel.

use crate::{
    MOTOR_WORKSPACE_PROFILE, MotorWorkspaceAction, MotorWorkspaceDefinition,
    MotorWorkspaceIndicatorSource, MotorWorkspacePanel, MotorWorkspaceSpec,
    MotorWorkspaceValueSource, MotorWorkspaceWidget,
};

/// The editable fields of the supported two-preset virtual servo template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServoPanelDraft {
    pub panel_title: String,
    pub low_label: String,
    pub low_target_ticks: u16,
    pub high_label: String,
    pub high_target_ticks: u16,
}

/// Build and validate inert workspace data. This never opens or changes a run.
pub fn build_servo_panel(draft: &ServoPanelDraft) -> Result<MotorWorkspaceDefinition, String> {
    use MotorWorkspaceIndicatorSource::StatusAvailable;
    use MotorWorkspaceValueSource::{
        ReportedActualTicks, ReportedTargetTicks, RequestedTargetTicks,
    };
    use MotorWorkspaceWidget::{Button, Indicator, Value};
    MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
        version: 2,
        profile: MOTOR_WORKSPACE_PROFILE.into(),
        mode: "virtual".into(),
        name: "Custom servo panel".into(),
        status_period_ms: 100,
        actions: vec![
            MotorWorkspaceAction {
                id: "low".into(),
                target_ticks: draft.low_target_ticks,
            },
            MotorWorkspaceAction {
                id: "high".into(),
                target_ticks: draft.high_target_ticks,
            },
        ],
        panel: Some(MotorWorkspacePanel {
            title: draft.panel_title.clone(),
            widgets: vec![
                Button {
                    label: draft.low_label.clone(),
                    action_id: "low".into(),
                },
                Button {
                    label: draft.high_label.clone(),
                    action_id: "high".into(),
                },
                Value {
                    label: "Requested target".into(),
                    source: RequestedTargetTicks,
                },
                Value {
                    label: "Reported target".into(),
                    source: ReportedTargetTicks,
                },
                Value {
                    label: "ECU-reported model position".into(),
                    source: ReportedActualTicks,
                },
                Indicator {
                    label: "Status received".into(),
                    source: StatusAvailable,
                },
            ],
        }),
        cyclic_command: None,
    })
    .map_err(|error| error.to_string())
}
