//! Strict inert document adapter for the first virtual project topology.
use cansim_application::{
    CanProjectConnection, CanProjectNetwork, CanProjectParticipant, CanProjectPort,
    VirtualProjectDefinition, VirtualProjectSpec,
};
use serde::{Deserialize, Serialize};

const MAX_PROJECT_BYTES: usize = 49_152;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u32,
    project_id: String,
    revision: String,
    name: String,
    mode: VirtualMode,
    networks: Vec<Network>,
    participants: Vec<Participant>,
    connections: Vec<Connection>,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum VirtualMode {
    Virtual,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum CanProtocol {
    Can,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Network {
    id: String,
    protocol: CanProtocol,
    fd_enabled: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Participant {
    id: String,
    ports: Vec<Port>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Port {
    id: String,
    protocol: CanProtocol,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Connection {
    participant_id: String,
    port_id: String,
    network_id: String,
}

/// Parse strict v1 data and apply the same application validation as every client.
pub fn parse_virtual_project_json(bytes: &[u8]) -> Result<VirtualProjectDefinition, String> {
    if bytes.len() > MAX_PROJECT_BYTES {
        return Err("project document exceeds 49152 bytes".into());
    }
    let document: Document =
        serde_json::from_slice(bytes).map_err(|e| format!("project JSON: {e}"))?;
    if document.revision.is_empty()
        || document.revision.len() > 20
        || document.revision.starts_with('0')
        || !document.revision.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err("project revision: expected a positive canonical decimal string".into());
    }
    let revision = document
        .revision
        .parse::<u64>()
        .map_err(|_| "project revision: outside u64 range")?;
    VirtualProjectDefinition::validate(VirtualProjectSpec {
        version: document.version,
        project_id: document.project_id,
        revision,
        name: document.name,
        networks: document
            .networks
            .into_iter()
            .map(|n| CanProjectNetwork {
                id: n.id,
                fd_enabled: n.fd_enabled,
            })
            .collect(),
        participants: document
            .participants
            .into_iter()
            .map(|p| CanProjectParticipant {
                id: p.id,
                ports: p
                    .ports
                    .into_iter()
                    .map(|port| CanProjectPort { id: port.id })
                    .collect(),
            })
            .collect(),
        connections: document
            .connections
            .into_iter()
            .map(|c| CanProjectConnection {
                participant_id: c.participant_id,
                port_id: c.port_id,
                network_id: c.network_id,
            })
            .collect(),
    })
}

/// Encode only validated application data; writing a file remains the caller's choice.
pub fn serialize_virtual_project_json(
    project: &VirtualProjectDefinition,
) -> Result<Vec<u8>, String> {
    let spec = project.spec();
    let document = Document {
        version: spec.version,
        project_id: spec.project_id.clone(),
        revision: spec.revision.to_string(),
        name: spec.name.clone(),
        mode: VirtualMode::Virtual,
        networks: spec
            .networks
            .iter()
            .map(|n| Network {
                id: n.id.clone(),
                protocol: CanProtocol::Can,
                fd_enabled: n.fd_enabled,
            })
            .collect(),
        participants: spec
            .participants
            .iter()
            .map(|p| Participant {
                id: p.id.clone(),
                ports: p
                    .ports
                    .iter()
                    .map(|port| Port {
                        id: port.id.clone(),
                        protocol: CanProtocol::Can,
                    })
                    .collect(),
            })
            .collect(),
        connections: spec
            .connections
            .iter()
            .map(|c| Connection {
                participant_id: c.participant_id.clone(),
                port_id: c.port_id.clone(),
                network_id: c.network_id.clone(),
            })
            .collect(),
    };
    let bytes = serde_json::to_vec_pretty(&document).map_err(|e| format!("project JSON: {e}"))?;
    if bytes.len() > MAX_PROJECT_BYTES {
        return Err("project document exceeds 49152 bytes".into());
    }
    Ok(bytes)
}
