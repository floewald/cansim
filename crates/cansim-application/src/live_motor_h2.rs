//! Incremental fixture control state independent of evictable display history.
use crate::physical_motor_h2::{H2ControlLifecycle, response_metadata};
use crate::{
    LivePhysicalFeed, LivePhysicalFeedCursor, LivePhysicalFeedError, LivePhysicalFeedId,
    LivePhysicalFeedPage, LivePhysicalFeedReference, PhysicalMotorH2CommandError,
    PhysicalMotorH2ControlPort, PhysicalMotorH2ControlState, PhysicalMotorH2SessionError,
    StagedMotorTarget,
};
use cansim_core::CanFrameForm;
use cansim_physical::{
    CanControllerState, GatewayHealthState, GatewayRequestId, GatewayTxResponse,
    PhysicalAdapterCapabilities, PhysicalEventMetadata, PhysicalEventScope, PhysicalGatewayEvent,
    PhysicalHistorySource, PhysicalTxControllerFailure, PhysicalTxTerminalOutcome,
    PhysicalTxTerminalResult,
};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

pub const MAX_LIVE_MOTOR_H2_RESPONSES: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveMotorH2Fault {
    SourceDiscontinuity,
    ScopeMismatch,
    ScopeChanged,
    Transport(String),
    Admission(LivePhysicalFeedError),
    Control(PhysicalMotorH2SessionError),
    DispatchFailed,
    AuditSequenceExhausted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveMotorH2StateError {
    InvalidResponseCapacity,
    Feed(LivePhysicalFeedError),
    Control(PhysicalMotorH2SessionError),
    ScopeMismatch,
    AuditSequenceExhausted,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveMotorH2CommandError<E> {
    FaultLatched,
    MissingCapability,
    UnsupportedCapability,
    Command(PhysicalMotorH2CommandError<E>),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveMotorH2Status {
    pub reference: LivePhysicalFeedReference,
    pub metadata: PhysicalEventMetadata,
    pub actual_position_ticks: u16,
    pub target_position_ticks: u16,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveMotorH2Terminal {
    pub reference: LivePhysicalFeedReference,
    pub result: PhysicalTxTerminalResult,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveMotorH2Response {
    pub sequence: u64,
    pub response: GatewayTxResponse,
    pub raw_reference: Option<LivePhysicalFeedReference>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveMotorH2Snapshot {
    pub session: LivePhysicalFeedId,
    pub control_state: PhysicalMotorH2ControlState,
    pub capability: Option<(LivePhysicalFeedReference, PhysicalAdapterCapabilities)>,
    pub latest_status: Option<LiveMotorH2Status>,
    pub current_status: Option<LiveMotorH2Status>,
    pub latest_terminal: Option<LiveMotorH2Terminal>,
    pub fault: Option<LiveMotorH2Fault>,
    pub responses: Vec<LiveMotorH2Response>,
    pub omitted_responses: u64,
}
/// Constant-size authority key. Raw/status updates and response history do not
/// invalidate queued intent, but intermediate authority transitions must do so.
#[derive(PartialEq, Eq)]
pub(crate) struct LiveMotorH2Authority {
    control: PhysicalMotorH2ControlState,
    capability: Option<(PhysicalEventScope, u32, bool, bool)>,
    faulted: bool,
}
impl LiveMotorH2Authority {
    fn new(
        control: PhysicalMotorH2ControlState,
        capability: Option<PhysicalAdapterCapabilities>,
        faulted: bool,
    ) -> Self {
        Self {
            control,
            capability: capability.map(|cap| {
                (
                    cap.metadata().scope(),
                    cap.nominal_bitrate(),
                    cap.supports_classic_can(),
                    cap.supports_can_fd(),
                )
            }),
            faulted,
        }
    }
}
impl LiveMotorH2Snapshot {
    pub(crate) fn authority(&self) -> LiveMotorH2Authority {
        LiveMotorH2Authority::new(
            self.control_state,
            self.capability.map(|(_, cap)| cap),
            self.fault.is_some(),
        )
    }
}
/// Application state for one validated H2 source. Display eviction never clears
/// authority, capabilities, or the first fault. This is not a recording writer.
pub struct LiveMotorH2State {
    feed: Arc<Mutex<LivePhysicalFeed>>,
    session: LivePhysicalFeedId,
    lifecycle: H2ControlLifecycle,
    response_capacity: usize,
    responses: VecDeque<LiveMotorH2Response>,
    next_response: u64,
    scope: Option<PhysicalEventScope>,
    capability: Option<(LivePhysicalFeedReference, PhysicalAdapterCapabilities)>,
    latest_status: Option<LiveMotorH2Status>,
    latest_terminal: Option<LiveMotorH2Terminal>,
    fault: Option<LiveMotorH2Fault>,
}
impl LiveMotorH2State {
    pub(crate) fn authority(&self) -> LiveMotorH2Authority {
        LiveMotorH2Authority::new(
            self.lifecycle.control_state,
            self.capability.map(|(_, cap)| cap),
            self.fault.is_some(),
        )
    }
    pub fn new(
        source: PhysicalHistorySource,
        raw_capacity: usize,
        response_capacity: usize,
    ) -> Result<Self, LiveMotorH2StateError> {
        if !(1..=MAX_LIVE_MOTOR_H2_RESPONSES).contains(&response_capacity) {
            return Err(LiveMotorH2StateError::InvalidResponseCapacity);
        }
        let feed =
            LivePhysicalFeed::new(source, raw_capacity).map_err(LiveMotorH2StateError::Feed)?;
        let session = feed.id();
        Ok(Self {
            feed: Arc::new(Mutex::new(feed)),
            session,
            lifecycle: H2ControlLifecycle::new(),
            response_capacity,
            responses: VecDeque::with_capacity(response_capacity),
            next_response: 1,
            scope: None,
            capability: None,
            latest_status: None,
            latest_terminal: None,
            fault: None,
        })
    }
    pub fn page(
        &self,
        cursor: Option<LivePhysicalFeedCursor>,
        limit: usize,
    ) -> Result<LivePhysicalFeedPage, LivePhysicalFeedError> {
        self.reader().page(cursor, limit)
    }
    /// Passive raw reader, with no command or publication capability. Only the
    /// bounded cache lock is shared, never transport or lifecycle ownership.
    pub fn reader(&self) -> LiveMotorH2Reader {
        LiveMotorH2Reader(self.feed.clone())
    }
    /// Passive bounded snapshot. Current means continuity-valid, not fresh by
    /// wall clock, measured servo feedback, or proof of command-caused motion.
    pub fn snapshot(&self) -> LiveMotorH2Snapshot {
        LiveMotorH2Snapshot {
            session: self.session,
            control_state: self.lifecycle.control_state,
            capability: self.capability,
            latest_status: self.latest_status,
            current_status: if self.fault.is_none() {
                self.latest_status
            } else {
                None
            },
            latest_terminal: self.latest_terminal,
            fault: self.fault.clone(),
            responses: self.responses.iter().copied().collect(),
            omitted_responses: self.next_response - 1 - self.responses.len() as u64,
        }
    }
    /// Accepts already adapter-validated facts, not arbitrary wire packets.
    /// Sequence grammar and host/gateway clock domains stay in the adapter.
    pub fn ingest_gateway_event(
        &mut self,
        event: PhysicalGatewayEvent,
    ) -> Result<LivePhysicalFeedReference, LiveMotorH2StateError> {
        let scope = event.gateway_metadata().map(|metadata| metadata.scope());
        let capability = match &event {
            PhysicalGatewayEvent::Capabilities(cap) => Some(*cap),
            _ => None,
        };
        let status = match &event {
            PhysicalGatewayEvent::CanFrameObserved(observed)
                if observed.frame().form() == CanFrameForm::ClassicData =>
            {
                cansim_motor_target_v1::decode_motor_status(observed.frame())
                    .ok()
                    .map(|status| {
                        (
                            observed.metadata(),
                            status.actual_position_ticks(),
                            status.target_position_ticks(),
                        )
                    })
            }
            _ => None,
        };
        // Ordinary report variants can carry adverse values. Healthy tail
        // reports must not clear these faults after their raw rows are evicted.
        let discontinuity = matches!(
            &event,
            PhysicalGatewayEvent::DataLoss(_)
                | PhysicalGatewayEvent::ProtocolFault(_)
                | PhysicalGatewayEvent::HostDataLoss(_)
                | PhysicalGatewayEvent::HostProtocolFault(_)
                | PhysicalGatewayEvent::HostGatewayDisconnected(_)
                | PhysicalGatewayEvent::HostTxTerminalResultUnknown(_)
        ) || matches!(&event, PhysicalGatewayEvent::Health(health) if health.state() == GatewayHealthState::Faulted)
            || matches!(&event, PhysicalGatewayEvent::ControllerStateChanged(controller) if controller.state() == CanControllerState::BusOff)
            || matches!(&event, PhysicalGatewayEvent::TxTerminalResult(result) if matches!(result.outcome(), PhysicalTxTerminalOutcome::Unknown | PhysicalTxTerminalOutcome::ControllerReportedFailure(PhysicalTxControllerFailure::BusOff)));
        // Admission first: a foreign source must never replace known capability
        // or status. Refusal still latches a concern rather than failing silently.
        let admitted = self
            .feed
            .lock()
            .map_err(|_| LivePhysicalFeedError::Poisoned)
            .and_then(|mut feed| feed.publish(event));
        let reference = admitted.map_err(|error| {
            self.latch(LiveMotorH2Fault::Admission(error));
            LiveMotorH2StateError::Feed(error)
        })?;
        if let Some(scope) = scope {
            if self.scope.is_some_and(|previous| previous != scope) {
                self.latch(LiveMotorH2Fault::ScopeChanged);
            }
            self.scope = Some(scope);
        }
        if discontinuity {
            self.latch(LiveMotorH2Fault::SourceDiscontinuity);
        }
        if let Some(cap) = capability {
            self.capability = Some((reference, cap));
        }
        if let Some((metadata, actual_position_ticks, target_position_ticks)) = status {
            self.latest_status = Some(LiveMotorH2Status {
                reference,
                metadata,
                actual_position_ticks,
                target_position_ticks,
            });
        }
        Ok(reference)
    }
    pub fn ingest_control_response(
        &mut self,
        response: GatewayTxResponse,
    ) -> Result<LiveMotorH2Response, LiveMotorH2StateError> {
        if self.scope != Some(response_metadata(response).scope()) {
            self.latch(LiveMotorH2Fault::ScopeMismatch);
            return Err(LiveMotorH2StateError::ScopeMismatch);
        }
        let (state, _, physical) = self.lifecycle.preview_response(response).map_err(|error| {
            self.latch(LiveMotorH2Fault::Control(error));
            LiveMotorH2StateError::Control(error)
        })?;
        let next = self.next_response.checked_add(1).ok_or_else(|| {
            self.latch(LiveMotorH2Fault::AuditSequenceExhausted);
            LiveMotorH2StateError::AuditSequenceExhausted
        })?;
        let raw_reference = physical
            .map(|fact| self.ingest_gateway_event(fact))
            .transpose()?;
        // No lifecycle transition until its canonical raw evidence is admitted.
        let fact = LiveMotorH2Response {
            sequence: self.next_response,
            response,
            raw_reference,
        };
        if let (GatewayTxResponse::Terminal(result), Some(reference)) = (response, raw_reference) {
            self.latest_terminal = Some(LiveMotorH2Terminal { reference, result });
        }
        if self.responses.len() == self.response_capacity {
            self.responses.pop_front();
        }
        self.responses.push_back(fact);
        self.next_response = next;
        self.lifecycle.control_state = state;
        Ok(fact)
    }
    pub fn note_transport_failure(&mut self, detail: &str) {
        let mut end = detail.len().min(1024);
        while !detail.is_char_boundary(end) {
            end -= 1;
        }
        self.latch(LiveMotorH2Fault::Transport(detail[..end].to_owned()));
    }
    pub fn request_arm<P: PhysicalMotorH2ControlPort>(
        &mut self,
        port: &mut P,
    ) -> Result<GatewayRequestId, LiveMotorH2CommandError<P::Error>> {
        self.require_capability()?;
        let result = self.lifecycle.request_arm(port);
        self.command_result(result)
    }
    pub fn request_move_to<P: PhysicalMotorH2ControlPort>(
        &mut self,
        port: &mut P,
        target: StagedMotorTarget,
    ) -> Result<GatewayRequestId, LiveMotorH2CommandError<P::Error>> {
        self.require_capability()?;
        let result = self.lifecycle.request_move_to(port, target);
        self.command_result(result)
    }
    /// A latched observation fault blocks new actuation, not protocol-valid
    /// explicit disarm. Disarm acknowledgement is not physical stop evidence.
    pub fn request_disarm<P: PhysicalMotorH2ControlPort>(
        &mut self,
        port: &mut P,
    ) -> Result<GatewayRequestId, LiveMotorH2CommandError<P::Error>> {
        let result = self.lifecycle.request_disarm(port);
        self.command_result(result)
    }
    fn require_capability<E>(&self) -> Result<(), LiveMotorH2CommandError<E>> {
        if self.fault.is_some() {
            return Err(LiveMotorH2CommandError::FaultLatched);
        }
        let (_, cap) = self
            .capability
            .ok_or(LiveMotorH2CommandError::MissingCapability)?;
        if !cap.supports_classic_can() || cap.nominal_bitrate() != 500_000 {
            return Err(LiveMotorH2CommandError::UnsupportedCapability);
        }
        Ok(())
    }
    fn command_result<E>(
        &mut self,
        result: Result<GatewayRequestId, PhysicalMotorH2CommandError<E>>,
    ) -> Result<GatewayRequestId, LiveMotorH2CommandError<E>> {
        if matches!(&result, Err(PhysicalMotorH2CommandError::Port(_))) {
            self.latch(LiveMotorH2Fault::DispatchFailed);
        }
        result.map_err(LiveMotorH2CommandError::Command)
    }
    fn latch(&mut self, fault: LiveMotorH2Fault) {
        if self.fault.is_none() {
            self.fault = Some(fault);
        }
    }
}

#[derive(Clone)]
pub struct LiveMotorH2Reader(Arc<Mutex<LivePhysicalFeed>>);
impl LiveMotorH2Reader {
    pub fn page(
        &self,
        cursor: Option<LivePhysicalFeedCursor>,
        limit: usize,
    ) -> Result<LivePhysicalFeedPage, LivePhysicalFeedError> {
        self.0
            .lock()
            .map_err(|_| LivePhysicalFeedError::Poisoned)?
            .page(cursor, limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_core::{AdapterId, CanTxId};
    use cansim_physical::{
        DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence,
        HostReceiptTimeUs, PhysicalChannelId, PhysicalConfigEpoch, PhysicalTimeUs,
        PhysicalTxAccepted,
    };

    #[test]
    fn audit_sequence_exhaustion_refuses_before_raw_or_control_mutation() {
        let adapter = AdapterId::new(1);
        let channel = PhysicalChannelId::new(0);
        let metadata = PhysicalEventMetadata::new(
            adapter,
            channel,
            GatewayBootId::new(1),
            PhysicalConfigEpoch::new(1),
            GatewayStreamSequence::new(1),
            DeviceTimestamp::new(
                PhysicalTimeUs::new(1),
                DeviceTimestampProvenance::SoftwareReceive,
            ),
            HostReceiptTimeUs::new(1),
        );
        let mut state = LiveMotorH2State::new(
            PhysicalHistorySource::FakeGatewayTest { adapter, channel },
            1,
            1,
        )
        .unwrap();
        state.scope = Some(metadata.scope());
        state.next_response = u64::MAX;
        state.lifecycle.control_state = PhysicalMotorH2ControlState::MovePending {
            request_id: GatewayRequestId::new(1),
            target_ticks: 725,
        };
        let response =
            GatewayTxResponse::Accepted(PhysicalTxAccepted::new(metadata, CanTxId::new(1)));
        assert_eq!(
            state.ingest_control_response(response),
            Err(LiveMotorH2StateError::AuditSequenceExhausted)
        );
        assert!(state.responses.is_empty());
        assert!(state.page(None, 1).unwrap().rows.is_empty());
        assert!(matches!(
            state.lifecycle.control_state,
            PhysicalMotorH2ControlState::MovePending { .. }
        ));
        assert_eq!(state.fault, Some(LiveMotorH2Fault::AuditSequenceExhausted));
    }
}
