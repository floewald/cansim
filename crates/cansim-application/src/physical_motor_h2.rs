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
    GatewayRequestId, GatewayTxResponse, PhysicalChannelId, PhysicalEventMetadata,
    PhysicalEventScope, PhysicalGatewayEvent, PhysicalHistorySequence, PhysicalTimeUs,
    PhysicalTxTerminalOutcome, PhysicalTxTerminalResult,
};

use crate::{
    PhysicalSessionError, PhysicalSessionInspection, PhysicalSessionSource, StagedMotorTarget,
};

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
    /// The application submitted an explicit arm request and is waiting for the
    /// correlated gateway grant.
    ArmPending { request_id: GatewayRequestId },
    /// The gateway issued this scoped grant; one target may be requested later.
    Armed { expires_at: PhysicalTimeUs },
    /// The application submitted one validated target and is waiting for the
    /// gateway to accept or reject it before controller processing.
    MovePending {
        request_id: GatewayRequestId,
        target_ticks: u16,
    },
    /// The gateway accepted the target for controller processing, but no terminal
    /// outcome has been reported yet.
    AwaitingControllerResult { tx_id: cansim_core::CanTxId },
    /// One target operation has a terminal result or a valid pre-controller
    /// rejection; the one-command grant remains usable only for disarm.
    CommandSettled,
    /// The application submitted explicit disarm and is waiting for the
    /// gateway acknowledgement before it treats authority as gone.
    DisarmPending { request_id: GatewayRequestId },
}

/// Narrow adapter port for the fixed H2 arm/move/disarm protocol.
///
/// The application owns this port and its state policy. A serial adapter may
/// implement it, but presentation code must not send packets directly. The
/// staged target contains only the exact `motor-target-v1` value already
/// validated by the application; it is not a generic CAN-frame command.
pub trait PhysicalMotorH2ControlPort {
    /// Transport-specific failure returned before a request has been dispatched.
    type Error;

    /// Begins the gateway's correlated arm operation.
    fn begin_arm(&mut self, request_id: GatewayRequestId) -> Result<(), Self::Error>;

    /// Begins one exact fixture target operation under the active gateway grant.
    fn move_to(
        &mut self,
        request_id: GatewayRequestId,
        target: StagedMotorTarget,
    ) -> Result<(), Self::Error>;

    /// Begins the gateway's correlated disarm operation.
    fn begin_disarm(&mut self, request_id: GatewayRequestId) -> Result<(), Self::Error>;
}

/// Failure while the application asks a selected H2 adapter port to dispatch
/// one explicitly permitted lifecycle request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysicalMotorH2CommandError<PortError> {
    /// The application policy did not permit this action in its current state.
    Session(PhysicalMotorH2SessionError),
    /// The adapter did not confirm the request bytes were dispatched.
    Port(PortError),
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

/// Application-owned bounded diagnostic summary for one H2 session.
///
/// This is deliberately assembled from retained typed facts and audit evidence,
/// not from desktop strings or serial logs. It is in-memory only in H2.1: it
/// makes the current session explainable to the desktop and future local
/// automation without claiming durable live recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalMotorH2DiagnosticSummary {
    source: PhysicalSessionSource,
    control_state: PhysicalMotorH2ControlState,
    capability: Option<PhysicalMotorH2CapabilitySummary>,
    latest_status: Option<PhysicalMotorH2StatusEvidence>,
    current_status: Option<PhysicalMotorH2StatusEvidence>,
    ecu_effect: PhysicalMotorH2EcuEffectEvidence,
    concerns: Vec<PhysicalMotorH2DiagnosticConcern>,
    history_exhausted: bool,
}

impl PhysicalMotorH2DiagnosticSummary {
    /// Returns the explicitly retained physical evidence source.
    #[must_use]
    pub const fn source(&self) -> PhysicalSessionSource {
        self.source
    }

    /// Returns the current command lifecycle state without inventing success.
    #[must_use]
    pub const fn control_state(&self) -> PhysicalMotorH2ControlState {
        self.control_state
    }

    /// Returns the last correlated capability report, if one was retained.
    #[must_use]
    pub const fn capability(&self) -> Option<PhysicalMotorH2CapabilitySummary> {
        self.capability
    }

    /// Returns the last retained exact status, including historical evidence
    /// after a discontinuity. Use `current_status` for continuity-valid values.
    #[must_use]
    pub const fn latest_status(&self) -> Option<PhysicalMotorH2StatusEvidence> {
        self.latest_status
    }

    /// Returns the latest exact status only while observation continuity holds.
    /// This is not a wall-clock freshness or current motor-motion guarantee.
    #[must_use]
    pub const fn current_status(&self) -> Option<PhysicalMotorH2StatusEvidence> {
        self.current_status
    }

    /// Separates controller evidence from a later ECU status observation.
    #[must_use]
    pub const fn ecu_effect(&self) -> PhysicalMotorH2EcuEffectEvidence {
        self.ecu_effect
    }

    /// Returns retained loss/fault/disconnect concerns in raw-history order.
    #[must_use]
    pub fn concerns(&self) -> &[PhysicalMotorH2DiagnosticConcern] {
        &self.concerns
    }

    /// Reports that later physical facts were refused after bounded retention.
    #[must_use]
    pub const fn history_exhausted(&self) -> bool {
        self.history_exhausted
    }
}

/// The known fixed-profile adapter capability report retained for a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalMotorH2CapabilitySummary {
    nominal_bitrate: u32,
    supports_classic_can: bool,
    supports_can_fd: bool,
}

impl PhysicalMotorH2CapabilitySummary {
    #[must_use]
    pub const fn nominal_bitrate(self) -> u32 {
        self.nominal_bitrate
    }

    #[must_use]
    pub const fn supports_classic_can(self) -> bool {
        self.supports_classic_can
    }

    #[must_use]
    pub const fn supports_can_fd(self) -> bool {
        self.supports_can_fd
    }
}

/// One exact fixture status retained with its immutable raw-history link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalMotorH2StatusEvidence {
    raw_history_sequence: PhysicalHistorySequence,
    actual_position_ticks: u16,
    target_position_ticks: u16,
}

impl PhysicalMotorH2StatusEvidence {
    #[must_use]
    pub const fn raw_history_sequence(self) -> PhysicalHistorySequence {
        self.raw_history_sequence
    }

    #[must_use]
    pub const fn actual_position_ticks(self) -> u16 {
        self.actual_position_ticks
    }

    #[must_use]
    pub const fn target_position_ticks(self) -> u16 {
        self.target_position_ticks
    }
}

/// What this session can honestly say about the ECU after the last terminal result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalMotorH2EcuEffectEvidence {
    /// No terminal controller result has been retained yet.
    NoControllerTerminal,
    /// The controller accepted/transmitted successfully, but no later exact
    /// motor status was retained. ECU action remains unproven.
    ControllerSuccessButNoLaterStatus { tx_id: cansim_core::CanTxId },
    /// A later exact fixture status exists after controller-reported success.
    /// This proves received ECU status, not mechanical actuation beyond what
    /// that status reports.
    ControllerSuccessWithLaterStatus {
        tx_id: cansim_core::CanTxId,
        status: PhysicalMotorH2StatusEvidence,
    },
    /// The controller did not report successful completion; a later status is
    /// not attributed to this command.
    ControllerDidNotSucceed {
        tx_id: cansim_core::CanTxId,
        outcome: PhysicalTxTerminalOutcome,
    },
}

/// A retained raw-horizon issue that a diagnostic caller must not overlook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalMotorH2DiagnosticConcern {
    GatewayDataLoss {
        raw_history_sequence: PhysicalHistorySequence,
    },
    HostDataLoss {
        raw_history_sequence: PhysicalHistorySequence,
    },
    GatewayProtocolFault {
        raw_history_sequence: PhysicalHistorySequence,
    },
    HostProtocolFault {
        raw_history_sequence: PhysicalHistorySequence,
    },
    GatewayDisconnected {
        raw_history_sequence: PhysicalHistorySequence,
    },
    TerminalOutcomeUnknown {
        raw_history_sequence: PhysicalHistorySequence,
    },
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
    /// The application cannot create another nonzero request correlation ID.
    RequestIdExhausted,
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
            Self::RequestIdExhausted => write!(formatter, "H2 request correlation space exhausted"),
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
    lifecycle: H2ControlLifecycle,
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
            lifecycle: H2ControlLifecycle::new(),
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
        self.lifecycle.control_state
    }

    /// Returns the retained, ordered H2 lifecycle audit prefix.
    #[must_use]
    pub fn audit(&self) -> &[PhysicalMotorH2AuditFact] {
        &self.audit
    }

    /// Derives a bounded, presentation-neutral explanation of the currently
    /// retained H2 evidence. It performs no I/O, changes no lifecycle state,
    /// and does not promote controller success into an ECU-effect claim.
    #[must_use]
    pub fn diagnostic_summary(&self) -> PhysicalMotorH2DiagnosticSummary {
        let snapshot = self.inspection.snapshot();
        let capability = snapshot.facts().iter().rev().find_map(|fact| {
            let PhysicalGatewayEvent::Capabilities(capabilities) = fact.event() else {
                return None;
            };
            Some(PhysicalMotorH2CapabilitySummary {
                nominal_bitrate: capabilities.nominal_bitrate(),
                supports_classic_can: capabilities.supports_classic_can(),
                supports_can_fd: capabilities.supports_can_fd(),
            })
        });
        let latest_status =
            self.inspection
                .samples()
                .last()
                .map(|sample| PhysicalMotorH2StatusEvidence {
                    raw_history_sequence: sample.raw_event(),
                    actual_position_ticks: sample.actual_position_ticks(),
                    target_position_ticks: sample.target_position_ticks(),
                });
        let latest_terminal = self.audit.iter().rev().find_map(|fact| {
            let PhysicalMotorH2AuditKind::ControllerTerminal { tx_id, outcome } = fact.kind()
            else {
                return None;
            };
            Some((tx_id, outcome, fact.physical_history_sequence()))
        });
        let ecu_effect = match latest_terminal {
            None => PhysicalMotorH2EcuEffectEvidence::NoControllerTerminal,
            Some((tx_id, PhysicalTxTerminalOutcome::ControllerReportedSuccess, terminal_raw)) => {
                let later_status = terminal_raw.and_then(|terminal_raw| {
                    latest_status.filter(|status| status.raw_history_sequence() > terminal_raw)
                });
                match later_status {
                    Some(status) => {
                        PhysicalMotorH2EcuEffectEvidence::ControllerSuccessWithLaterStatus {
                            tx_id,
                            status,
                        }
                    }
                    None => PhysicalMotorH2EcuEffectEvidence::ControllerSuccessButNoLaterStatus {
                        tx_id,
                    },
                }
            }
            Some((tx_id, outcome, _)) => {
                PhysicalMotorH2EcuEffectEvidence::ControllerDidNotSucceed { tx_id, outcome }
            }
        };
        let concerns = snapshot
            .facts()
            .iter()
            .filter_map(|fact| diagnostic_concern(fact.append_sequence(), fact.event()))
            .collect();

        PhysicalMotorH2DiagnosticSummary {
            source: snapshot.source(),
            control_state: self.lifecycle.control_state,
            capability,
            latest_status,
            current_status: self.inspection.current_values().and(latest_status),
            ecu_effect,
            concerns,
            history_exhausted: snapshot.history_exhausted(),
        }
    }

    /// Dispatches only through the shared guarded lifecycle; no automatic retry.
    pub fn request_arm<P: PhysicalMotorH2ControlPort>(
        &mut self,
        port: &mut P,
    ) -> Result<GatewayRequestId, PhysicalMotorH2CommandError<P::Error>> {
        self.lifecycle.request_arm(port)
    }
    pub fn request_move_to<P: PhysicalMotorH2ControlPort>(
        &mut self,
        port: &mut P,
        target: StagedMotorTarget,
    ) -> Result<GatewayRequestId, PhysicalMotorH2CommandError<P::Error>> {
        self.lifecycle.request_move_to(port, target)
    }
    pub fn request_disarm<P: PhysicalMotorH2ControlPort>(
        &mut self,
        port: &mut P,
    ) -> Result<GatewayRequestId, PhysicalMotorH2CommandError<P::Error>> {
        self.lifecycle.request_disarm(port)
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

        let (next_state, kind, controller_fact) = self.lifecycle.preview_response(response)?;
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
        self.lifecycle.control_state = next_state;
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
}

#[derive(Debug)]
pub(crate) struct H2ControlLifecycle {
    pub(crate) control_state: PhysicalMotorH2ControlState,
    next_request_id: u32,
}

impl H2ControlLifecycle {
    pub(crate) fn new() -> Self {
        Self {
            control_state: PhysicalMotorH2ControlState::Disarmed,
            next_request_id: 1,
        }
    }

    /// Dispatches a correlated arm request only while the application is
    /// disarmed. A port error leaves the state unchanged and is not retried.
    pub(crate) fn request_arm<P: PhysicalMotorH2ControlPort>(
        &mut self,
        port: &mut P,
    ) -> Result<GatewayRequestId, PhysicalMotorH2CommandError<P::Error>> {
        self.require_state(PhysicalMotorH2ControlState::Disarmed)
            .map_err(PhysicalMotorH2CommandError::Session)?;
        let request_id = self
            .peek_next_request_id()
            .map_err(PhysicalMotorH2CommandError::Session)?;
        port.begin_arm(request_id)
            .map_err(PhysicalMotorH2CommandError::Port)?;
        self.consume_request_id();
        self.control_state = PhysicalMotorH2ControlState::ArmPending { request_id };
        Ok(request_id)
    }

    /// Dispatches the one staged fixture target only after the gateway granted
    /// authority. It cannot compose an arbitrary CAN frame.
    pub(crate) fn request_move_to<P: PhysicalMotorH2ControlPort>(
        &mut self,
        port: &mut P,
        target: StagedMotorTarget,
    ) -> Result<GatewayRequestId, PhysicalMotorH2CommandError<P::Error>> {
        self.require_armed()
            .map_err(PhysicalMotorH2CommandError::Session)?;
        let request_id = self
            .peek_next_request_id()
            .map_err(PhysicalMotorH2CommandError::Session)?;
        port.move_to(request_id, target)
            .map_err(PhysicalMotorH2CommandError::Port)?;
        self.consume_request_id();
        self.control_state = PhysicalMotorH2ControlState::MovePending {
            request_id,
            target_ticks: target.target_ticks(),
        };
        Ok(request_id)
    }

    /// Dispatches explicit disarm after a grant has not yet sent a command or
    /// after its single command is settled. It is never an implicit cleanup
    /// following another port error.
    pub(crate) fn request_disarm<P: PhysicalMotorH2ControlPort>(
        &mut self,
        port: &mut P,
    ) -> Result<GatewayRequestId, PhysicalMotorH2CommandError<P::Error>> {
        self.require_disarmable()
            .map_err(PhysicalMotorH2CommandError::Session)?;
        let request_id = self
            .peek_next_request_id()
            .map_err(PhysicalMotorH2CommandError::Session)?;
        port.begin_disarm(request_id)
            .map_err(PhysicalMotorH2CommandError::Port)?;
        self.consume_request_id();
        self.control_state = PhysicalMotorH2ControlState::DisarmPending { request_id };
        Ok(request_id)
    }

    /// Preview first: evidence admission must succeed before applying state.
    pub(crate) fn preview_response(
        &self,
        response: GatewayTxResponse,
    ) -> Result<
        (
            PhysicalMotorH2ControlState,
            PhysicalMotorH2AuditKind,
            Option<PhysicalGatewayEvent>,
        ),
        PhysicalMotorH2SessionError,
    > {
        let result = match response {
            GatewayTxResponse::Armed(grant) => {
                self.require_arm_pending()?;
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
                self.require_move_pending()?;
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
                self.require_move_pending()?;
                (
                    PhysicalMotorH2ControlState::CommandSettled,
                    PhysicalMotorH2AuditKind::TargetRejected {
                        reason: rejected.reason(),
                    },
                    None,
                )
            }
            GatewayTxResponse::Disarmed(_) => {
                self.require_disarm_pending()?;
                (
                    PhysicalMotorH2ControlState::Disarmed,
                    PhysicalMotorH2AuditKind::Disarmed,
                    None,
                )
            }
        };

        Ok(result)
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

    fn require_arm_pending(&self) -> Result<(), PhysicalMotorH2SessionError> {
        if matches!(
            self.control_state,
            PhysicalMotorH2ControlState::ArmPending { .. }
        ) {
            Ok(())
        } else {
            Err(PhysicalMotorH2SessionError::UnexpectedResponse {
                state: self.control_state,
            })
        }
    }

    fn require_move_pending(&self) -> Result<(), PhysicalMotorH2SessionError> {
        if matches!(
            self.control_state,
            PhysicalMotorH2ControlState::MovePending { .. }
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

    fn require_disarm_pending(&self) -> Result<(), PhysicalMotorH2SessionError> {
        if matches!(
            self.control_state,
            PhysicalMotorH2ControlState::DisarmPending { .. }
        ) {
            Ok(())
        } else {
            Err(PhysicalMotorH2SessionError::UnexpectedResponse {
                state: self.control_state,
            })
        }
    }

    fn peek_next_request_id(&self) -> Result<GatewayRequestId, PhysicalMotorH2SessionError> {
        if self.next_request_id == 0 {
            Err(PhysicalMotorH2SessionError::RequestIdExhausted)
        } else {
            Ok(GatewayRequestId::new(self.next_request_id))
        }
    }

    fn consume_request_id(&mut self) {
        self.next_request_id = self.next_request_id.checked_add(1).unwrap_or(0);
    }
}

pub(crate) fn response_metadata(response: GatewayTxResponse) -> PhysicalEventMetadata {
    match response {
        GatewayTxResponse::Armed(grant) => grant.metadata(),
        GatewayTxResponse::Accepted(accepted) => accepted.metadata(),
        GatewayTxResponse::Terminal(terminal) => terminal.metadata(),
        GatewayTxResponse::Disarmed(disarmed) => disarmed.metadata(),
        GatewayTxResponse::Rejected(rejected) => rejected.metadata(),
    }
}

fn diagnostic_concern(
    raw_history_sequence: PhysicalHistorySequence,
    event: &PhysicalGatewayEvent,
) -> Option<PhysicalMotorH2DiagnosticConcern> {
    match event {
        PhysicalGatewayEvent::DataLoss(_) => {
            Some(PhysicalMotorH2DiagnosticConcern::GatewayDataLoss {
                raw_history_sequence,
            })
        }
        PhysicalGatewayEvent::HostDataLoss(_) => {
            Some(PhysicalMotorH2DiagnosticConcern::HostDataLoss {
                raw_history_sequence,
            })
        }
        PhysicalGatewayEvent::ProtocolFault(_) => {
            Some(PhysicalMotorH2DiagnosticConcern::GatewayProtocolFault {
                raw_history_sequence,
            })
        }
        PhysicalGatewayEvent::HostProtocolFault(_) => {
            Some(PhysicalMotorH2DiagnosticConcern::HostProtocolFault {
                raw_history_sequence,
            })
        }
        PhysicalGatewayEvent::HostGatewayDisconnected(_) => {
            Some(PhysicalMotorH2DiagnosticConcern::GatewayDisconnected {
                raw_history_sequence,
            })
        }
        PhysicalGatewayEvent::HostTxTerminalResultUnknown(_) => {
            Some(PhysicalMotorH2DiagnosticConcern::TerminalOutcomeUnknown {
                raw_history_sequence,
            })
        }
        PhysicalGatewayEvent::Capabilities(_)
        | PhysicalGatewayEvent::CanFrameObserved(_)
        | PhysicalGatewayEvent::TxAccepted(_)
        | PhysicalGatewayEvent::TxTerminalResult(_)
        | PhysicalGatewayEvent::ControllerStateChanged(_)
        | PhysicalGatewayEvent::Health(_) => None,
    }
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;

    #[derive(Default)]
    struct ArmPort(Vec<GatewayRequestId>);
    impl PhysicalMotorH2ControlPort for ArmPort {
        type Error = ();
        fn begin_arm(&mut self, id: GatewayRequestId) -> Result<(), ()> {
            self.0.push(id);
            Ok(())
        }
        fn move_to(&mut self, _: GatewayRequestId, _: StagedMotorTarget) -> Result<(), ()> {
            panic!("unexpected move")
        }
        fn begin_disarm(&mut self, _: GatewayRequestId) -> Result<(), ()> {
            panic!("unexpected disarm")
        }
    }
    #[test]
    fn request_id_exhaustion_never_wraps_to_reused_id_or_dispatches() {
        let mut lifecycle = H2ControlLifecycle::new();
        lifecycle.next_request_id = u32::MAX;
        let mut port = ArmPort::default();
        assert_eq!(lifecycle.request_arm(&mut port).unwrap().value(), u32::MAX);
        // Simulate the settled/disarmed cycle without billions of requests.
        lifecycle.control_state = PhysicalMotorH2ControlState::Disarmed;
        assert_eq!(
            lifecycle.request_arm(&mut port),
            Err(PhysicalMotorH2CommandError::Session(
                PhysicalMotorH2SessionError::RequestIdExhausted
            ))
        );
        assert_eq!(port.0.len(), 1);
        assert_eq!(
            lifecycle.control_state,
            PhysicalMotorH2ControlState::Disarmed
        );
    }
}
