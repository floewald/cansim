//! Virtual-only automation ownership. No ports, file paths or hardware grants.

use crate::{
    MotorWorkspaceDefinition, MotorWorkspacePhase, MotorWorkspaceSession,
    MotorWorkspaceSessionSnapshot,
};
use std::collections::VecDeque;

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
    pub token: u64,
    pub state: MotorWorkspaceSessionSnapshot,
    pub operations: Vec<VirtualAutomationReceipt>,
    pub total_operations: u64,
    pub omitted_operations: u64,
}

/// One connection owns one current run. Tokens are scoped to that connection,
/// not portable credentials. Every mutation checks launch policy here as well
/// as in the external adapter, so a hidden tool cannot bypass read-only mode.
pub struct VirtualAutomationWorkspace {
    allow_control: bool,
    token: u64,
    session: MotorWorkspaceSession,
    operations: VecDeque<VirtualAutomationReceipt>,
    total_operations: u64,
}

impl VirtualAutomationWorkspace {
    #[must_use]
    pub fn new(definition: MotorWorkspaceDefinition, allow_control: bool) -> Self {
        Self {
            allow_control,
            token: 1,
            session: MotorWorkspaceSession::new(definition),
            operations: VecDeque::new(),
            total_operations: 0,
        }
    }

    pub fn inspect(&self) -> Result<VirtualAutomationSnapshot, String> {
        Ok(VirtualAutomationSnapshot {
            token: self.token,
            state: self.session.snapshot().map_err(|e| e.to_string())?,
            operations: self.operations.iter().cloned().collect(),
            total_operations: self.total_operations,
            omitted_operations: self.total_operations - self.operations.len() as u64,
        })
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
        if self.session.snapshot().map_err(|e| e.to_string())?.phase == MotorWorkspacePhase::Running
        {
            return Err("Stop the Running virtual session before replacement".into());
        }
        let token = self.token.checked_add(1).ok_or("session token exhausted")?;
        self.session = MotorWorkspaceSession::new(definition);
        self.token = token;
        // Replacement starts a new evidence scope; old tokens cannot select it.
        self.operations.clear();
        self.total_operations = 0;
        self.inspect()
    }

    pub fn control(
        &mut self,
        token: u64,
        operation: VirtualAutomationOperation,
    ) -> Result<VirtualAutomationSnapshot, String> {
        self.require_control()?;
        if token != self.token {
            return Err("stale virtual session token".into());
        }
        if matches!(operation, VirtualAutomationOperation::NewRun) {
            return self.open(self.session.definition().clone());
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
        let result = match operation {
            VirtualAutomationOperation::Start => self.session.start(),
            VirtualAutomationOperation::Action { action_id } => {
                self.session.apply_action(&action_id)
            }
            VirtualAutomationOperation::Advance { delta_ms } => {
                self.session.advance_by_ms(delta_ms)
            }
            VirtualAutomationOperation::Stop => self.session.stop(),
            VirtualAutomationOperation::NewRun => unreachable!(),
        };
        let state = self.session.snapshot().map_err(|e| e.to_string())?;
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
        self.inspect()
    }
}
