//! Inert action-map preparation, not physical permission or a second sender.

use crate::{
    MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspaceError, MotorWorkspacePanel,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuardedWorkspaceActions {
    name: String,
    actions: Vec<MotorWorkspaceAction>,
    panel: Option<MotorWorkspacePanel>,
}

impl GuardedWorkspaceActions {
    /// Copy validated definitions only. The physical owner must separately
    /// validate its displayed selection, grant, audit and actuator policy.
    pub fn from_definition(
        definition: &MotorWorkspaceDefinition,
    ) -> Result<Self, MotorWorkspaceError> {
        // A physical action map cannot honor virtual periodic execution. Refuse
        // rather than silently stripping behavior or enabling a hidden sender.
        if definition.spec().cyclic_command.is_some() {
            return Err(crate::motor_workspace::invalid(
                "cyclic_command",
                "cyclic workspaces are virtual-only and cannot bind to physical attempts",
            ));
        }
        Ok(Self {
            name: definition.spec().name.clone(),
            actions: definition.spec().actions.clone(),
            panel: definition.spec().panel.clone(),
        })
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn actions(&self) -> &[MotorWorkspaceAction] {
        &self.actions
    }

    #[must_use]
    pub fn panel(&self) -> Option<&MotorWorkspacePanel> {
        self.panel.as_ref()
    }

    pub fn input_target_for(&self, id: &str, value: u16) -> Result<u16, MotorWorkspaceError> {
        self.panel
            .as_ref()
            .ok_or_else(|| crate::motor_workspace::invalid("input", "no bound panel inputs"))?
            .input_target_for(id, value)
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
