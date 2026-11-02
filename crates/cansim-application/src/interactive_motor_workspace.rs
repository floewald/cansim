//! Application-owned, manually stepped virtual session. Reading it is passive.

use crate::motor_workspace::invalid;
use crate::{
    MAX_MOTOR_WORKSPACE_DURATION_MS, MotorWorkspaceAction, MotorWorkspaceCyclicCommand,
    MotorWorkspaceDefinition, MotorWorkspaceError, MotorWorkspaceObservation, MotorWorkspacePanel,
    MotorWorkspaceStatus,
};
use cansim_core::{CanIdentifier, CanJournalPayload, RecordingId, VirtualInstant};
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
    recording: Option<crate::motor_workspace_recording::MotorRecording>,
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
            recording: None,
        }
    }

    #[must_use]
    pub const fn definition(&self) -> &MotorWorkspaceDefinition {
        &self.definition
    }

    pub fn start(&mut self) -> Result<(), MotorWorkspaceError> {
        self.require_ready()?;
        self.scenario = Some(self.definition.create_scenario()?);
        self.phase = MotorWorkspacePhase::Running;
        Ok(())
    }

    fn require_ready(&self) -> Result<(), MotorWorkspaceError> {
        if self.phase != MotorWorkspacePhase::Ready {
            return Err(invalid(
                "state",
                "Start requires a fresh Ready run; create New run after Stop",
            ));
        }
        Ok(())
    }

    /// Host-selected destination, never an AI-supplied path. This synchronous
    /// finite seam is not yet wired to latency-sensitive UI/MCP requests.
    pub fn start_recorded(
        &mut self,
        directory: &std::path::Path,
        id: RecordingId,
    ) -> Result<(), MotorWorkspaceError> {
        self.start_recorded_with(directory, id, |_| {})
    }

    pub(crate) fn start_recorded_progress(
        &mut self,
        directory: &std::path::Path,
        id: RecordingId,
        progress: std::sync::Arc<std::sync::atomic::AtomicU64>,
    ) -> Result<(), MotorWorkspaceError> {
        self.require_ready()?;
        let mut scenario = self.definition.create_scenario()?;
        let recording = crate::motor_workspace_recording::MotorRecording::prepare_with_progress(
            &mut scenario,
            directory,
            id,
            |_| {},
            progress,
        )
        .map_err(|error| invalid("recording_start", error))?;
        self.scenario = Some(scenario);
        self.recording = Some(recording);
        self.phase = MotorWorkspacePhase::Running;
        Ok(())
    }

    pub(crate) fn recording_progress(
        &self,
    ) -> Option<std::sync::Arc<std::sync::atomic::AtomicU64>> {
        self.recording
            .as_ref()
            .map(|recording| recording.progress.clone())
    }

    pub(crate) fn recording_result(&self) -> (Option<String>, Option<u64>) {
        self.recording.as_ref().map_or((None, None), |recording| {
            (
                recording.failure().map(str::to_owned),
                recording.finalized_fact_count,
            )
        })
    }

    pub(crate) fn background_failure(&mut self, detail: String) {
        let _ = self.latch_fault(detail);
    }

    fn start_recorded_with(
        &mut self,
        directory: &std::path::Path,
        id: RecordingId,
        before_initial_drain: impl FnOnce(&std::path::Path),
    ) -> Result<(), MotorWorkspaceError> {
        self.require_ready()?;
        // Stage both collaborators. A failed initial write must not install a
        // contaminated journal into a Ready run, or reuse its artifact later.
        let mut scenario = self.definition.create_scenario()?;
        let recording = crate::motor_workspace_recording::MotorRecording::prepare(
            &mut scenario,
            directory,
            id,
            before_initial_drain,
        )
        .map_err(|error| invalid("recording_start", error))?;
        self.scenario = Some(scenario);
        self.recording = Some(recording);
        self.phase = MotorWorkspacePhase::Running;
        Ok(())
    }

    /// Finalization is explicit and separate from Stop. Files are never
    /// deleted, silently overwritten or relabelled clean after a failure.
    pub fn save_recording(
        &mut self,
    ) -> Result<cansim_recording_local::LocalRecordingFinalization, MotorWorkspaceError> {
        if !matches!(
            self.phase,
            MotorWorkspacePhase::Stopped | MotorWorkspacePhase::Completed
        ) {
            return Err(invalid(
                "recording_save",
                "Save requires a healthy stopped/completed run",
            ));
        }
        self.recording
            .as_mut()
            .ok_or_else(|| invalid("recording_save", "this run has no recording"))?
            .save(self.scenario.as_mut().expect("started run owns scenario"))
            .map_err(|error| invalid("recording_save", error))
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
        self.apply_target(action.target_ticks)
    }

    pub fn apply_input(&mut self, input_id: &str, value: u16) -> Result<(), MotorWorkspaceError> {
        self.require_running()?;
        let target = self
            .definition
            .spec()
            .panel
            .as_ref()
            .ok_or_else(|| invalid("input", "no panel inputs declared"))?
            .input_target_for(input_id, value)?;
        self.apply_target(target)
    }

    fn apply_target(&mut self, target: u16) -> Result<(), MotorWorkspaceError> {
        if self.commands >= MAX_COMMANDS {
            return Err(invalid(
                "actions",
                "256-command run limit reached; Stop and create New run",
            ));
        }
        let command =
            TargetCommand::move_to(target).map_err(|error| invalid("action", error.to_string()))?;
        let scenario = self.scenario.as_mut().expect("Running owns a scenario");
        let result = if self.definition.spec().cyclic_command.is_some() {
            scenario.stage_cyclic_command(command)
        } else {
            match &mut self.recording {
                Some(recording) => scenario
                    .send_controller_command_with(
                        command,
                        &mut |session, endpoint, sender, frame| {
                            recording.emit(session, endpoint, sender, frame)
                        },
                    )
                    .map(|_| ()),
                None => scenario.send_controller_command(command).map(|_| ()),
            }
        };
        if let Err(error) = result {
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
        let target = VirtualInstant::from_nanos(target_ns);
        let result = match &mut self.recording {
            Some(recording) => {
                scenario.advance_to_with(target, &mut |session, endpoint, sender, frame| {
                    recording.emit(session, endpoint, sender, frame)
                })
            }
            None => scenario.advance_to(target),
        };
        if let Err(error) = result {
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
        if let Some(recording) = &mut self.recording {
            recording.fail(detail.clone());
        }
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
        let mut status_samples = Vec::new();
        let mut transmitted_commands = 0;
        if let Some(scenario) = &self.scenario {
            for entry in scenario.journal().entries().iter().rev() {
                let CanJournalPayload::FrameObserved(observation) = entry.payload() else {
                    continue;
                };
                total += 1;
                if observation.frame().identifier()
                    == CanIdentifier::standard(0x100).expect("fixture command ID")
                {
                    transmitted_commands += 1;
                }
                let in_window = observations.len() < RAW_WINDOW;
                if in_window {
                    observations.push(MotorWorkspaceObservation {
                        sequence: entry.sequence().value(),
                        at_ns: entry.at().as_nanos(),
                        observation: observation.clone(),
                    });
                }
                if (latest_status.is_none() || in_window)
                    && observation.frame().identifier()
                        == CanIdentifier::standard(MOTOR_STATUS_CLASSIC_ID).expect("fixture ID")
                {
                    let status = decode_motor_status(observation.frame())
                        .map_err(|error| invalid("status", error.to_string()))?;
                    let sample = MotorWorkspaceStatus {
                        raw_sequence: entry.sequence().value(),
                        at_ns: entry.at().as_nanos(),
                        target_ticks: status.target_position_ticks(),
                        actual_ticks: status.actual_position_ticks(),
                        enabled: status.enabled(),
                        moving: status.moving(),
                        rolling_counter: status.rolling_counter(),
                    };
                    if in_window {
                        status_samples.push(sample.clone());
                    }
                    if latest_status.is_none() {
                        latest_status = Some(sample);
                    }
                }
            }
        }
        observations.reverse();
        status_samples.reverse();
        Ok(MotorWorkspaceSessionSnapshot {
            name: self.definition.spec().name.clone(),
            phase: self.phase,
            virtual_time_ns: self
                .scenario
                .as_ref()
                .map_or(0, |scenario| scenario.now().as_nanos()),
            status_period_ms: self.definition.spec().status_period_ms,
            cyclic_command: self.definition.spec().cyclic_command.clone(),
            actions: self.definition.spec().actions.clone(),
            panel: self.definition.spec().panel.clone(),
            requested_target_ticks: self.requested,
            latest_status,
            status_samples,
            transmitted_commands,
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
    pub cyclic_command: Option<MotorWorkspaceCyclicCommand>,
    pub actions: Vec<MotorWorkspaceAction>,
    pub panel: Option<MotorWorkspacePanel>,
    pub requested_target_ticks: Option<u16>,
    pub latest_status: Option<MotorWorkspaceStatus>,
    /// Samples whose original rows are in the bounded raw window, oldest first.
    pub status_samples: Vec<MotorWorkspaceStatus>,
    pub transmitted_commands: usize,
    pub observations: Vec<MotorWorkspaceObservation>,
    pub total_observations: usize,
    pub omitted_observations: usize,
    pub admitted_commands: usize,
    pub fault: Option<String>,
}

#[cfg(test)]
mod recording_start_tests {
    use super::*;
    use crate::MotorWorkspaceSpec;
    use cansim_recording_local::{LocalRecordingDisposition, LocalRecordingReader};

    #[test]
    fn initial_drain_failure_does_not_install_or_reuse_a_contaminated_ready_run() {
        let root = std::env::temp_dir().join(format!(
            "cansim-recorded-start-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let definition = MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
            version: 1,
            profile: "motor-target-v1".into(),
            mode: "virtual".into(),
            name: "Start failure".into(),
            status_period_ms: 100,
            actions: vec![
                MotorWorkspaceAction {
                    id: "high".into(),
                    target_ticks: 750,
                },
                MotorWorkspaceAction {
                    id: "low".into(),
                    target_ticks: 250,
                },
            ],
            panel: None,
            cyclic_command: None,
        })
        .unwrap();
        let mut run = MotorWorkspaceSession::new(definition);
        let path = root.join("failed");
        assert!(
            run.start_recorded_with(&path, RecordingId::new(84), |path| {
                std::fs::create_dir(path.join("chunks").join("00000000000000000001.chunk"))
                    .unwrap();
            })
            .is_err()
        );
        assert_eq!(run.phase, MotorWorkspacePhase::Ready);
        assert!(run.scenario.is_none());
        assert!(run.recording.is_none());
        assert!(
            LocalRecordingReader::open(&path).is_err(),
            "an unreadable chunk is not a clean prefix claim"
        );
        std::fs::remove_dir(path.join("chunks").join("00000000000000000001.chunk")).unwrap();
        assert!(matches!(
            LocalRecordingReader::open(&path).unwrap().disposition(),
            LocalRecordingDisposition::RecoverableUncleanPrefix { fact_count: 0, .. }
        ));
        assert!(
            run.start_recorded(&path, RecordingId::new(85)).is_err(),
            "never overwrite a failed artifact"
        );
        let fresh = root.join("fresh");
        run.start_recorded(&fresh, RecordingId::new(86)).unwrap();
        assert_eq!(run.snapshot().unwrap().virtual_time_ns, 0);
        assert_eq!(run.snapshot().unwrap().total_observations, 0);
        run.stop().unwrap();
        run.save_recording().unwrap();
        assert!(matches!(
            LocalRecordingReader::open(&fresh).unwrap().disposition(),
            LocalRecordingDisposition::Finalized { fact_count: 1, .. }
        ));
        std::fs::remove_dir_all(root).unwrap();
    }
}
