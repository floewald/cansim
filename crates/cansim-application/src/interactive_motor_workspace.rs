//! Application-owned, manually stepped virtual session. Reading it is passive.

use crate::motor_workspace::invalid;
use crate::{
    MAX_MOTOR_WORKSPACE_DURATION_MS, MotorWorkspaceAction, MotorWorkspaceDefinition,
    MotorWorkspaceError, MotorWorkspaceObservation, MotorWorkspacePanel, MotorWorkspaceStatus,
};
use cansim_core::{CanIdentifier, CanJournalPayload, VirtualInstant};
use cansim_motor_target_v1::{
    MOTOR_STATUS_CLASSIC_ID, MotorTargetScenario, TargetCommand, decode_motor_status,
};

const MAX_COMMANDS: usize = 256;
const RAW_WINDOW: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorWorkspacePhase {
    Ready,
    Running,
    Stopped,
    Completed,
    Faulted,
}

/// One bounded run. Native owners supply identity/locking, not simulation logic.
#[derive(Debug)]
pub struct MotorWorkspaceSession {
    definition: MotorWorkspaceDefinition,
    phase: MotorWorkspacePhase,
    scenario: Option<MotorTargetScenario>,
    requested: Option<u16>,
    commands: usize,
    fault: Option<String>,
}

impl MotorWorkspaceSession {
    #[must_use]
    pub fn new(definition: MotorWorkspaceDefinition) -> Self {
        Self {
            definition,
            phase: MotorWorkspacePhase::Ready,
            scenario: None,
            requested: None,
            commands: 0,
            fault: None,
        }
    }

    #[must_use]
    pub const fn definition(&self) -> &MotorWorkspaceDefinition {
        &self.definition
    }

    pub fn start(&mut self) -> Result<(), MotorWorkspaceError> {
        if self.phase != MotorWorkspacePhase::Ready {
            return Err(invalid(
                "state",
                "Start requires a fresh Ready run; create New run after Stop",
            ));
        }
        self.scenario = Some(
            MotorTargetScenario::with_status_period_ms(self.definition.spec().status_period_ms)
                .map_err(|error| invalid("start", error.to_string()))?,
        );
        self.phase = MotorWorkspacePhase::Running;
        Ok(())
    }

    fn require_running(&self) -> Result<(), MotorWorkspaceError> {
        if self.phase != MotorWorkspacePhase::Running {
            return Err(invalid(
                "state",
                "operation requires a Running virtual session",
            ));
        }
        Ok(())
    }

    pub fn apply_action(&mut self, action_id: &str) -> Result<(), MotorWorkspaceError> {
        self.require_running()?;
        let action = self
            .definition
            .spec()
            .actions
            .iter()
            .find(|action| action.id == action_id)
            .ok_or_else(|| invalid("action", format!("unknown action {action_id:?}")))?;
        if self.commands >= MAX_COMMANDS {
            return Err(invalid(
                "actions",
                "256-command run limit reached; Stop and create New run",
            ));
        }
        let target = action.target_ticks;
        let command =
            TargetCommand::move_to(target).map_err(|error| invalid("action", error.to_string()))?;
        if let Err(error) = self
            .scenario
            .as_mut()
            .expect("Running owns a scenario")
            .send_controller_command(command)
        {
            return Err(self.latch_fault(error.to_string()));
        }
        self.commands += 1;
        self.requested = Some(target);
        Ok(())
    }

    /// An explicit engine action, never called by a view refresh or status read.
    pub fn advance_by_ms(&mut self, delta_ms: u64) -> Result<(), MotorWorkspaceError> {
        self.require_running()?;
        if !(1..=1000).contains(&delta_ms) {
            return Err(invalid(
                "delta_ms",
                "advance must be 1..=1000 virtual milliseconds",
            ));
        }
        let scenario = self.scenario.as_mut().expect("Running owns a scenario");
        let target_ns = scenario
            .now()
            .as_nanos()
            .checked_add(delta_ms * 1_000_000)
            .filter(|target| *target <= MAX_MOTOR_WORKSPACE_DURATION_MS * 1_000_000)
            .ok_or_else(|| {
                invalid(
                    "delta_ms",
                    "advance would exceed the 60000 ms virtual run limit",
                )
            })?;
        if let Err(error) = scenario.advance_to(VirtualInstant::from_nanos(target_ns)) {
            return Err(self.latch_fault(error.to_string()));
        }
        if target_ns == MAX_MOTOR_WORKSPACE_DURATION_MS * 1_000_000 {
            self.phase = MotorWorkspacePhase::Completed;
        }
        Ok(())
    }

    /// Stop freezes history. It is not a CAN Stop command or actuator-stop proof.
    pub fn stop(&mut self) -> Result<(), MotorWorkspaceError> {
        match self.phase {
            MotorWorkspacePhase::Running => self.phase = MotorWorkspacePhase::Stopped,
            MotorWorkspacePhase::Stopped
            | MotorWorkspacePhase::Completed
            | MotorWorkspacePhase::Faulted => {}
            MotorWorkspacePhase::Ready => {
                return Err(invalid("state", "no started virtual run to stop"));
            }
        }
        Ok(())
    }

    fn latch_fault(&mut self, detail: String) -> MotorWorkspaceError {
        if self.fault.is_none() {
            self.fault = Some(detail);
        }
        self.phase = MotorWorkspacePhase::Faulted;
        invalid(
            "execution",
            self.fault.as_deref().unwrap_or("virtual session failed"),
        )
    }

    pub fn snapshot(&self) -> Result<MotorWorkspaceSessionSnapshot, MotorWorkspaceError> {
        let mut total = 0;
        let mut observations = Vec::new();
        let mut latest_status = None;
        if let Some(scenario) = &self.scenario {
            for entry in scenario.journal().entries().iter().rev() {
                let CanJournalPayload::FrameObserved(observation) = entry.payload() else {
                    continue;
                };
                total += 1;
                if observations.len() < RAW_WINDOW {
                    observations.push(MotorWorkspaceObservation {
                        sequence: entry.sequence().value(),
                        at_ns: entry.at().as_nanos(),
                        observation: observation.clone(),
                    });
                }
                if latest_status.is_none()
                    && observation.frame().identifier()
                        == CanIdentifier::standard(MOTOR_STATUS_CLASSIC_ID).expect("fixture ID")
                {
                    let status = decode_motor_status(observation.frame())
                        .map_err(|error| invalid("status", error.to_string()))?;
                    latest_status = Some(MotorWorkspaceStatus {
                        raw_sequence: entry.sequence().value(),
                        at_ns: entry.at().as_nanos(),
                        target_ticks: status.target_position_ticks(),
                        actual_ticks: status.actual_position_ticks(),
                        enabled: status.enabled(),
                        moving: status.moving(),
                        rolling_counter: status.rolling_counter(),
                    });
                }
            }
        }
        observations.reverse();
        Ok(MotorWorkspaceSessionSnapshot {
            name: self.definition.spec().name.clone(),
            phase: self.phase,
            virtual_time_ns: self
                .scenario
                .as_ref()
                .map_or(0, |scenario| scenario.now().as_nanos()),
            status_period_ms: self.definition.spec().status_period_ms,
            actions: self.definition.spec().actions.clone(),
            panel: self.definition.spec().panel.clone(),
            requested_target_ticks: self.requested,
            latest_status,
            omitted_observations: total - observations.len(),
            total_observations: total,
            observations,
            admitted_commands: self.commands,
            fault: self.fault.clone(),
        })
    }
}

/// Bounded presentation evidence. Omission is display truncation, never bus loss.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorWorkspaceSessionSnapshot {
    pub name: String,
    pub phase: MotorWorkspacePhase,
    pub virtual_time_ns: u64,
    pub status_period_ms: u64,
    pub actions: Vec<MotorWorkspaceAction>,
    pub panel: Option<MotorWorkspacePanel>,
    pub requested_target_ticks: Option<u16>,
    pub latest_status: Option<MotorWorkspaceStatus>,
    pub observations: Vec<MotorWorkspaceObservation>,
    pub total_observations: usize,
    pub omitted_observations: usize,
    pub admitted_commands: usize,
    pub fault: Option<String>,
}
