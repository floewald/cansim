//! Bounded, inert virtual-CAN topology data. Validation does not create a run
//! or grant a device, transmission or automation permission.
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualProjectSpec {
    pub version: u32,
    pub project_id: String,
    pub revision: u64,
    pub name: String,
    pub networks: Vec<CanProjectNetwork>,
    pub participants: Vec<CanProjectParticipant>,
    pub connections: Vec<CanProjectConnection>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanProjectNetwork {
    pub id: String,
    pub fd_enabled: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanProjectParticipant {
    pub id: String,
    pub ports: Vec<CanProjectPort>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanProjectPort {
    pub id: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanProjectConnection {
    pub participant_id: String,
    pub port_id: String,
    pub network_id: String,
}

/// A validated snapshot, not a session or an assertion that ECU behavior exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualProjectDefinition {
    spec: VirtualProjectSpec,
}

pub(super) fn valid_id(value: &str) -> bool {
    let mut bytes = value.bytes();
    value.len() <= 64
        && bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic())
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

impl VirtualProjectDefinition {
    /// Check references and bounds before any future runtime is constructed.
    pub fn validate(spec: VirtualProjectSpec) -> Result<Self, String> {
        if spec.version != 1 {
            return Err("project version: only version 1 is supported".into());
        }
        if !valid_id(&spec.project_id) || spec.revision == 0 {
            return Err("project identity: invalid ID or zero revision".into());
        }
        if spec.name.trim().is_empty()
            || spec.name.len() > 128
            || spec.name.chars().any(char::is_control)
        {
            return Err("project name: expected 1..128 non-control bytes".into());
        }
        if !(1..=16).contains(&spec.networks.len())
            || !(1..=32).contains(&spec.participants.len())
            || spec.connections.len() > 64
        {
            return Err(
                "project bounds: 1..16 networks, 1..32 participants, at most 64 connections".into(),
            );
        }
        let mut networks = BTreeSet::new();
        for network in &spec.networks {
            if !valid_id(&network.id) || !networks.insert(network.id.as_str()) {
                return Err("network ID: invalid or duplicate".into());
            }
        }
        let mut participants = BTreeSet::new();
        let mut ports = BTreeSet::new();
        for participant in &spec.participants {
            if !valid_id(&participant.id) || !participants.insert(participant.id.as_str()) {
                return Err("participant ID: invalid or duplicate".into());
            }
            if !(1..=4).contains(&participant.ports.len()) {
                return Err("participant ports: expected 1..4".into());
            }
            for port in &participant.ports {
                if !valid_id(&port.id) || !ports.insert((participant.id.as_str(), port.id.as_str()))
                {
                    return Err("port ID: invalid or duplicate within participant".into());
                }
            }
        }
        if ports.len() > 64 {
            return Err("project bounds: at most 64 ports".into());
        }
        let mut connected = BTreeSet::new();
        for connection in &spec.connections {
            let key = (
                connection.participant_id.as_str(),
                connection.port_id.as_str(),
            );
            if !ports.contains(&key) || !networks.contains(connection.network_id.as_str()) {
                return Err("connection: unknown port or network".into());
            }
            if !connected.insert(key) {
                return Err("connection: port is already connected".into());
            }
        }
        // V1 validates fully connected virtual CAN topologies; incomplete drafts
        // need a separate explicit validation state rather than silent fallback.
        if connected.len() != ports.len() {
            return Err("connection: every port must be connected".into());
        }
        Ok(Self { spec })
    }
    #[must_use]
    pub const fn spec(&self) -> &VirtualProjectSpec {
        &self.spec
    }
}
