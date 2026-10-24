//! Inert action-map preparation, not physical permission or a second sender.

use crate::{MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspaceError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuardedWorkspaceActions {
    name: String,
    actions: Vec<MotorWorkspaceAction>,
}

impl GuardedWorkspaceActions {
    /// Copy validated definitions only. The physical owner must separately
    /// validate its displayed selection, grant, audit and actuator policy.
    #[must_use]
    pub fn from_definition(definition: &MotorWorkspaceDefinition) -> Self {
        Self {
            name: definition.spec().name.clone(),
            actions: definition.spec().actions.clone(),
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn actions(&self) -> &[MotorWorkspaceAction] {
        &self.actions
    }

    pub fn target_for(&self, id: &str) -> Result<u16, MotorWorkspaceError> {
        self.actions
            .iter()
            .find(|action| action.id == id)
            .map(|action| action.target_ticks)
            .ok_or_else(|| {
                crate::motor_workspace::invalid("action", "unknown bound workspace action")
            })
    }
}
