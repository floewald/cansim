//! Plain presentation metadata. No widget owns execution or permissions.

use crate::{MotorWorkspaceAction, MotorWorkspaceError, motor_workspace::invalid};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorWorkspacePanel {
    pub title: String,
    pub widgets: Vec<MotorWorkspaceWidget>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotorWorkspaceWidget {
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
        source: MotorWorkspaceValueSource,
        minimum: u16,
        maximum: u16,
    },
    Button {
        label: String,
        action_id: String,
    },
    Value {
        label: String,
        source: MotorWorkspaceValueSource,
    },
    Indicator {
        label: String,
        source: MotorWorkspaceIndicatorSource,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorWorkspaceValueSource {
    RequestedTargetTicks,
    ReportedTargetTicks,
    ReportedActualTicks,
}
impl MotorWorkspaceValueSource {
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::RequestedTargetTicks => "motor.requested_target_ticks",
            Self::ReportedTargetTicks => "motor.reported_target_ticks",
            Self::ReportedActualTicks => "motor.reported_actual_ticks",
        }
    }
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "motor.requested_target_ticks" => Some(Self::RequestedTargetTicks),
            "motor.reported_target_ticks" => Some(Self::ReportedTargetTicks),
            "motor.reported_actual_ticks" => Some(Self::ReportedActualTicks),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorWorkspaceIndicatorSource {
    StatusAvailable,
}
impl MotorWorkspaceIndicatorSource {
    #[must_use]
    pub const fn id(self) -> &'static str {
        "motor.status_available"
    }
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        (id == Self::StatusAvailable.id()).then_some(Self::StatusAvailable)
    }
}

pub(super) fn validate_text(text: &str, field: &str) -> Result<(), MotorWorkspaceError> {
    if text.trim().is_empty() || text.len() > 120 || text.chars().any(char::is_control) {
        return Err(invalid(
            field,
            "use nonblank plain text of at most 120 UTF-8 bytes without control characters",
        ));
    }
    Ok(())
}

impl MotorWorkspacePanel {
    pub(super) fn validate(
        &self,
        actions: &[MotorWorkspaceAction],
    ) -> Result<(), MotorWorkspaceError> {
        validate_text(&self.title, "panel.title")?;
        if !(1..=16).contains(&self.widgets.len()) {
            return Err(invalid("panel.widgets", "use 1..=16 widgets"));
        }
        let mut inputs = std::collections::BTreeSet::new();
        for (index, widget) in self.widgets.iter().enumerate() {
            let label = match widget {
                MotorWorkspaceWidget::TargetInput {
                    label,
                    input_id,
                    minimum,
                    maximum,
                    step,
                    initial,
                } => {
                    if input_id.is_empty()
                        || input_id.len() > 64
                        || !input_id.as_bytes()[0].is_ascii_alphabetic()
                        || !input_id
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                        || !inputs.insert(input_id)
                    {
                        return Err(invalid(
                            format!("panel.widgets[{index}].input_id"),
                            "use a unique 1..64 byte ASCII identifier",
                        ));
                    }
                    if minimum >= maximum
                        || *maximum > 1000
                        || *step == 0
                        || !(maximum - minimum).is_multiple_of(*step)
                        || initial < minimum
                        || initial > maximum
                        || !(initial - minimum).is_multiple_of(*step)
                    {
                        return Err(invalid(
                            format!("panel.widgets[{index}]"),
                            "use 0..1000 bounds, positive step dividing the range, and an initial value on that step",
                        ));
                    }
                    label
                }
                MotorWorkspaceWidget::Gauge {
                    label,
                    minimum,
                    maximum,
                    ..
                } => {
                    if minimum >= maximum || *maximum > 1000 {
                        return Err(invalid(
                            format!("panel.widgets[{index}]"),
                            "gauge limits must increase within 0..1000 ticks",
                        ));
                    }
                    label
                }
                MotorWorkspaceWidget::Button { label, action_id } => {
                    if !actions.iter().any(|action| action.id == *action_id) {
                        return Err(invalid(
                            format!("panel.widgets[{index}].action_id"),
                            "unknown configured action",
                        ));
                    }
                    label
                }
                MotorWorkspaceWidget::Value { label, .. }
                | MotorWorkspaceWidget::Indicator { label, .. } => label,
            };
            validate_text(label, &format!("panel.widgets[{index}].label"))?;
        }
        Ok(())
    }
}

impl MotorWorkspacePanel {
    /// Resolve only a declared bounded input. A UI value cannot create a binding.
    pub fn input_target_for(&self, id: &str, value: u16) -> Result<u16, MotorWorkspaceError> {
        for widget in &self.widgets {
            if let MotorWorkspaceWidget::TargetInput {
                input_id,
                minimum,
                maximum,
                step,
                ..
            } = widget
                && input_id == id
            {
                if value < *minimum
                    || value > *maximum
                    || *step == 0
                    || !(value - minimum).is_multiple_of(*step)
                {
                    return Err(invalid(
                        "input.value",
                        "value is outside the declared range or step",
                    ));
                }
                return Ok(value);
            }
        }
        Err(invalid("input.id", "unknown declared target input"))
    }
}
