//! Virtual-only automation ownership. No ports, file paths or hardware grants.

use crate::{
    MotorWorkspaceDefinition, MotorWorkspacePhase, MotorWorkspaceSession,
    MotorWorkspaceSessionSnapshot,
};
use std::{
    collections::VecDeque,
    sync::atomic::{AtomicU64, Ordering},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VirtualAutomationOperation {
    Start,
    Action { action_id: String },
    Advance { delta_ms: u64 },
    Stop,
    NewRun,
}

/// Process-local call history, not canonical CAN evidence or durable audit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualAutomationReceipt {
    pub sequence: u64,
    pub token: u64,
    pub operation: &'static str,
    pub succeeded: bool,
    pub at_ns: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualAutomationSnapshot {
    pub instance_id: String,
    pub revision: u64,
    pub token: u64,
    pub state: MotorWorkspaceSessionSnapshot,
    pub operations: Vec<VirtualAutomationReceipt>,
    pub total_operations: u64,
    pub omitted_operations: u64,
    pub job: Option<crate::VirtualWorkspaceJobSnapshot>,
    pub recording: Option<crate::VirtualRecordingSnapshot>,
    pub recording_available: bool,
}

/// One application owner shared by presentation and automation adapters.
/// Adapters provide locking and permissions; this owner supplies run identity,
/// optimistic concurrency and the only session lifecycle implementation.
pub struct SharedVirtualWorkspace {
    instance_id: String,
    revision: u64,
    token: u64,
    session: Option<MotorWorkspaceSession>,
    operations: VecDeque<VirtualAutomationReceipt>,
    total_operations: u64,
}

impl Default for SharedVirtualWorkspace {
    fn default() -> Self {
        static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(0);
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        Self {
            // Identity distinguishes run scopes. It is deliberately not an
            // authentication credential; adapters must enforce local grants.
            instance_id: format!(
                "{}-{nonce}-{}",
                std::process::id(),
                NEXT_INSTANCE.fetch_add(1, Ordering::Relaxed)
            ),
            revision: 0,
            token: 0,
            session: None,
            operations: VecDeque::new(),
            total_operations: 0,
        }
    }
}

impl SharedVirtualWorkspace {
    #[must_use]
    pub fn instance_id(&self) -> &str {
        &self.instance_id
    }

    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub fn current(&self) -> Result<VirtualAutomationSnapshot, String> {
        Ok(VirtualAutomationSnapshot {
            instance_id: self.instance_id.clone(),
            revision: self.revision,
            token: self.token,
            state: self
                .session
                .as_ref()
                .ok_or("no virtual workspace is open")?
                .snapshot()
                .map_err(|e| e.to_string())?,
            operations: self.operations.iter().cloned().collect(),
            total_operations: self.total_operations,
            omitted_operations: self.total_operations - self.operations.len() as u64,
            job: None,
            recording: None,
            recording_available: false,
        })
    }

    pub(crate) fn reserve_job(&mut self, token: u64, expected: Option<u64>) -> Result<(), String> {
        let next = self.next_revision(expected)?;
        next.checked_add(1)
            .ok_or("virtual workspace revision exhausted")?;
        self.total_operations
            .checked_add(1)
            .ok_or("operation counter exhausted")?;
        self.selected(token)?;
        self.revision = next;
        Ok(())
    }

    pub(crate) fn recording_progress(&self) -> Option<std::sync::Arc<AtomicU64>> {
        self.session
            .as_ref()
            .and_then(MotorWorkspaceSession::recording_progress)
    }

    pub(crate) fn recording_result(&self) -> (Option<String>, Option<u64>) {
        self.session
            .as_ref()
            .map_or((None, None), MotorWorkspaceSession::recording_result)
    }

    pub(crate) fn storage_control(
        &mut self,
        token: u64,
        name: &'static str,
        action: impl FnOnce(&mut MotorWorkspaceSession) -> Result<(), crate::MotorWorkspaceError>,
    ) -> Result<VirtualAutomationSnapshot, String> {
        let revision = self.next_revision(None)?;
        self.selected(token)?;
        let sequence = self
            .total_operations
            .checked_add(1)
            .ok_or("operation counter exhausted")?;
        let result = action(self.session.as_mut().expect("selected session"));
        self.revision = revision;
        let state = self
            .session
            .as_ref()
            .expect("selected session")
            .snapshot()
            .map_err(|error| error.to_string())?;
        if self.operations.len() == 64 {
            self.operations.pop_front();
        }
        self.operations.push_back(VirtualAutomationReceipt {
            sequence,
            token,
            operation: name,
            succeeded: result.is_ok(),
            at_ns: state.virtual_time_ns,
        });
        self.total_operations = sequence;
        result.map_err(|error| error.to_string())?;
        self.current()
    }

    pub(crate) fn background_failure(&mut self, message: String, completion_revision: u64) {
        if let Some(session) = &mut self.session {
            session.background_failure(message);
        }
        // Admission already reserved room for this completion revision.
        self.revision = self.revision.max(completion_revision);
    }

    pub fn get(&self, token: u64) -> Result<VirtualAutomationSnapshot, String> {
        self.selected(token)?;
        self.current()
    }

    fn selected(&self, token: u64) -> Result<&MotorWorkspaceSession, String> {
        if token == 0 || token != self.token {
            return Err("stale virtual session token".into());
        }
        self.session
            .as_ref()
            .ok_or_else(|| "no virtual workspace is open".into())
    }

    fn next_revision(&self, expected_revision: Option<u64>) -> Result<u64, String> {
        if expected_revision.is_some_and(|expected| expected != self.revision) {
            return Err(
                "stale virtual workspace revision; inspect the current run before another action"
                    .into(),
            );
        }
        self.revision
            .checked_add(1)
            .ok_or_else(|| "virtual workspace revision exhausted".into())
    }

    /// Install only an inert Ready run. Shared clients supply Some(revision);
    /// None exists for the legacy single-client wrapper, not as an AI grant.
    pub fn open(
        &mut self,
        definition: MotorWorkspaceDefinition,
        expected_revision: Option<u64>,
    ) -> Result<VirtualAutomationSnapshot, String> {
        let revision = self.next_revision(expected_revision)?;
        if let Some(session) = &self.session
            && session.snapshot().map_err(|e| e.to_string())?.phase == MotorWorkspacePhase::Running
        {
            return Err("Stop the Running virtual session before replacement".into());
        }
        let token = self.token.checked_add(1).ok_or("session token exhausted")?;
        self.session = Some(MotorWorkspaceSession::new(definition));
        self.token = token;
        self.revision = revision;
        // Replacement starts a new evidence scope; old tokens cannot select it.
        self.operations.clear();
        self.total_operations = 0;
        self.current()
    }

    /// Serialize this with other owner access in the adapter. A supplied stale
    /// revision refuses without a receipt; an admitted engine error consumes a
    /// revision and records its outcome, so a failed call cannot be replayed
    /// using the client's previous view.
    pub fn control(
        &mut self,
        token: u64,
        expected_revision: Option<u64>,
        operation: VirtualAutomationOperation,
    ) -> Result<VirtualAutomationSnapshot, String> {
        let revision = self.next_revision(expected_revision)?;
        self.selected(token)?;
        if matches!(operation, VirtualAutomationOperation::NewRun) {
            return self.open(
                self.selected(token)?.definition().clone(),
                expected_revision,
            );
        }
        let sequence = self
            .total_operations
            .checked_add(1)
            .ok_or("operation counter exhausted")?;
        let name = match &operation {
            VirtualAutomationOperation::Start => "start",
            VirtualAutomationOperation::Action { .. } => "action",
            VirtualAutomationOperation::Advance { .. } => "advance",
            VirtualAutomationOperation::Stop => "stop",
            VirtualAutomationOperation::NewRun => unreachable!(),
        };
        let session = self.session.as_mut().expect("selected current session");
        let result = match operation {
            VirtualAutomationOperation::Start => session.start(),
            VirtualAutomationOperation::Action { action_id } => session.apply_action(&action_id),
            VirtualAutomationOperation::Advance { delta_ms } => session.advance_by_ms(delta_ms),
            VirtualAutomationOperation::Stop => session.stop(),
            VirtualAutomationOperation::NewRun => unreachable!(),
        };
        // An admitted attempt may have faulted the engine even when it returns
        // Err. Consume the revision so another client cannot use its old view.
        self.revision = revision;
        let state = session.snapshot().map_err(|e| e.to_string())?;
        if self.operations.len() == 64 {
            self.operations.pop_front();
        }
        self.operations.push_back(VirtualAutomationReceipt {
            sequence,
            token,
            operation: name,
            succeeded: result.is_ok(),
            at_ns: state.virtual_time_ns,
        });
        self.total_operations = sequence;
        result.map_err(|e| e.to_string())?;
        self.current()
    }
}

/// Legacy independent-owner API. Read-only policy remains enforced inward;
/// shared adapters add their own explicit grants around SharedVirtualWorkspace.
pub struct VirtualAutomationWorkspace {
    allow_control: bool,
    owner: SharedVirtualWorkspace,
}

impl VirtualAutomationWorkspace {
    #[must_use]
    pub fn new(definition: MotorWorkspaceDefinition, allow_control: bool) -> Self {
        let mut owner = SharedVirtualWorkspace::default();
        owner
            .open(definition, Some(0))
            .expect("fresh owner has revision/token capacity");
        Self {
            allow_control,
            owner,
        }
    }

    pub fn inspect(&self) -> Result<VirtualAutomationSnapshot, String> {
        self.owner.current()
    }

    fn require_control(&self) -> Result<(), String> {
        if self.allow_control {
            Ok(())
        } else {
            Err("read-only launch; virtual control was not enabled by the operator".into())
        }
    }

    pub fn open(
        &mut self,
        definition: MotorWorkspaceDefinition,
    ) -> Result<VirtualAutomationSnapshot, String> {
        self.require_control()?;
        self.owner.open(definition, None)
    }

    pub fn control(
        &mut self,
        token: u64,
        operation: VirtualAutomationOperation,
    ) -> Result<VirtualAutomationSnapshot, String> {
        self.require_control()?;
        self.owner.control(token, None, operation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MotorWorkspaceAction, MotorWorkspaceSpec};

    fn definition() -> MotorWorkspaceDefinition {
        MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
            version: 1,
            profile: "motor-target-v1".into(),
            mode: "virtual".into(),
            name: "Counter exhaustion".into(),
            status_period_ms: 100,
            actions: vec![
                MotorWorkspaceAction {
                    id: "high".into(),
                    target_ticks: 600,
                },
                MotorWorkspaceAction {
                    id: "low".into(),
                    target_ticks: 400,
                },
            ],
            panel: None,
            cyclic_command: None,
        })
        .unwrap()
    }

    #[test]
    fn exhaustion_is_checked_before_any_engine_or_replacement_mutation() {
        let mut owner = SharedVirtualWorkspace::default();
        owner.open(definition(), Some(0)).unwrap();
        owner.revision = u64::MAX;
        let before = owner.current().unwrap();
        assert!(
            owner
                .control(
                    before.token,
                    Some(u64::MAX),
                    VirtualAutomationOperation::Start
                )
                .is_err()
        );
        assert!(owner.open(definition(), Some(u64::MAX)).is_err());
        assert_eq!(before, owner.current().unwrap());

        owner.revision = 1;
        owner.total_operations = u64::MAX;
        let before = owner.current().unwrap();
        assert!(
            owner
                .control(before.token, Some(1), VirtualAutomationOperation::Start)
                .is_err()
        );
        assert_eq!(before, owner.current().unwrap());

        owner.total_operations = 0;
        owner.token = u64::MAX;
        let before = owner.current().unwrap();
        assert!(owner.open(definition(), Some(1)).is_err());
        assert!(
            owner
                .control(before.token, Some(1), VirtualAutomationOperation::NewRun)
                .is_err()
        );
        assert_eq!(before, owner.current().unwrap());
    }
}
