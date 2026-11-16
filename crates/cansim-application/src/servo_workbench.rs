//! Inert single-motor bench, panel and virtual rehearsal settings. No authority.
use std::collections::BTreeSet;

use crate::{
    CanChannelBinding, MotorWorkspaceCyclicCommand, MotorWorkspaceDefinition, MotorWorkspaceSignal,
};
use cansim_core::{CanFdFlags, CanFrame, CanIdentifier};
use cansim_motor_target_v1::{MOTOR_COMMAND_ID, MOTOR_HEARTBEAT_ID, MOTOR_STATUS_CLASSIC_ID};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchPlacement {
    pub id: String,
    pub x: u8,
    pub y: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServoWorkbenchCanMode {
    Classic,
    Fd,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServoWorkbenchMessage {
    pub can_id: u16,
    pub data: Vec<u8>,
    pub fd: Option<CanFdFlags>,
}
impl ServoWorkbenchMessage {
    pub(super) fn frame(&self) -> Result<CanFrame, String> {
        let id = CanIdentifier::standard(u32::from(self.can_id)).map_err(|e| e.to_string())?;
        match self.fd {
            Some(flags) => CanFrame::fd_data(id, &self.data, flags),
            None => CanFrame::classic_data(id, &self.data),
        }
        .map_err(|e| e.to_string())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServoNodeBehavior {
    Monitor,
    OnDemand,
    Periodic { period_ms: u64 },
    Receive { trigger_can_id: u16 },
    ReceiveFd { trigger_can_id: u16 },
    AuthenticatedReceive { trigger_can_id: u16 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServoWorkbenchNode {
    pub id: String,
    pub name: String,
    pub message: Option<ServoWorkbenchMessage>,
    pub behavior: ServoNodeBehavior,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServoWorkbenchSpec {
    pub version: u32,
    pub can_mode: ServoWorkbenchCanMode,
    pub name: String,
    pub network: String,
    pub controller: String,
    pub ecu: String,
    pub gateway: Option<CanChannelBinding>,
    /// Virtual rehearsal only. Physical execution uses explicitly selected targets.
    pub virtual_cycle_ms: Option<u64>,
    pub placement: Vec<BenchPlacement>,
    pub nodes: Vec<ServoWorkbenchNode>,
    pub workspace: MotorWorkspaceDefinition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServoWorkbenchDefinition(ServoWorkbenchSpec);

fn validate_label(field: &str, label: &str, limit: usize) -> Result<(), String> {
    if label.is_empty()
        || label.trim() != label
        || label.len() > limit
        || label.chars().any(char::is_control)
    {
        return Err(format!(
            "bench {field}: use 1..{limit} bytes without surrounding whitespace or control characters"
        ));
    }
    Ok(())
}

fn validate_nodes_and_placement(spec: &ServoWorkbenchSpec) -> Result<(), String> {
    match spec.version {
        1 if !spec.nodes.is_empty() => {
            return Err("version 1 bench cannot contain additional nodes".into());
        }
        1..=4 => (),
        _ => return Err("expected version 1, 2, 3 or 4 servo-workbench".into()),
    }
    if spec.version < 4 && spec.can_mode != ServoWorkbenchCanMode::Classic {
        return Err("legacy bench requires Classic mode".into());
    }
    if spec.version == 4 && (spec.gateway.is_some() || spec.virtual_cycle_ms.is_some()) {
        return Err("version 4 is virtual configured nodes only".into());
    }
    if spec.nodes.len() > 8 {
        return Err("bench supports up to eight additional nodes".into());
    }
    let mut remaining = BTreeSet::from(["controller", "gateway", "ecu"]);
    let mut message_ids = BTreeSet::from([
        MOTOR_COMMAND_ID,
        MOTOR_STATUS_CLASSIC_ID,
        MOTOR_HEARTBEAT_ID,
    ]);
    for node in &spec.nodes {
        if !crate::virtual_project::valid_id(&node.id) || !remaining.insert(&node.id) {
            return Err(format!(
                "bench node ID {:?} is invalid, reserved or duplicated",
                node.id
            ));
        }
        validate_label("node name", &node.name, 120)?;
        match (&node.behavior, &node.message) {
            (ServoNodeBehavior::Monitor, None) | (ServoNodeBehavior::OnDemand, Some(_)) => (),
            (
                ServoNodeBehavior::Periodic {
                    period_ms: 1..=60_000,
                },
                Some(_),
            ) => (),
            (
                ServoNodeBehavior::Receive {
                    trigger_can_id: 0..=0x7ff,
                },
                Some(_),
            ) => (),
            (
                ServoNodeBehavior::ReceiveFd {
                    trigger_can_id: 0..=0x7ff,
                },
                Some(_),
            ) if spec.version == 4 && spec.can_mode == ServoWorkbenchCanMode::Fd => (),
            (
                ServoNodeBehavior::AuthenticatedReceive {
                    trigger_can_id: 0x301,
                },
                Some(_),
            ) => (),
            _ => {
                return Err(format!(
                    "bench node {} has invalid behavior/message",
                    node.id
                ));
            }
        }
        if spec.version < 3
            && !matches!(
                node.behavior,
                ServoNodeBehavior::Monitor | ServoNodeBehavior::OnDemand
            )
        {
            return Err("legacy bench cannot specify timed or triggered behavior".into());
        }
        if let Some(message) = &node.message {
            if message.fd.is_some()
                && (spec.version != 4
                    || spec.can_mode != ServoWorkbenchCanMode::Fd
                    || matches!(
                        node.behavior,
                        ServoNodeBehavior::AuthenticatedReceive { .. }
                    ))
            {
                return Err(
                    "FD message requires version 4 FD mode and cannot be an authenticated reply"
                        .into(),
                );
            }
            message
                .frame()
                .map_err(|e| format!("bench node {} message: {e}", node.id))?;
            if !message_ids.insert(u32::from(message.can_id)) {
                return Err(format!(
                    "bench node {} CAN ID {:#x} is reserved or duplicated",
                    node.id, message.can_id
                ));
            }
        }
    }
    // Removing each expected ID rejects both duplicate and missing tile placements.
    for position in &spec.placement {
        if !remaining.remove(position.id.as_str()) || position.x > 100 || position.y > 100 {
            return Err(format!(
                "invalid or duplicate bench placement for {:?}; use coordinates 0..100",
                position.id
            ));
        }
    }
    if !remaining.is_empty() {
        return Err(format!("missing bench placement for {remaining:?}"));
    }
    Ok(())
}

impl ServoWorkbenchDefinition {
    pub fn validate(spec: ServoWorkbenchSpec) -> Result<Self, String> {
        for (field, value, limit) in [
            ("name", &spec.name, 120),
            ("network", &spec.network, 64),
            ("controller", &spec.controller, 120),
            ("ecu", &spec.ecu, 120),
        ] {
            validate_label(field, value, limit)?;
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
        validate_nodes_and_placement(&spec)?;
        let result = Self(spec);
        result.motor_workspace()?;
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

    /// Derive the motor fixture input. Additional nodes run under the configured measurement profile.
    /// This never opens an owner or port.
    pub fn virtual_workspace(&self) -> Result<MotorWorkspaceDefinition, String> {
        if self.0.version == 4 {
            return Err("version 4 requires the configured-node measurement".into());
        }
        self.motor_workspace()
    }

    fn motor_workspace(&self) -> Result<MotorWorkspaceDefinition, String> {
        let mut spec = self.0.workspace.spec().clone();
        spec.name = self.0.name.clone();
        if let Some(period_ms) = self.0.virtual_cycle_ms {
            spec.version = 3;
            spec.cyclic_command = Some(MotorWorkspaceCyclicCommand {
                name: "Controller target".into(),
                can_id: MOTOR_COMMAND_ID,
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
