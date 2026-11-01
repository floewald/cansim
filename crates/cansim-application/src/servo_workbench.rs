//! Inert single-motor bench, panel and virtual rehearsal settings. No authority.
use crate::{
    CanChannelBinding, MotorWorkspaceCyclicCommand, MotorWorkspaceDefinition, MotorWorkspaceSignal,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchPlacement {
    pub id: String,
    pub x: u8,
    pub y: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServoWorkbenchSpec {
    pub name: String,
    pub network: String,
    pub controller: String,
    pub ecu: String,
    pub gateway: Option<CanChannelBinding>,
    /// Virtual rehearsal only. Physical execution uses explicitly selected targets.
    pub virtual_cycle_ms: Option<u64>,
    pub placement: Vec<BenchPlacement>,
    pub workspace: MotorWorkspaceDefinition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServoWorkbenchDefinition(ServoWorkbenchSpec);
impl ServoWorkbenchDefinition {
    pub fn validate(spec: ServoWorkbenchSpec) -> Result<Self, String> {
        for (field, value, limit) in [
            ("name", &spec.name, 120),
            ("network", &spec.network, 64),
            ("controller", &spec.controller, 120),
            ("ecu", &spec.ecu, 120),
        ] {
            if value.is_empty()
                || value.trim() != value
                || value.len() > limit
                || value.chars().any(char::is_control)
            {
                return Err(format!(
                    "bench {field}: use 1..{limit} bytes without surrounding whitespace or control characters"
                ));
            }
        }
        if spec.workspace.spec().version != 2 || spec.workspace.spec().cyclic_command.is_some() {
            return Err("bench requires a version 2 panel; periodic rehearsal is a separate virtual-only setting".into());
        }
        if spec
            .gateway
            .as_ref()
            .is_some_and(|g| g.network() != spec.network)
        {
            return Err("gateway binding must name this bench network".into());
        }
        let mut ids = std::collections::BTreeSet::new();
        if spec.placement.len() != 3
            || spec.placement.iter().any(|p| {
                !["controller", "gateway", "ecu"].contains(&p.id.as_str())
                    || p.x > 100
                    || p.y > 100
                    || !ids.insert(&p.id)
            })
        {
            return Err("placement requires controller, gateway and ecu exactly once with coordinates 0..100".into());
        }
        let result = Self(spec);
        result.virtual_workspace()?;
        Ok(result)
    }
    #[must_use]
    pub const fn spec(&self) -> &ServoWorkbenchSpec {
        &self.0
    }

    /// Explicitly replace authoring inputs, preserving physical binding and layout.
    /// A v2 import means on-demand actions; never retain an older periodic sender.
    pub fn with_imported_workspace(
        &self,
        workspace: MotorWorkspaceDefinition,
    ) -> Result<Self, String> {
        if workspace.spec().version != 2 {
            return Err("Import requires a version 2 panel workspace (on-demand actions); version 1 and cyclic version 3 are not supported here.".into());
        }
        let mut spec = self.0.clone();
        spec.name = workspace.spec().name.clone();
        spec.workspace = workspace;
        spec.virtual_cycle_ms = None;
        Self::validate(spec)
    }

    /// Derive a fresh validated simulation input; this never opens an owner or port.
    pub fn virtual_workspace(&self) -> Result<MotorWorkspaceDefinition, String> {
        let mut spec = self.0.workspace.spec().clone();
        spec.name = self.0.name.clone();
        if let Some(period_ms) = self.0.virtual_cycle_ms {
            spec.version = 3;
            spec.cyclic_command = Some(MotorWorkspaceCyclicCommand {
                name: "Controller target".into(),
                can_id: 0x100,
                extended: false,
                frame_form: "classic_data".into(),
                dlc: 3,
                period_ms,
                signal: MotorWorkspaceSignal {
                    name: "Target".into(),
                    start_bit: 0,
                    bit_length: 16,
                    byte_order: "little_endian".into(),
                    minimum: 0,
                    maximum: 1000,
                },
            });
        }
        MotorWorkspaceDefinition::validate(spec).map_err(|e| e.to_string())
    }
}
