//! Shared plain widget DTO. Values/provenance are supplied by the owning source.
use cansim_application::{MotorWorkspacePanel, MotorWorkspaceValueSource, MotorWorkspaceWidget};
use serde::Serialize;

#[derive(Default)]
pub(crate) struct PanelValues {
    pub requested: Option<u16>,
    pub reported_target: Option<u16>,
    pub reported_actual: Option<u16>,
    pub status_available: bool,
}
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ProjectedWorkspacePanel {
    title: String,
    widgets: Vec<Widget>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Widget {
    TargetInput {
        label: String,
        input_id: String,
        minimum: u16,
        maximum: u16,
        step: u16,
        initial: u16,
        value: Option<u16>,
    },
    Gauge {
        label: String,
        source: &'static str,
        minimum: u16,
        maximum: u16,
        value: Option<u16>,
    },
    Button {
        label: String,
        action_id: String,
    },
    Value {
        label: String,
        source: &'static str,
        value: Option<u16>,
    },
    Indicator {
        label: String,
        source: &'static str,
        value: bool,
    },
}
impl ProjectedWorkspacePanel {
    pub(crate) fn new(panel: &MotorWorkspacePanel, values: &PanelValues) -> Self {
        Self {
            title: panel.title.clone(),
            widgets: panel
                .widgets
                .iter()
                .map(|widget| match widget {
                    MotorWorkspaceWidget::TargetInput {
                        label,
                        input_id,
                        minimum,
                        maximum,
                        step,
                        initial,
                    } => Widget::TargetInput {
                        label: label.clone(),
                        input_id: input_id.clone(),
                        minimum: *minimum,
                        maximum: *maximum,
                        step: *step,
                        initial: *initial,
                        value: values.requested,
                    },
                    MotorWorkspaceWidget::Gauge {
                        label,
                        source,
                        minimum,
                        maximum,
                    } => Widget::Gauge {
                        label: label.clone(),
                        source: source.id(),
                        minimum: *minimum,
                        maximum: *maximum,
                        value: match source {
                            MotorWorkspaceValueSource::RequestedTargetTicks => values.requested,
                            MotorWorkspaceValueSource::ReportedTargetTicks => {
                                values.reported_target
                            }
                            MotorWorkspaceValueSource::ReportedActualTicks => {
                                values.reported_actual
                            }
                        },
                    },
                    MotorWorkspaceWidget::Button { label, action_id } => Widget::Button {
                        label: label.clone(),
                        action_id: action_id.clone(),
                    },
                    MotorWorkspaceWidget::Value { label, source } => Widget::Value {
                        label: label.clone(),
                        source: source.id(),
                        value: match source {
                            MotorWorkspaceValueSource::RequestedTargetTicks => values.requested,
                            MotorWorkspaceValueSource::ReportedTargetTicks => {
                                values.reported_target
                            }
                            MotorWorkspaceValueSource::ReportedActualTicks => {
                                values.reported_actual
                            }
                        },
                    },
                    MotorWorkspaceWidget::Indicator { label, source } => Widget::Indicator {
                        label: label.clone(),
                        source: source.id(),
                        value: values.status_available,
                    },
                })
                .collect(),
        }
    }
}
