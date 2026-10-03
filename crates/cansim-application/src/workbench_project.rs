//! Read-side description of the fixed, completed virtual `motor-v1` project.
//!
//! Composition identities come from the fixture, not inferred CAN observations.
//! This bounded view is neither a persisted project manifest nor a registry of
//! devices, and reading it grants no simulation or physical-adapter action.

use cansim_core::{CanEndpointId, CanFrameForm, VirtualActorId, VirtualInstant};
use cansim_motor_v1::{MOTOR_V1_CONTROLLER_ACTOR, MOTOR_V1_ENDPOINT, MOTOR_V1_MOTOR_ACTOR};

use crate::motor_dbc_trace::{embedded_motor_v1_definition, motor_v1_signal_catalog};
use crate::{
    MOTOR_V1_COMMAND_DBC_REVISION, MotorDbcSignalCatalogEntry, MotorDbcTraceError,
    MotorDemoMotorState, MotorDemoPreset, MotorDemoSession,
};

/// Bus selection identity in this fixed composition, not a hardware bus token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkbenchBusId(CanEndpointId);

impl WorkbenchBusId {
    /// Wraps a fixture endpoint for a typed lookup; construction does not select it.
    #[must_use]
    pub const fn new(endpoint: CanEndpointId) -> Self {
        Self(endpoint)
    }

    /// Returns the virtual fixture's endpoint identity.
    #[must_use]
    pub const fn endpoint(self) -> CanEndpointId {
        self.0
    }
}

/// Node selection identity in this fixed composition, not a global session ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkbenchNodeId(VirtualActorId);

impl WorkbenchNodeId {
    /// Wraps an actor for a typed lookup without inventing a topology node.
    #[must_use]
    pub const fn new(actor: VirtualActorId) -> Self {
        Self(actor)
    }

    /// Returns the actor used in the fixture's raw observation provenance.
    #[must_use]
    pub const fn actor(self) -> VirtualActorId {
        self.0
    }
}

/// Definition selection identity, separate from bus/node identities and CAN IDs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorkbenchDefinitionId(String);

impl WorkbenchDefinitionId {
    /// Creates a lookup key; an unknown revision never selects the built-in DBC.
    #[must_use]
    pub fn new(revision: impl Into<String>) -> Self {
        Self(revision.into())
    }

    /// Returns the exact embedded definition revision token.
    #[must_use]
    pub fn revision(&self) -> &str {
        &self.0
    }
}

/// Transport meaning of this project's one bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkbenchBusKind {
    /// Deterministic logical delivery, without arbitration or wire timing.
    VirtualLogicalCan,
}

/// Fixture-owned virtual participant role, not a live physical connection state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkbenchNodeKind {
    /// The virtual actor that supplied the selected preset's commands.
    VirtualController,
    /// The deterministic motor ECU/plant that published FD status.
    SimulatedEcu,
}

/// State of the application-owned completed demonstration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualWorkbenchSessionState {
    /// All work through the named preset's end time has completed.
    PresetCompleted,
}

/// The fixed virtual bus and the frame forms its fixture exercises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkbenchBus {
    id: WorkbenchBusId,
}

impl WorkbenchBus {
    #[must_use]
    pub const fn id(&self) -> WorkbenchBusId {
        self.id
    }

    #[must_use]
    pub const fn kind(&self) -> WorkbenchBusKind {
        WorkbenchBusKind::VirtualLogicalCan
    }

    /// Describes this fixture's traffic, not the core bus's total capabilities.
    #[must_use]
    pub const fn exercised_frame_forms(&self) -> &[CanFrameForm] {
        &[CanFrameForm::ClassicData, CanFrameForm::FdData]
    }

    /// Logical transport has no configured/measured physical bitrate. Borrowing
    /// the ESP bench's 500 kbit/s would falsely claim wire timing for this fixture.
    #[must_use]
    pub const fn nominal_bitrate_bps(&self) -> Option<u32> {
        None
    }
}

/// One actor attached by fixture composition, rather than guessed from traffic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkbenchNode {
    id: WorkbenchNodeId,
    bus_id: WorkbenchBusId,
    kind: WorkbenchNodeKind,
}

impl WorkbenchNode {
    #[must_use]
    pub const fn id(&self) -> WorkbenchNodeId {
        self.id
    }

    #[must_use]
    pub const fn bus_id(&self) -> WorkbenchBusId {
        self.bus_id
    }

    #[must_use]
    pub const fn kind(&self) -> WorkbenchNodeKind {
        self.kind
    }
}

/// The actual embedded command-only DBC and its selectable imported signals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkbenchDefinition {
    id: WorkbenchDefinitionId,
    bus_id: WorkbenchBusId,
    signal_catalog: Vec<MotorDbcSignalCatalogEntry>,
}

impl WorkbenchDefinition {
    #[must_use]
    pub const fn id(&self) -> &WorkbenchDefinitionId {
        &self.id
    }

    #[must_use]
    pub const fn bus_id(&self) -> WorkbenchBusId {
        self.bus_id
    }

    /// The locked DBC decoder supports standard Classic data only. FD motor
    /// status remains raw/fixture-decoded evidence; it has no DBC position signal.
    #[must_use]
    pub const fn supported_frame_forms(&self) -> &[CanFrameForm] {
        &[CanFrameForm::ClassicData]
    }

    /// Imported declaration order, shared with the existing DBC trace projection.
    #[must_use]
    pub fn signal_catalog(&self) -> &[MotorDbcSignalCatalogEntry] {
        &self.signal_catalog
    }
}

/// Immutable, bounded snapshot of one completed fixed virtual project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualWorkbenchProjectSnapshot {
    preset: MotorDemoPreset,
    virtual_time: VirtualInstant,
    final_motor_state: MotorDemoMotorState,
    buses: [WorkbenchBus; 1],
    nodes: [WorkbenchNode; 2],
    definitions: [WorkbenchDefinition; 1],
}

impl VirtualWorkbenchProjectSnapshot {
    /// This is the virtual FD-status fixture, not the ESP motor-target-v1 ECU.
    #[must_use]
    pub const fn fixture_name(&self) -> &'static str {
        "motor-v1"
    }

    #[must_use]
    pub const fn preset(&self) -> MotorDemoPreset {
        self.preset
    }

    #[must_use]
    pub const fn session_state(&self) -> VirtualWorkbenchSessionState {
        VirtualWorkbenchSessionState::PresetCompleted
    }

    /// Actual shared virtual clock at the completed preset, never wall time.
    #[must_use]
    pub const fn virtual_time(&self) -> VirtualInstant {
        self.virtual_time
    }

    #[must_use]
    pub const fn final_motor_state(&self) -> MotorDemoMotorState {
        self.final_motor_state
    }

    #[must_use]
    pub fn buses(&self) -> &[WorkbenchBus] {
        &self.buses
    }

    #[must_use]
    pub fn nodes(&self) -> &[WorkbenchNode] {
        &self.nodes
    }

    #[must_use]
    pub fn definitions(&self) -> &[WorkbenchDefinition] {
        &self.definitions
    }

    #[must_use]
    pub fn bus(&self, id: WorkbenchBusId) -> Option<&WorkbenchBus> {
        self.buses.iter().find(|bus| bus.id == id)
    }

    #[must_use]
    pub fn node(&self, id: WorkbenchNodeId) -> Option<&WorkbenchNode> {
        self.nodes.iter().find(|node| node.id == id)
    }

    #[must_use]
    pub fn definition(&self, id: &WorkbenchDefinitionId) -> Option<&WorkbenchDefinition> {
        self.definitions
            .iter()
            .find(|definition| definition.id == *id)
    }
}

impl MotorDemoSession {
    /// Reads composition and the embedded definition without advancing time,
    /// transmitting frames, consuming trace cursors, or changing plant state.
    pub fn project_snapshot(&self) -> Result<VirtualWorkbenchProjectSnapshot, MotorDbcTraceError> {
        let definition = embedded_motor_v1_definition()?;
        let bus_id = WorkbenchBusId::new(MOTOR_V1_ENDPOINT);
        Ok(VirtualWorkbenchProjectSnapshot {
            preset: self.preset(),
            virtual_time: self.scenario.now(),
            final_motor_state: self.summary().final_state(),
            buses: [WorkbenchBus { id: bus_id }],
            nodes: [
                WorkbenchNode {
                    id: WorkbenchNodeId::new(MOTOR_V1_CONTROLLER_ACTOR),
                    bus_id,
                    kind: WorkbenchNodeKind::VirtualController,
                },
                WorkbenchNode {
                    id: WorkbenchNodeId::new(MOTOR_V1_MOTOR_ACTOR),
                    bus_id,
                    kind: WorkbenchNodeKind::SimulatedEcu,
                },
            ],
            definitions: [WorkbenchDefinition {
                id: WorkbenchDefinitionId::new(MOTOR_V1_COMMAND_DBC_REVISION),
                bus_id,
                signal_catalog: motor_v1_signal_catalog(&definition),
            }],
        })
    }
}
