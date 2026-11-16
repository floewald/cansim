//! A finite isolated composition probe, not a project runtime or hardware path.
use crate::{ServoWorkbenchDefinition, VirtualProjectDefinition};
use cansim_core::{
    CanEndpointId, CanFdFlags, CanFrame, CanIdentifier, CanJournalPayload,
    CanObservationProvenance, ErrorStateIndicator, VirtualActorId, VirtualCanSession,
    VirtualDuration, VirtualTransmitResult,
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServoWorkbenchNetworkReport {
    pub network_id: String,
    pub network_name: String,
    pub observations: Vec<ProjectProbeObservation>,
    pub deliveries: Vec<ProjectProbeDelivery>,
}

struct PortBinding {
    network_id: String,
    participant_id: String,
    port_id: String,
    endpoint: CanEndpointId,
    actor: VirtualActorId,
}

/// Bounded probe policies choose their own frames; source identity and delivery
/// always come from the same registered ports and original session journal.
#[derive(Default)]
struct ProbeSession {
    session: VirtualCanSession,
    ports: Vec<PortBinding>,
    observations: Vec<ProjectProbeObservation>,
}
impl ProbeSession {
    fn register(
        &mut self,
        endpoint: CanEndpointId,
        network_id: &str,
        participant_id: &str,
        port_id: &str,
    ) -> Result<(), String> {
        // Distinct ports of one participant have distinct actor IDs and mailboxes.
        let actor = VirtualActorId::new(self.ports.len() as u64 + 1);
        self.session
            .register_receiver(endpoint, actor)
            .map_err(|e| e.to_string())?;
        self.ports.push(PortBinding {
            network_id: network_id.into(),
            participant_id: participant_id.into(),
            port_id: port_id.into(),
            endpoint,
            actor,
        });
        Ok(())
    }

    fn emit(&mut self, port_index: usize, frame: CanFrame) -> Result<(), String> {
        let source = &self.ports[port_index];
        self.session
            .advance_by(VirtualDuration::from_nanos(1_000_000))
            .map_err(|e| e.to_string())?;
        let before = self.session.journal().entries().len();
        let result = self
            .session
            .transmit(source.endpoint, source.actor, frame)
            .map_err(|e| e.to_string())?;
        let VirtualTransmitResult::Delivered(tx_id) = result else {
            return Err("configured virtual bus rejected probe frame".into());
        };
        let facts = &self.session.journal().entries()[before..];
        let mut observed = facts.iter().filter_map(|entry| match entry.payload() {
            CanJournalPayload::FrameObserved(value) => Some((entry, value)),
            _ => None,
        });
        let (entry, fact) = observed.next().ok_or("missing probe observation")?;
        if observed.next().is_some()
            || fact.endpoint() != source.endpoint
            || fact.provenance() != CanObservationProvenance::VirtualActor(source.actor)
            || fact.caused_by_tx() != Some(tx_id)
        {
            return Err("invalid probe observation identity".into());
        }
        self.observations.push(ProjectProbeObservation {
            sequence: entry.sequence().value(),
            at_ns: entry.at().as_nanos(),
            network_id: source.network_id.clone(),
            source_participant: source.participant_id.clone(),
            source_port: source.port_id.clone(),
            frame: fact.frame().clone(),
        });
        Ok(())
    }

    fn deliveries(&self) -> Result<Vec<ProjectProbeDelivery>, String> {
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
        Ok(deliveries)
    }
}

/// One frozen project and its private virtual session. It never attaches to the
/// desktop's current owner and cannot open an adapter, file or physical port.
pub struct VirtualProjectProbe {
    definition: VirtualProjectDefinition,
    probe: ProbeSession,
}
impl VirtualProjectProbe {
    /// Snapshot the validated definition and register every configured CAN port.
    pub fn start(definition: &VirtualProjectDefinition) -> Result<Self, String> {
        let definition = definition.clone();
        let mut probe = ProbeSession::default();
        for (index, _) in definition.spec().networks.iter().enumerate() {
            probe
                .session
                .add_bus(CanEndpointId::new(index as u64 + 1))
                .map_err(|e| e.to_string())?;
        }
        for connection in &definition.spec().connections {
            let network = definition
                .spec()
                .networks
                .iter()
                .position(|network| network.id == connection.network_id)
                .ok_or("validated project lost a network")?;
            probe.register(
                CanEndpointId::new(network as u64 + 1),
                &connection.network_id,
                &connection.participant_id,
                &connection.port_id,
            )?;
        }
        Ok(Self { definition, probe })
    }

    /// Emits the fixed, documented test frames only; no caller-provided sender
    /// or raw payload and no change to an existing session is permitted.
    pub fn run(mut self) -> Result<ProjectProbeReport, String> {
        let mut empty_networks = Vec::new();
        for network in &self.definition.spec().networks {
            let Some(source) = self
                .probe
                .ports
                .iter()
                .position(|port| port.network_id == network.id)
            else {
                empty_networks.push(network.id.clone());
                continue;
            };
            let classic = CanFrame::classic_data(
                CanIdentifier::standard(0x100).map_err(|e| e.to_string())?,
                &[1, 2, 3],
            )
            .map_err(|e| e.to_string())?;
            self.probe.emit(source, classic)?;
            if network.fd_enabled {
                let fd = CanFrame::fd_data(
                    CanIdentifier::standard(0x101).map_err(|e| e.to_string())?,
                    &[0x5a; 8],
                    CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
                )
                .map_err(|e| e.to_string())?;
                self.probe.emit(source, fd)?;
            }
        }
        Ok(ProjectProbeReport {
            project_id: self.definition.spec().project_id.clone(),
            project_revision: self.definition.spec().revision,
            deliveries: self.probe.deliveries()?,
            observations: self.probe.observations,
            empty_networks,
        })
    }
}

impl ServoWorkbenchDefinition {
    /// Exchange only configured one-shot messages on a fresh logical bus. The
    /// panel, periodic servo fixture and physical gateway never execute here.
    pub fn check_network(&self) -> Result<ServoWorkbenchNetworkReport, String> {
        if self.spec().version == 4 {
            return Err("version 4 requires the configured-node measurement".into());
        }
        const NETWORK_ID: &str = "bench-can";
        let spec = self.spec();
        if spec.version >= 3 {
            return Err(
                "Use a configured measurement to execute this bench's node behaviors.".into(),
            );
        }
        let endpoint = CanEndpointId::new(1);
        let mut probe = ProbeSession::default();
        probe.session.add_bus(endpoint).map_err(|e| e.to_string())?;
        // A bench has exactly one bus; its editable label is never used as an ID.
        for id in ["controller", "ecu"]
            .into_iter()
            .chain(spec.nodes.iter().map(|n| n.id.as_str()))
        {
            probe.register(endpoint, NETWORK_ID, id, "can")?;
        }
        for node in &spec.nodes {
            if let Some(message) = &node.message {
                let source = probe
                    .ports
                    .iter()
                    .position(|port| port.participant_id == node.id)
                    .ok_or("validated bench lost a node CAN port")?;
                probe.emit(source, message.frame()?)?;
            }
        }
        Ok(ServoWorkbenchNetworkReport {
            network_id: NETWORK_ID.into(),
            network_name: spec.network.clone(),
            deliveries: probe.deliveries()?,
            observations: probe.observations,
        })
    }
}
