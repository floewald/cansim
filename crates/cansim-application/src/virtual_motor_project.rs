//! Finite virtual-only composition of explicitly bound target-motor fixtures.
use std::collections::BTreeSet;

use cansim_core::{
    CanEndpointId, CanFrame, CanJournalPayload, CanObservationProvenance, VirtualActorId,
    VirtualCanSession, VirtualInstant, VirtualScheduleStep, VirtualTransmitResult,
};
use cansim_motor_target_v1::{
    MotorTargetScenarioError, TargetCommand, encode_motor_command, scenario::MotorTargetBehavior,
};

use crate::{
    CanProjectConnection, CanProjectNetwork, CanProjectParticipant, CanProjectPort,
    ProjectProbeObservation, VirtualProjectDefinition, VirtualProjectSpec,
};

/// A target fixture is bound to two different CAN ports on one network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorProjectBinding {
    pub controller_participant: String,
    pub controller_port: String,
    pub motor_participant: String,
    pub motor_port: String,
    pub target_ticks: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectMotorResult {
    pub network_id: String,
    pub motor_participant: String,
    pub position_ticks: u16,
}

/// Immutable full input snapshot and original virtual observations of one finite run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualMotorProjectReport {
    pub profile: &'static str,
    pub status_period_ms: u64,
    pub project: VirtualProjectSpec,
    pub bindings: Vec<MotorProjectBinding>,
    pub at_ns: u64,
    pub motors: Vec<ProjectMotorResult>,
    pub observations: Vec<ProjectProbeObservation>,
}

struct Port {
    network_id: String,
    participant_id: String,
    port_id: String,
    endpoint: CanEndpointId,
    actor: VirtualActorId,
}
struct Motor {
    network_id: String,
    motor_participant: String,
    controller_endpoint: CanEndpointId,
    controller_actor: VirtualActorId,
    behavior: MotorTargetBehavior,
    command: TargetCommand,
}

// One pure binding check serves inert preview and actual runtime admission.
fn resolve_bindings(
    project: &VirtualProjectDefinition,
    bindings: &[MotorProjectBinding],
) -> Result<Vec<(usize, usize, TargetCommand)>, String> {
    if !(1..=8).contains(&bindings.len()) {
        return Err("motor bindings: expected 1..8".into());
    }
    let mut used_ports = BTreeSet::new();
    let mut used_networks = BTreeSet::new();
    let mut resolved = Vec::new();
    for binding in bindings {
        let find = |participant: &str, port: &str| {
            project
                .spec()
                .connections
                .iter()
                .position(|c| c.participant_id == participant && c.port_id == port)
                .ok_or_else(|| "motor binding: unknown port".to_string())
        };
        let controller = find(&binding.controller_participant, &binding.controller_port)?;
        let motor = find(&binding.motor_participant, &binding.motor_port)?;
        let controller_connection = &project.spec().connections[controller];
        let motor_connection = &project.spec().connections[motor];
        if controller == motor || controller_connection.network_id != motor_connection.network_id {
            return Err(
                "motor binding: distinct controller and motor ports must share a network".into(),
            );
        }
        if !used_ports.insert(controller)
            || !used_ports.insert(motor)
            || !used_networks.insert(motor_connection.network_id.clone())
        {
            return Err("motor binding: ports and fixture networks must be unique".into());
        }
        let command = TargetCommand::move_to(binding.target_ticks).map_err(|e| e.to_string())?;
        resolved.push((controller, motor, command));
    }
    Ok(resolved)
}

/// Validated, inert motor behavior bindings over a virtual CAN topology.
/// Validation does not construct a session, transmit frames, or open devices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualMotorProjectDefinition {
    project: VirtualProjectDefinition,
    bindings: Vec<MotorProjectBinding>,
}

impl VirtualMotorProjectDefinition {
    /// Check all behavior bindings before creating any simulation session.
    pub fn validate(
        project: VirtualProjectDefinition,
        bindings: Vec<MotorProjectBinding>,
    ) -> Result<Self, String> {
        resolve_bindings(&project, &bindings)?;
        Ok(Self { project, bindings })
    }

    /// Returns the frozen, validated virtual topology.
    #[must_use]
    pub const fn project(&self) -> &VirtualProjectDefinition {
        &self.project
    }

    /// Returns the frozen motor fixture bindings and targets.
    #[must_use]
    pub fn bindings(&self) -> &[MotorProjectBinding] {
        &self.bindings
    }

    /// Start a fresh isolated finite run; this does not affect another owner.
    pub fn start(&self) -> Result<VirtualMotorProjectRun, String> {
        VirtualMotorProjectRun::start(&self.project, &self.bindings)
    }
}

/// Frozen setup and private session; it never attaches to the desktop owner.
pub struct VirtualMotorProjectRun {
    project: VirtualProjectDefinition,
    bindings: Vec<MotorProjectBinding>,
    session: VirtualCanSession,
    ports: Vec<Port>,
    motors: Vec<Motor>,
}

impl VirtualMotorProjectRun {
    /// Validate the entire behavior composition before creating any session.
    pub fn start(
        project: &VirtualProjectDefinition,
        bindings: &[MotorProjectBinding],
    ) -> Result<Self, String> {
        let resolved = resolve_bindings(project, bindings)?;
        let mut session = VirtualCanSession::new();
        for (index, _) in project.spec().networks.iter().enumerate() {
            session
                .add_bus(CanEndpointId::new(index as u64 + 1))
                .map_err(|e| e.to_string())?;
        }
        let mut ports = Vec::new();
        for (index, connection) in project.spec().connections.iter().enumerate() {
            let network = project
                .spec()
                .networks
                .iter()
                .position(|n| n.id == connection.network_id)
                .ok_or("validated project lost a network")?;
            let endpoint = CanEndpointId::new(network as u64 + 1);
            let actor = VirtualActorId::new(index as u64 + 1);
            session
                .register_receiver(endpoint, actor)
                .map_err(|e| e.to_string())?;
            ports.push(Port {
                network_id: connection.network_id.clone(),
                participant_id: connection.participant_id.clone(),
                port_id: connection.port_id.clone(),
                endpoint,
                actor,
            });
        }
        let mut motors = Vec::new();
        for (controller, motor, command) in resolved {
            let motor_port = &ports[motor];
            let behavior = MotorTargetBehavior::attach(
                &mut session,
                motor_port.endpoint,
                motor_port.actor,
                100,
            )
            .map_err(|e| e.to_string())?;
            motors.push(Motor {
                network_id: motor_port.network_id.clone(),
                motor_participant: motor_port.participant_id.clone(),
                controller_endpoint: ports[controller].endpoint,
                controller_actor: ports[controller].actor,
                behavior,
                command,
            });
        }
        Ok(Self {
            project: project.clone(),
            bindings: bindings.to_vec(),
            session,
            ports,
            motors,
        })
    }

    /// Transmit once per controller, then process exactly 100 ms of shared virtual time.
    pub fn run(mut self) -> Result<VirtualMotorProjectReport, String> {
        for motor in &mut self.motors {
            let result = self
                .session
                .transmit(
                    motor.controller_endpoint,
                    motor.controller_actor,
                    encode_motor_command(motor.command),
                )
                .map_err(|e| e.to_string())?;
            if !matches!(result, VirtualTransmitResult::Delivered(_)) {
                return Err("virtual command was rejected".into());
            }
            motor
                .behavior
                .notify_delivery(&mut self.session)
                .map_err(|e| e.to_string())?;
        }
        let mut emit = |session: &mut VirtualCanSession,
                        endpoint: CanEndpointId,
                        actor: VirtualActorId,
                        frame: CanFrame|
         -> Result<VirtualTransmitResult, MotorTargetScenarioError> {
            Ok(session.transmit(endpoint, actor, frame)?)
        };
        loop {
            match self
                .session
                .advance_to_next_due(VirtualInstant::from_nanos(100_000_000))
                .map_err(|e| e.to_string())?
            {
                VirtualScheduleStep::ReachedTarget => break,
                VirtualScheduleStep::Due(work) => {
                    let motor = self
                        .motors
                        .iter_mut()
                        .find(|motor| motor.behavior.owns_schedule(work.id()))
                        .ok_or("unknown motor wake-up")?;
                    motor
                        .behavior
                        .dispatch_due_work_with(work.id(), &mut self.session, &mut emit)
                        .map_err(|e| e.to_string())?;
                }
            }
        }
        let mut observations = Vec::new();
        for entry in self.session.journal().entries() {
            let CanJournalPayload::FrameObserved(fact) = entry.payload() else {
                continue;
            };
            let CanObservationProvenance::VirtualActor(actor) = fact.provenance() else {
                return Err("unexpected observation source".into());
            };
            let source = self
                .ports
                .iter()
                .find(|p| p.endpoint == fact.endpoint() && p.actor == actor)
                .ok_or("unknown observation source")?;
            observations.push(ProjectProbeObservation {
                sequence: entry.sequence().value(),
                at_ns: entry.at().as_nanos(),
                network_id: source.network_id.clone(),
                source_participant: source.participant_id.clone(),
                source_port: source.port_id.clone(),
                frame: fact.frame().clone(),
            });
        }
        let motors = self
            .motors
            .iter()
            .map(|motor| ProjectMotorResult {
                network_id: motor.network_id.clone(),
                motor_participant: motor.motor_participant.clone(),
                position_ticks: motor.behavior.motor_state().position_ticks(),
            })
            .collect();
        Ok(VirtualMotorProjectReport {
            profile: "motor-target-v1",
            status_period_ms: 100,
            project: self.project.spec().clone(),
            bindings: self.bindings,
            at_ns: self.session.now().as_nanos(),
            motors,
            observations,
        })
    }
}

/// Bundled topology for the explicit desktop/API demonstration.
pub fn bundled_two_motor_project(
    target_a: u16,
    target_b: u16,
) -> Result<VirtualMotorProjectRun, String> {
    let names = [
        "controller_a",
        "motor_a",
        "monitor_a",
        "controller_b",
        "motor_b",
    ];
    let project = VirtualProjectDefinition::validate(VirtualProjectSpec {
        version: 1,
        project_id: "two_motor_demo".into(),
        revision: 1,
        name: "Two virtual motor networks".into(),
        networks: ["can_a", "can_b"]
            .into_iter()
            .map(|id| CanProjectNetwork {
                id: id.into(),
                fd_enabled: false,
            })
            .collect(),
        participants: names
            .iter()
            .map(|id| CanProjectParticipant {
                id: (*id).into(),
                ports: vec![CanProjectPort { id: "can".into() }],
            })
            .collect(),
        connections: names
            .iter()
            .enumerate()
            .map(|(index, id)| CanProjectConnection {
                participant_id: (*id).into(),
                port_id: "can".into(),
                network_id: if index < 3 { "can_a" } else { "can_b" }.into(),
            })
            .collect(),
    })?;
    let bindings = [
        MotorProjectBinding {
            controller_participant: "controller_a".into(),
            controller_port: "can".into(),
            motor_participant: "motor_a".into(),
            motor_port: "can".into(),
            target_ticks: target_a,
        },
        MotorProjectBinding {
            controller_participant: "controller_b".into(),
            controller_port: "can".into(),
            motor_participant: "motor_b".into(),
            motor_port: "can".into(),
            target_ticks: target_b,
        },
    ];
    VirtualMotorProjectRun::start(&project, &bindings)
}
