//! Application-owned evidence and presentation state for the fixed H2 motor demo.
//!
//! The serial adapter validates the wire grammar, but this layer owns the
//! operator-visible lifecycle and preserves every resulting control fact beside
//! the raw physical observation history. It deliberately has no serial port,
//! CAN controller, or request-building capability.

use std::error::Error;
use std::fmt;

use cansim_core::AdapterId;
use cansim_physical::{
    GatewayTxResponse, PhysicalChannelId, PhysicalEventMetadata, PhysicalEventScope,
    PhysicalGatewayEvent, PhysicalHistorySequence, PhysicalTimeUs, PhysicalTxTerminalResult,
};

use crate::{PhysicalSessionError, PhysicalSessionInspection};

/// One application-owned control state derived from validated H2 gateway results.
///
/// It is intentionally narrower than the wire adapter's transient request state:
/// a UI can display only an issued grant, a controller result still pending, a
/// settled one-command grant, or no active grant. It cannot infer an arm or
/// controller acceptance from a button press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalMotorH2ControlState {
    /// No active gateway grant is known to this session.
    Disarmed,
    /// The gateway issued this scoped grant; one target may be requested later.
    Armed { expires_at: PhysicalTimeUs },
    /// The gateway accepted the target for controller processing, but no terminal
    /// outcome has been reported yet.
    AwaitingControllerResult { tx_id: cansim_core::CanTxId },
    /// One target operation has a terminal result or a valid pre-controller
    /// rejection; the one-command grant remains usable only for disarm.
    CommandSettled,
}

/// One bounded application audit record for a validated H2 gateway response.
///
/// Acceptance and terminal variants also appear in [`PhysicalSessionInspection`]
/// as their canonical controller facts. The audit lane retains the complete
/// operator lifecycle, including grant, rejection, and disarm, without turning
/// those into fabricated CAN observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalMotorH2AuditFact {
    append_sequence: u64,
    metadata: PhysicalEventMetadata,
    kind: PhysicalMotorH2AuditKind,
    physical_history_sequence: Option<PhysicalHistorySequence>,
}

impl PhysicalMotorH2AuditFact {
    /// Returns the bounded audit order for this session.
    #[must_use]
    pub const fn append_sequence(self) -> u64 {
        self.append_sequence
    }

    /// Returns the original gateway source/timing metadata.
    #[must_use]
    pub const fn metadata(self) -> PhysicalEventMetadata {
        self.metadata
    }

    /// Returns the typed lifecycle outcome.
    #[must_use]
    pub const fn kind(self) -> PhysicalMotorH2AuditKind {
        self.kind
    }

    /// Returns the separately retained raw-controller fact when this response
    /// created one. Grant/rejection/disarm are audit evidence only.
    #[must_use]
    pub const fn physical_history_sequence(self) -> Option<PhysicalHistorySequence> {
        self.physical_history_sequence
    }
}

/// The complete fixed H2 response vocabulary retained by the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalMotorH2AuditKind {
    /// The gateway issued a scoped, expiring grant.
    ArmGranted { expires_at: PhysicalTimeUs },
    /// The gateway admitted one target to its CAN controller queue.
    ControllerAccepted { tx_id: cansim_core::CanTxId },
    /// The controller later gave this accepted target a terminal outcome.
    ControllerTerminal {
        tx_id: cansim_core::CanTxId,
        outcome: cansim_physical::PhysicalTxTerminalOutcome,
    },
    /// The gateway refused the target before controller acceptance.
    TargetRejected {
        reason: cansim_physical::GatewayTxRejectionReason,
    },
    /// The gateway invalidated the current grant.
    Disarmed,
}

/// Failure while preserving a fixed H2 result without losing its source scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalMotorH2SessionError {
    /// A bounded H2 audit needs a positive retention capacity.
    ZeroAuditCapacity,
    /// A control result's adapter/channel differs from the operator's selected
    /// physical session.
    ForeignGatewayScope { scope: PhysicalEventScope },
    /// The bounded audit prefix is full; the response was not partially applied.
    AuditCapacityExhausted,
    /// A valid response is not legal after the currently retained lifecycle.
    UnexpectedResponse { state: PhysicalMotorH2ControlState },
    /// The physical evidence view refused the raw controller fact.
    Inspection(PhysicalSessionError),
}

impl fmt::Display for PhysicalMotorH2SessionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroAuditCapacity => write!(formatter, "H2 audit capacity must be positive"),
            Self::ForeignGatewayScope { .. } => {
                write!(formatter, "H2 response belongs to another adapter/channel")
            }
            Self::AuditCapacityExhausted => {
                write!(formatter, "H2 audit retention capacity is exhausted")
            }
            Self::UnexpectedResponse { state } => {
                write!(
                    formatter,
                    "H2 response is not valid while state is {state:?}"
                )
            }
            Self::Inspection(error) => {
                write!(formatter, "could not retain H2 physical evidence: {error}")
            }
        }
    }
}

impl Error for PhysicalMotorH2SessionError {}

/// One non-actuating application session for a selected H2 gateway/channel.
///
/// The session accepts only already validated gateway results. A later desktop
/// command boundary will consult this state before asking the serial adapter to
/// issue arm/move/disarm packets; no method here sends a packet.
#[derive(Debug)]
pub struct PhysicalMotorH2Session {
    selected_adapter: AdapterId,
    selected_channel: PhysicalChannelId,
    inspection: PhysicalSessionInspection,
    audit_capacity: usize,
    audit: Vec<PhysicalMotorH2AuditFact>,
    control_state: PhysicalMotorH2ControlState,
}

impl PhysicalMotorH2Session {
    /// Creates an explicitly live-labelled H2 session without opening a port or
    /// granting physical transmission authority.
    pub fn live_esp32_gateway(
        selected_adapter: AdapterId,
        selected_channel: PhysicalChannelId,
        physical_history_capacity: usize,
        audit_capacity: usize,
    ) -> Result<Self, PhysicalMotorH2SessionError> {
        if audit_capacity == 0 {
            return Err(PhysicalMotorH2SessionError::ZeroAuditCapacity);
        }
        Ok(Self {
            selected_adapter,
            selected_channel,
            inspection: PhysicalSessionInspection::live_esp32_gateway(
                selected_adapter,
                selected_channel,
                physical_history_capacity,
            )
            .map_err(PhysicalMotorH2SessionError::Inspection)?,
            audit_capacity,
            audit: Vec::with_capacity(audit_capacity),
            control_state: PhysicalMotorH2ControlState::Disarmed,
        })
    }

    /// Returns the source-aware raw observation/controller-evidence view.
    #[must_use]
    pub const fn inspection(&self) -> &PhysicalSessionInspection {
        &self.inspection
    }

    /// Returns the current presentation state derived from gateway evidence.
    #[must_use]
    pub const fn control_state(&self) -> PhysicalMotorH2ControlState {
        self.control_state
    }

    /// Returns the retained, ordered H2 lifecycle audit prefix.
    #[must_use]
    pub fn audit(&self) -> &[PhysicalMotorH2AuditFact] {
        &self.audit
    }

    /// Appends one ordinary physical observation or health fact from the selected
    /// source. It has no effect on H2 control state.
    pub fn ingest_gateway_event(
        &mut self,
        event: PhysicalGatewayEvent,
    ) -> Result<PhysicalHistorySequence, PhysicalMotorH2SessionError> {
        self.inspection
            .ingest(event)
            .map_err(PhysicalMotorH2SessionError::Inspection)
    }

    /// Retains one correlated H2 result and, where applicable, its canonical
    /// physical controller fact. Validation and capacity checks occur before
    /// either audit/lifecycle state mutates.
    pub fn ingest_control_response(
        &mut self,
        response: GatewayTxResponse,
    ) -> Result<PhysicalMotorH2AuditFact, PhysicalMotorH2SessionError> {
        let metadata = response_metadata(response);
        self.validate_scope(metadata)?;
        if self.audit.len() >= self.audit_capacity {
            return Err(PhysicalMotorH2SessionError::AuditCapacityExhausted);
        }

        let (next_state, kind, controller_fact) = match response {
            GatewayTxResponse::Armed(grant) => {
                self.require_state(PhysicalMotorH2ControlState::Disarmed)?;
                (
                    PhysicalMotorH2ControlState::Armed {
                        expires_at: grant.expires_at(),
                    },
                    PhysicalMotorH2AuditKind::ArmGranted {
                        expires_at: grant.expires_at(),
                    },
                    None,
                )
            }
            GatewayTxResponse::Accepted(accepted) => {
                self.require_armed()?;
                (
                    PhysicalMotorH2ControlState::AwaitingControllerResult {
                        tx_id: accepted.tx_id(),
                    },
                    PhysicalMotorH2AuditKind::ControllerAccepted {
                        tx_id: accepted.tx_id(),
                    },
                    Some(PhysicalGatewayEvent::TxAccepted(accepted)),
                )
            }
            GatewayTxResponse::Terminal(terminal) => {
                self.require_awaiting(terminal)?;
                (
                    PhysicalMotorH2ControlState::CommandSettled,
                    PhysicalMotorH2AuditKind::ControllerTerminal {
                        tx_id: terminal.tx_id(),
                        outcome: terminal.outcome(),
                    },
                    Some(PhysicalGatewayEvent::TxTerminalResult(terminal)),
                )
            }
            GatewayTxResponse::Rejected(rejected) => {
                self.require_armed()?;
                (
                    PhysicalMotorH2ControlState::CommandSettled,
                    PhysicalMotorH2AuditKind::TargetRejected {
                        reason: rejected.reason(),
                    },
                    None,
                )
            }
            GatewayTxResponse::Disarmed(_) => {
                self.require_disarmable()?;
                (
                    PhysicalMotorH2ControlState::Disarmed,
                    PhysicalMotorH2AuditKind::Disarmed,
                    None,
                )
            }
        };

        let physical_history_sequence = controller_fact
            .map(|event| self.inspection.ingest(event))
            .transpose()
            .map_err(PhysicalMotorH2SessionError::Inspection)?;
        let fact = PhysicalMotorH2AuditFact {
            append_sequence: u64::try_from(self.audit.len()).expect("Vec length fits in u64") + 1,
            metadata,
            kind,
            physical_history_sequence,
        };
        self.audit.push(fact);
        self.control_state = next_state;
        Ok(fact)
    }

    fn validate_scope(
        &self,
        metadata: PhysicalEventMetadata,
    ) -> Result<(), PhysicalMotorH2SessionError> {
        let scope = metadata.scope();
        if scope.adapter() != self.selected_adapter || scope.channel() != self.selected_channel {
            return Err(PhysicalMotorH2SessionError::ForeignGatewayScope { scope });
        }
        Ok(())
    }

    fn require_state(
        &self,
        expected: PhysicalMotorH2ControlState,
    ) -> Result<(), PhysicalMotorH2SessionError> {
        if self.control_state == expected {
            Ok(())
        } else {
            Err(PhysicalMotorH2SessionError::UnexpectedResponse {
                state: self.control_state,
            })
        }
    }

    fn require_armed(&self) -> Result<(), PhysicalMotorH2SessionError> {
        if matches!(
            self.control_state,
            PhysicalMotorH2ControlState::Armed { .. }
        ) {
            Ok(())
        } else {
            Err(PhysicalMotorH2SessionError::UnexpectedResponse {
                state: self.control_state,
            })
        }
    }

    fn require_awaiting(
        &self,
        terminal: PhysicalTxTerminalResult,
    ) -> Result<(), PhysicalMotorH2SessionError> {
        if matches!(self.control_state, PhysicalMotorH2ControlState::AwaitingControllerResult { tx_id } if tx_id == terminal.tx_id())
        {
            Ok(())
        } else {
            Err(PhysicalMotorH2SessionError::UnexpectedResponse {
                state: self.control_state,
            })
        }
    }

    fn require_disarmable(&self) -> Result<(), PhysicalMotorH2SessionError> {
        if matches!(
            self.control_state,
            PhysicalMotorH2ControlState::Armed { .. } | PhysicalMotorH2ControlState::CommandSettled
        ) {
            Ok(())
        } else {
            Err(PhysicalMotorH2SessionError::UnexpectedResponse {
                state: self.control_state,
            })
        }
    }
}

fn response_metadata(response: GatewayTxResponse) -> PhysicalEventMetadata {
    match response {
        GatewayTxResponse::Armed(grant) => grant.metadata(),
        GatewayTxResponse::Accepted(accepted) => accepted.metadata(),
        GatewayTxResponse::Terminal(terminal) => terminal.metadata(),
        GatewayTxResponse::Disarmed(disarmed) => disarmed.metadata(),
        GatewayTxResponse::Rejected(rejected) => rejected.metadata(),
    }
}
