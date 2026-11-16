//! Bounded Cansim-owned bench data. Direct nested parsing preserves duplicate keys.
use crate::{parse_motor_workspace_json, serialize_motor_panel_workspace_json};
use cansim_application::{
    BenchPlacement, CanChannelBinding, ServoNodeBehavior, ServoWorkbenchCanMode,
    ServoWorkbenchDefinition, ServoWorkbenchMessage, ServoWorkbenchNode, ServoWorkbenchSpec,
};
use cansim_core::{CanFdFlags, ErrorStateIndicator};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

pub const MAX_SERVO_WORKBENCH_BYTES: usize = 32_768;

/// Shared desktop/API authoring composition. Both documents remain inert data.
pub fn prepare_servo_workbench_json(
    bytes: &[u8],
    workspace: Option<&[u8]>,
) -> Result<ServoWorkbenchDefinition, String> {
    let bench = parse_servo_workbench_json(bytes)?;
    match workspace {
        Some(bytes) => bench.with_imported_workspace(parse_motor_workspace_json(bytes)?),
        None => Ok(bench),
    }
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    #[serde(
        default,
        deserialize_with = "present_mode",
        skip_serializing_if = "Option::is_none"
    )]
    can_mode: Option<String>,
    kind: String,
    name: String,
    network: String,
    controller: String,
    ecu: String,
    gateway: Option<Gateway>,
    virtual_cycle_ms: Option<u64>,
    #[serde(
        default,
        deserialize_with = "present_nodes",
        skip_serializing_if = "Option::is_none"
    )]
    nodes: Option<Vec<Node>>,
    placement: Vec<Placement>,
    workspace: Box<RawValue>,
}
// Absence identifies v1. An explicit null is invalid in either version.
fn present_nodes<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Vec<Node>>, D::Error> {
    Vec::<Node>::deserialize(d).map(Some)
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Node {
    id: String,
    name: String,
    #[serde(deserialize_with = "Option::deserialize")]
    message: Option<Message>,
    #[serde(
        default,
        deserialize_with = "present_behavior",
        skip_serializing_if = "Option::is_none"
    )]
    behavior: Option<Behavior>,
}
fn present_behavior<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Behavior>, D::Error> {
    Behavior::deserialize(d).map(Some)
}
#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Behavior {
    Monitor,
    OnDemand,
    Periodic { period_ms: u64 },
    Receive { trigger_can_id: u16 },
    ReceiveFd { trigger_can_id: u16 },
    AuthenticatedReceive { trigger_can_id: u16 },
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Message {
    can_id: u16,
    data: Vec<u8>,
    #[serde(
        default,
        deserialize_with = "present_fd",
        skip_serializing_if = "Option::is_none"
    )]
    fd: Option<FdFlags>,
}
fn present_mode<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}
fn present_fd<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<FdFlags>, D::Error> {
    FdFlags::deserialize(d).map(Some)
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct FdFlags {
    bit_rate_switch: bool,
    error_state_indicator: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Gateway {
    provider: String,
    endpoint: String,
    channel: u8,
    nominal_bitrate_bps: u32,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Placement {
    id: String,
    x: u8,
    y: u8,
}

pub fn parse_servo_workbench_json(bytes: &[u8]) -> Result<ServoWorkbenchDefinition, String> {
    if bytes.len() > MAX_SERVO_WORKBENCH_BYTES {
        return Err("bench exceeds 32768 bytes".into());
    }
    let d: Document = serde_json::from_slice(bytes).map_err(|e| format!("bench JSON: {e}"))?;
    if d.kind != "servo-workbench" {
        return Err("expected servo-workbench".into());
    }
    let can_mode = match (d.version, d.can_mode.as_deref()) {
        (1..=3, None) => ServoWorkbenchCanMode::Classic,
        (4, Some("classic")) => ServoWorkbenchCanMode::Classic,
        (4, Some("fd")) => ServoWorkbenchCanMode::Fd,
        _ => return Err("invalid can_mode for bench version".into()),
    };
    let nodes = match (d.version, d.nodes) {
        (1, None) => Vec::new(),
        (2..=4, Some(nodes)) => nodes
            .into_iter()
            .map(|node| {
                let behavior = match (d.version, node.behavior, node.message.is_some()) {
                    (2, None, true) => Ok(ServoNodeBehavior::OnDemand),
                    (2, None, false) => Ok(ServoNodeBehavior::Monitor),
                    (3 | 4, Some(Behavior::Monitor), _) => Ok(ServoNodeBehavior::Monitor),
                    (3 | 4, Some(Behavior::OnDemand), _) => Ok(ServoNodeBehavior::OnDemand),
                    (3 | 4, Some(Behavior::Periodic { period_ms }), _) => {
                        Ok(ServoNodeBehavior::Periodic { period_ms })
                    }
                    (3 | 4, Some(Behavior::Receive { trigger_can_id }), _) => {
                        Ok(ServoNodeBehavior::Receive { trigger_can_id })
                    }
                    (4, Some(Behavior::ReceiveFd { trigger_can_id }), _) => {
                        Ok(ServoNodeBehavior::ReceiveFd { trigger_can_id })
                    }
                    (3 | 4, Some(Behavior::AuthenticatedReceive { trigger_can_id }), _) => {
                        Ok(ServoNodeBehavior::AuthenticatedReceive { trigger_can_id })
                    }
                    _ => Err("invalid node behavior for bench version".to_string()),
                }?;
                Ok(ServoWorkbenchNode {
                    id: node.id,
                    name: node.name,
                    behavior,
                    message: node.message.map(|m| ServoWorkbenchMessage {
                        can_id: m.can_id,
                        data: m.data,
                        fd: m.fd.map(|f| {
                            CanFdFlags::new(
                                f.bit_rate_switch,
                                if f.error_state_indicator {
                                    ErrorStateIndicator::ErrorPassive
                                } else {
                                    ErrorStateIndicator::ErrorActive
                                },
                            )
                        }),
                    }),
                })
            })
            .collect::<Result<Vec<_>, String>>()?,
        (1, _) => return Err("version 1 bench cannot contain a nodes field".into()),
        (2..=4, _) => return Err("version 2 or 3 bench requires a nodes array".into()),
        _ => return Err("expected version 1, 2, 3 or 4 servo-workbench".into()),
    };
    let gateway = d
        .gateway
        .map(|g| {
            CanChannelBinding::new(
                &d.network,
                g.provider,
                g.endpoint,
                g.channel,
                g.nominal_bitrate_bps,
            )
            .map_err(|e| e.to_string())
        })
        .transpose()?;
    ServoWorkbenchDefinition::validate(ServoWorkbenchSpec {
        version: d.version,
        can_mode,
        nodes,
        name: d.name,
        network: d.network,
        controller: d.controller,
        ecu: d.ecu,
        gateway,
        virtual_cycle_ms: d.virtual_cycle_ms,
        placement: d
            .placement
            .into_iter()
            .map(|p| BenchPlacement {
                id: p.id,
                x: p.x,
                y: p.y,
            })
            .collect(),
        workspace: parse_motor_workspace_json(d.workspace.get().as_bytes())?,
    })
}

pub fn serialize_servo_workbench_json(bench: &ServoWorkbenchDefinition) -> Result<Vec<u8>, String> {
    let s = bench.spec();
    let workspace = String::from_utf8(serialize_motor_panel_workspace_json(&s.workspace)?)
        .map_err(|e| e.to_string())?;
    let d = Document {
        version: s.version,
        can_mode: (s.version == 4).then(|| {
            match s.can_mode {
                ServoWorkbenchCanMode::Classic => "classic",
                ServoWorkbenchCanMode::Fd => "fd",
            }
            .to_string()
        }),
        nodes: (s.version >= 2).then(|| {
            s.nodes
                .iter()
                .map(|n| Node {
                    id: n.id.clone(),
                    name: n.name.clone(),
                    behavior: (s.version >= 3).then_some(match n.behavior {
                        ServoNodeBehavior::Monitor => Behavior::Monitor,
                        ServoNodeBehavior::OnDemand => Behavior::OnDemand,
                        ServoNodeBehavior::Periodic { period_ms } => {
                            Behavior::Periodic { period_ms }
                        }
                        ServoNodeBehavior::Receive { trigger_can_id } => {
                            Behavior::Receive { trigger_can_id }
                        }
                        ServoNodeBehavior::ReceiveFd { trigger_can_id } => {
                            Behavior::ReceiveFd { trigger_can_id }
                        }
                        ServoNodeBehavior::AuthenticatedReceive { trigger_can_id } => {
                            Behavior::AuthenticatedReceive { trigger_can_id }
                        }
                    }),
                    message: n.message.as_ref().map(|m| Message {
                        can_id: m.can_id,
                        data: m.data.clone(),
                        fd: m.fd.map(|f| FdFlags {
                            bit_rate_switch: f.bit_rate_switch(),
                            error_state_indicator: f.error_state_indicator()
                                == ErrorStateIndicator::ErrorPassive,
                        }),
                    }),
                })
                .collect()
        }),
        kind: "servo-workbench".into(),
        name: s.name.clone(),
        network: s.network.clone(),
        controller: s.controller.clone(),
        ecu: s.ecu.clone(),
        virtual_cycle_ms: s.virtual_cycle_ms,
        gateway: s.gateway.as_ref().map(|g| Gateway {
            provider: g.provider_key().into(),
            endpoint: g.endpoint().into(),
            channel: g.channel(),
            nominal_bitrate_bps: g.nominal_bitrate_bps(),
        }),
        placement: s
            .placement
            .iter()
            .map(|p| Placement {
                id: p.id.clone(),
                x: p.x,
                y: p.y,
            })
            .collect(),
        workspace: RawValue::from_string(workspace).map_err(|e| e.to_string())?,
    };
    let bytes = serde_json::to_vec_pretty(&d).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_SERVO_WORKBENCH_BYTES {
        return Err("bench exceeds 32768 bytes".into());
    }
    Ok(bytes)
}

/// Explicit virtual projection for API clients using the existing workspace owner.
pub fn servo_workbench_virtual_json(bench: &ServoWorkbenchDefinition) -> Result<String, String> {
    let definition = bench.virtual_workspace()?;
    let mut value: serde_json::Value = serde_json::from_slice(
        &serialize_motor_panel_workspace_json(&bench.spec().workspace)?,
    )
    .map_err(|e| e.to_string())?;
    value["name"] = bench.spec().name.clone().into();
    if let Some(c) = definition.spec().cyclic_command.as_ref() {
        value["version"] = 3.into();
        value["cyclic_command"] = serde_json::json!({"name":c.name,"can_id":c.can_id,"extended":c.extended,
            "frame_form":c.frame_form,"dlc":c.dlc,"period_ms":c.period_ms,
            "signal":{"name":c.signal.name,"start_bit":c.signal.start_bit,"bit_length":c.signal.bit_length,
            "byte_order":c.signal.byte_order,"minimum":c.signal.minimum,"maximum":c.signal.maximum}});
    }
    let text = serde_json::to_string(&value).map_err(|e| e.to_string())?;
    // Do not return a projection that the ordinary strict owner input cannot consume.
    parse_motor_workspace_json(text.as_bytes())?;
    Ok(text)
}
