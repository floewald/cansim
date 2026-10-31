//! A finite isolated composition probe, not a project runtime or hardware path.
use crate::VirtualProjectDefinition;
use cansim_core::{
    CanEndpointId, CanFdFlags, CanFrame, CanIdentifier, CanJournalPayload, ErrorStateIndicator,
    VirtualActorId, VirtualCanSession, VirtualDuration, VirtualTransmitResult,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectProbeObservation {
    pub sequence: u64,
    pub at_ns: u64,
    pub network_id: String,
    pub source_participant: String,
    pub source_port: String,
    pub frame: CanFrame,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectProbeDelivery {
    pub network_id: String,
    pub participant_id: String,
    pub port_id: String,
    pub received_frames: usize,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectProbeReport {
    pub project_id: String,
    pub project_revision: u64,
    pub observations: Vec<ProjectProbeObservation>,
    pub deliveries: Vec<ProjectProbeDelivery>,
    pub empty_networks: Vec<String>,
}
struct PortBinding {
    network_id: String,
    participant_id: String,
    port_id: String,
    endpoint: CanEndpointId,
    actor: VirtualActorId,
}

/// One frozen project and its private virtual session. It never attaches to the
/// desktop's current owner and cannot open an adapter, file or physical port.
pub struct VirtualProjectProbe {
    definition: VirtualProjectDefinition,
    session: VirtualCanSession,
    ports: Vec<PortBinding>,
}
impl VirtualProjectProbe {
    /// Snapshot the validated definition and register every configured CAN port.
    pub fn start(definition: &VirtualProjectDefinition) -> Result<Self, String> {
        let definition = definition.clone();
        let mut session = VirtualCanSession::new();
        for (index, _) in definition.spec().networks.iter().enumerate() {
            session
                .add_bus(CanEndpointId::new(index as u64 + 1))
                .map_err(|e| e.to_string())?;
        }
        let mut ports = Vec::new();
        for (index, connection) in definition.spec().connections.iter().enumerate() {
            let network = definition
                .spec()
                .networks
                .iter()
                .position(|network| network.id == connection.network_id)
                .ok_or("validated project lost a network")?;
            let endpoint = CanEndpointId::new(network as u64 + 1);
            // Actor IDs are per port, so one participant may have distinct CAN
            // interfaces without collapsing delivery identity or mailboxes.
            let actor = VirtualActorId::new(index as u64 + 1);
            session
                .register_receiver(endpoint, actor)
                .map_err(|e| e.to_string())?;
            ports.push(PortBinding {
                network_id: connection.network_id.clone(),
                participant_id: connection.participant_id.clone(),
                port_id: connection.port_id.clone(),
                endpoint,
                actor,
            });
        }
        Ok(Self {
            definition,
            session,
            ports,
        })
    }
    /// Emits the fixed, documented test frames only; no caller-provided sender
    /// or raw payload and no change to an existing session is permitted.
    pub fn run(mut self) -> Result<ProjectProbeReport, String> {
        let mut observations = Vec::new();
        let mut empty_networks = Vec::new();
        for network in &self.definition.spec().networks {
            let Some(source) = self.ports.iter().find(|port| port.network_id == network.id) else {
                empty_networks.push(network.id.clone());
                continue;
            };
            let mut frames = vec![
                CanFrame::classic_data(
                    CanIdentifier::standard(0x100).map_err(|e| e.to_string())?,
                    &[1, 2, 3],
                )
                .map_err(|e| e.to_string())?,
            ];
            if network.fd_enabled {
                frames.push(
                    CanFrame::fd_data(
                        CanIdentifier::standard(0x101).map_err(|e| e.to_string())?,
                        &[0x5a; 8],
                        CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
                    )
                    .map_err(|e| e.to_string())?,
                );
            }
            for frame in frames {
                self.session
                    .advance_by(VirtualDuration::from_nanos(1_000_000))
                    .map_err(|e| e.to_string())?;
                let before = self.session.journal().entries().len();
                let result = self
                    .session
                    .transmit(source.endpoint, source.actor, frame)
                    .map_err(|e| e.to_string())?;
                if !matches!(result, VirtualTransmitResult::Delivered(_)) {
                    return Err("configured virtual bus rejected probe frame".into());
                }
                let facts = &self.session.journal().entries()[before..];
                let mut observed = facts.iter().filter_map(|entry| match entry.payload() {
                    CanJournalPayload::FrameObserved(value) => Some((entry, value)),
                    _ => None,
                });
                let (entry, fact) = observed.next().ok_or("missing probe observation")?;
                if observed.next().is_some() || fact.endpoint() != source.endpoint {
                    return Err("invalid probe observation identity".into());
                }
                observations.push(ProjectProbeObservation {
                    sequence: entry.sequence().value(),
                    at_ns: entry.at().as_nanos(),
                    network_id: source.network_id.clone(),
                    source_participant: source.participant_id.clone(),
                    source_port: source.port_id.clone(),
                    frame: fact.frame().clone(),
                });
            }
        }
        let mut deliveries = Vec::new();
        for port in &self.ports {
            let received_frames = self
                .session
                .received_by(port.endpoint, port.actor)
                .map_err(|e| e.to_string())?
                .len();
            deliveries.push(ProjectProbeDelivery {
                network_id: port.network_id.clone(),
                participant_id: port.participant_id.clone(),
                port_id: port.port_id.clone(),
                received_frames,
            });
        }
        Ok(ProjectProbeReport {
            project_id: self.definition.spec().project_id.clone(),
            project_revision: self.definition.spec().revision,
            observations,
            deliveries,
            empty_networks,
        })
    }
}
