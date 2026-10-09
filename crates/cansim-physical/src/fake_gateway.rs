//! Deterministic in-memory gateway stream for host-adapter contract tests.
//!
//! The fake uses the real bounded v1 COBS/CRC envelope, but its small payload
//! grammar exists only to exercise the host event boundary. It is not a
//! firmware protocol specification, a serial implementation, a CAN controller,
//! or a transmit implementation. In particular, it cannot put a CAN frame on
//! a bus.

use std::collections::BTreeSet;

use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanFrameForm, CanIdentifier, CanTxId};

use crate::bench_lease::{
    BenchLease, BenchLeaseInvalidation, GatewayBootId, PhysicalChannelId, PhysicalConfigEpoch,
    PhysicalTimeUs,
};
use crate::events::{
    CanControllerState, DeviceTimestamp, DeviceTimestampProvenance, GatewayHealthState,
    HostDataLoss, HostDataLossReason, HostEventMetadata, HostGatewayDisconnected,
    HostProtocolFault, HostProtocolFaultKind, HostReceiptTimeUs, HostTxTerminalResultUnknown,
    PhysicalAdapterCapabilities, PhysicalCanFrameObserved, PhysicalControllerStateChanged,
    PhysicalDataLoss, PhysicalDataLossQuantity, PhysicalDataLossReason, PhysicalEventMetadata,
    PhysicalGatewayEvent, PhysicalGatewayHealth, PhysicalTxAccepted, PhysicalTxControllerFailure,
    PhysicalTxTerminalOutcome, PhysicalTxTerminalResult,
};
use crate::gateway_packet::{
    GatewayPacket, GatewayPacketCodec, GatewayPacketStreamDecoder, GatewayPacketType,
    GatewayProtocolVersion, GatewayRequestId,
};

const CAPABILITY_BODY_BYTES: usize = 5;
const METADATA_BYTES: usize = 33;
const CAPABILITY_CLASSIC_CAN: u8 = 1;
const CAPABILITY_CAN_FD: u8 = 2;

const EVENT_OBSERVED_CLASSIC: u8 = 1;
const EVENT_TX_ACCEPTED: u8 = 2;
const EVENT_HEALTH: u8 = 3;
const EVENT_TX_TERMINAL: u8 = 4;
const EVENT_CONTROLLER_STATE: u8 = 5;
const EVENT_GATEWAY_LOSS: u8 = 6;

/// Constructed fake data cannot represent this narrowed H1 stream item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FakeGatewayBuildError {
    /// H1's fake stream carries only Classic CAN data frames.
    NotClassicData,
    /// H1's fake stream carries only standard 11-bit identifiers.
    NotStandardIdentifier,
    /// The fake stream must retain an adapter capture point, never a virtual one.
    UnsupportedCapturePoint,
}

/// Deterministic source of gateway packets for one boot/configuration.
#[derive(Debug, Clone)]
pub struct FakeGateway {
    boot: GatewayBootId,
    configuration: PhysicalConfigEpoch,
    next_sequence: u64,
}

impl FakeGateway {
    /// Creates a Classic-CAN-only fake gateway. Its first packet has sequence zero.
    #[must_use]
    pub const fn new(boot: GatewayBootId, configuration: PhysicalConfigEpoch) -> Self {
        Self {
            boot,
            configuration,
            next_sequence: 0,
        }
    }

    /// Emits the one known H1 capability report: 500 kbit/s Classic CAN only.
    #[must_use]
    pub fn capabilities(&mut self, device_time_us: u64) -> Vec<u8> {
        let mut payload = self.metadata(device_time_us, DeviceTimestampProvenance::SoftwareReceive);
        payload.extend_from_slice(&500_000_u32.to_le_bytes());
        payload.push(CAPABILITY_CLASSIC_CAN);
        self.packet(GatewayPacketType::Capabilities, payload)
    }

    /// Emits one physical Classic-CAN observation packet without accessing CAN hardware.
    pub fn observe_classic(
        &mut self,
        device_time_us: u64,
        provenance: DeviceTimestampProvenance,
        capture_point: CanCapturePoint,
        frame: CanFrame,
    ) -> Result<Vec<u8>, FakeGatewayBuildError> {
        if frame.form() != CanFrameForm::ClassicData {
            return Err(FakeGatewayBuildError::NotClassicData);
        }
        if !frame.identifier().is_standard() {
            return Err(FakeGatewayBuildError::NotStandardIdentifier);
        }
        let capture = match capture_point {
            CanCapturePoint::AdapterBusCapture => 0,
            CanCapturePoint::AdapterLocalTxEcho => 1,
            CanCapturePoint::VirtualBusMonitor => {
                return Err(FakeGatewayBuildError::UnsupportedCapturePoint);
            }
        };
        let payload_bytes = frame.payload().expect("Classic data has a payload");
        let mut payload = self.metadata(device_time_us, provenance);
        payload.push(EVENT_OBSERVED_CLASSIC);
        payload.push(capture);
        payload.extend_from_slice(&(frame.identifier().raw() as u16).to_le_bytes());
        payload.push(payload_bytes.len() as u8);
        payload.extend_from_slice(payload_bytes);
        Ok(self.packet(GatewayPacketType::GatewayEvent, payload))
    }

    /// Emits gateway acceptance evidence for a named request. It does not send CAN.
    #[must_use]
    pub fn tx_accepted(&mut self, device_time_us: u64, tx_id: CanTxId) -> Vec<u8> {
        let mut payload = self.metadata(device_time_us, DeviceTimestampProvenance::SoftwareReceive);
        payload.push(EVENT_TX_ACCEPTED);
        payload.extend_from_slice(&tx_id.value().to_le_bytes());
        self.packet(GatewayPacketType::GatewayEvent, payload)
    }

    /// Emits one terminal controller report for an already accepted request.
    #[must_use]
    pub fn tx_terminal(
        &mut self,
        device_time_us: u64,
        tx_id: CanTxId,
        outcome: PhysicalTxTerminalOutcome,
    ) -> Vec<u8> {
        let mut payload = self.metadata(device_time_us, DeviceTimestampProvenance::SoftwareReceive);
        payload.push(EVENT_TX_TERMINAL);
        payload.extend_from_slice(&tx_id.value().to_le_bytes());
        payload.push(encode_terminal_outcome(outcome));
        self.packet(GatewayPacketType::GatewayEvent, payload)
    }

    /// Emits one reported gateway-health state.
    #[must_use]
    pub fn health(&mut self, device_time_us: u64, state: GatewayHealthState) -> Vec<u8> {
        let mut payload = self.metadata(device_time_us, DeviceTimestampProvenance::SoftwareReceive);
        payload.push(EVENT_HEALTH);
        payload.push(encode_health(state));
        self.packet(GatewayPacketType::GatewayEvent, payload)
    }

    /// Emits one controller-state report.
    #[must_use]
    pub fn controller_state(&mut self, device_time_us: u64, state: CanControllerState) -> Vec<u8> {
        let mut payload = self.metadata(device_time_us, DeviceTimestampProvenance::SoftwareReceive);
        payload.push(EVENT_CONTROLLER_STATE);
        payload.push(encode_controller_state(state));
        self.packet(GatewayPacketType::GatewayEvent, payload)
    }

    /// Advances the fake's event sequence without emitting packets.
    ///
    /// It models a stream loss for host-gap tests; it never claims a physical
    /// CAN loss count and is deliberately unavailable through production I/O.
    pub fn drop_next_event_positions(&mut self, count: u64) {
        self.next_sequence = self.next_sequence.saturating_add(count);
    }

    fn metadata(&mut self, device_time_us: u64, provenance: DeviceTimestampProvenance) -> Vec<u8> {
        let mut payload = Vec::with_capacity(METADATA_BYTES);
        payload.extend_from_slice(&self.boot.value().to_le_bytes());
        payload.extend_from_slice(&self.configuration.value().to_le_bytes());
        payload.extend_from_slice(&self.next_sequence.to_le_bytes());
        payload.extend_from_slice(&device_time_us.to_le_bytes());
        payload.push(encode_provenance(provenance));
        self.next_sequence = self.next_sequence.saturating_add(1);
        payload
    }

    fn packet(&self, packet_type: GatewayPacketType, payload: Vec<u8>) -> Vec<u8> {
        let packet = GatewayPacket::new(
            GatewayProtocolVersion::V1,
            packet_type,
            0,
            GatewayRequestId::new(0),
            payload,
        )
        .expect("the bounded fake gateway grammar fits one v1 packet");
        GatewayPacketCodec::encode(&packet)
    }
}

/// Host-side state driven entirely by caller-supplied time and fake byte chunks.
///
/// It owns no serial port and exposes no raw transmit operation. An attached
/// lease lets tests prove that disconnect/reboot invalidation reaches the same
/// policy object future adapter integration will use.
#[derive(Debug)]
pub struct FakeGatewayHost {
    adapter: AdapterId,
    channel: PhysicalChannelId,
    decoder: GatewayPacketStreamDecoder,
    last_scope: Option<crate::events::PhysicalEventScope>,
    last_sequence: Option<u64>,
    connected: bool,
    outstanding_tx: BTreeSet<CanTxId>,
    lease: Option<BenchLease>,
}

impl FakeGatewayHost {
    /// Creates a disconnected fake host with no transmit policy attached.
    #[must_use]
    pub const fn new(adapter: AdapterId, channel: PhysicalChannelId) -> Self {
        Self {
            adapter,
            channel,
            decoder: GatewayPacketStreamDecoder::new(),
            last_scope: None,
            last_sequence: None,
            connected: false,
            outstanding_tx: BTreeSet::new(),
            lease: None,
        }
    }

    /// Creates a fake host with a policy object whose invalidation is observable.
    #[must_use]
    pub fn with_lease(adapter: AdapterId, channel: PhysicalChannelId, lease: BenchLease) -> Self {
        let mut host = Self::new(adapter, channel);
        host.lease = Some(lease);
        host
    }

    /// Consumes arbitrary byte fragments and produces only validated typed facts.
    ///
    /// Packet/envelope and fake-payload failures become host protocol faults.
    /// They cannot create observations, acceptance evidence, or transmission.
    #[must_use]
    pub fn receive_bytes(
        &mut self,
        host_received_at: HostReceiptTimeUs,
        bytes: &[u8],
    ) -> Vec<PhysicalGatewayEvent> {
        let mut events = Vec::new();
        for packet in self.decoder.push(bytes) {
            match packet {
                Ok(packet) => {
                    match parse_packet(packet, self.adapter, self.channel, host_received_at) {
                        Ok(parsed) => events.extend(self.accept(parsed, host_received_at)),
                        Err(()) => events.push(self.host_protocol_fault(host_received_at)),
                    }
                }
                Err(_) => events.push(self.host_protocol_fault(host_received_at)),
            }
        }
        events
    }

    /// Models a host-observed disconnect. Pending accepted TX results become
    /// host-originated unknowns and the optional lease is invalidated.
    #[must_use]
    pub fn disconnect(&mut self, host_observed_at: HostReceiptTimeUs) -> Vec<PhysicalGatewayEvent> {
        self.decoder.reset();
        if !self.connected {
            return Vec::new();
        }
        self.connected = false;
        self.invalidate_lease(BenchLeaseInvalidation::Disconnect);
        let mut output = vec![PhysicalGatewayEvent::HostGatewayDisconnected(
            HostGatewayDisconnected::new(HostEventMetadata::new(self.last_scope, host_observed_at)),
        )];
        output.extend(self.pending_unknown(host_observed_at));
        output
    }

    /// Returns why an attached test lease was invalidated, if any.
    #[must_use]
    pub fn lease_invalidation(&self) -> Option<BenchLeaseInvalidation> {
        self.lease
            .as_ref()
            .and_then(BenchLease::invalidation_reason)
    }

    fn accept(
        &mut self,
        parsed: ParsedPacket,
        received_at: HostReceiptTimeUs,
    ) -> Vec<PhysicalGatewayEvent> {
        match parsed {
            ParsedPacket::Capabilities {
                metadata,
                bitrate,
                flags,
            } => self.accept_capabilities(metadata, bitrate, flags, received_at),
            ParsedPacket::GatewayEvent { metadata, event } => {
                if !self.connected || self.last_scope != Some(metadata.scope()) {
                    return vec![self.host_protocol_fault(received_at)];
                }
                let Ok(mut output) = self.sequence_loss_before(metadata, received_at) else {
                    return vec![self.host_protocol_fault(received_at)];
                };
                match event.into_physical(metadata) {
                    Ok(event) => {
                        if let PhysicalGatewayEvent::TxAccepted(accepted) = event {
                            self.outstanding_tx.insert(accepted.tx_id());
                            output.push(PhysicalGatewayEvent::TxAccepted(accepted));
                        } else if let PhysicalGatewayEvent::TxTerminalResult(result) = event {
                            self.outstanding_tx.remove(&result.tx_id());
                            output.push(PhysicalGatewayEvent::TxTerminalResult(result));
                        } else {
                            if matches!(
                                &event,
                                PhysicalGatewayEvent::ControllerStateChanged(controller)
                                    if controller.state() == CanControllerState::BusOff
                            ) || matches!(
                                &event,
                                PhysicalGatewayEvent::Health(health)
                                    if health.state() == GatewayHealthState::Faulted
                            ) {
                                self.invalidate_lease(BenchLeaseInvalidation::ControllerFault);
                            }
                            output.push(event);
                        }
                    }
                    Err(()) => output.push(self.host_protocol_fault(received_at)),
                }
                output
            }
        }
    }

    fn accept_capabilities(
        &mut self,
        metadata: PhysicalEventMetadata,
        bitrate: u32,
        flags: u8,
        received_at: HostReceiptTimeUs,
    ) -> Vec<PhysicalGatewayEvent> {
        let new_scope = metadata.scope();
        let supports_classic = flags & CAPABILITY_CLASSIC_CAN != 0;
        let supports_fd = flags & CAPABILITY_CAN_FD != 0;
        if flags & !(CAPABILITY_CLASSIC_CAN | CAPABILITY_CAN_FD) != 0 {
            return vec![self.host_protocol_fault(received_at)];
        }
        let Ok(capabilities) =
            PhysicalAdapterCapabilities::new(metadata, bitrate, supports_classic, supports_fd)
        else {
            return vec![self.host_protocol_fault(received_at)];
        };

        let mut output = Vec::new();
        if let Some(previous) = self.last_scope {
            if previous.boot() != new_scope.boot() {
                output.extend(
                    self.transition_loss(received_at, BenchLeaseInvalidation::GatewayReboot),
                );
                self.last_sequence = None;
            } else if previous.configuration() > new_scope.configuration() {
                return vec![self.host_protocol_fault(received_at)];
            } else if previous.configuration() != new_scope.configuration() {
                // A configuration change is a lifecycle boundary, not a new
                // boot. It must retain one monotonic gateway stream; reject a
                // reset/backward packet before it can invalidate authority or
                // turn a pending TX result into an invented unknown.
                if !self.sequence_advances(metadata) {
                    return vec![self.host_protocol_fault(received_at)];
                }
                output.extend(
                    self.transition_loss(received_at, BenchLeaseInvalidation::ConfigurationChanged),
                );
            }
        }
        let Ok(sequence_evidence) = self.sequence_loss_before(metadata, received_at) else {
            output.push(self.host_protocol_fault(received_at));
            return output;
        };
        output.extend(sequence_evidence);
        self.last_scope = Some(new_scope);
        self.connected = true;
        output.push(PhysicalGatewayEvent::Capabilities(capabilities));
        output
    }

    fn sequence_advances(&self, metadata: PhysicalEventMetadata) -> bool {
        self.last_sequence
            .is_none_or(|previous| metadata.stream_sequence().value() > previous)
    }

    fn transition_loss(
        &mut self,
        received_at: HostReceiptTimeUs,
        reason: BenchLeaseInvalidation,
    ) -> Vec<PhysicalGatewayEvent> {
        self.connected = false;
        self.invalidate_lease(reason);
        self.pending_unknown(received_at)
    }

    fn invalidate_lease(&mut self, reason: BenchLeaseInvalidation) {
        if let Some(lease) = &mut self.lease {
            lease.invalidate(reason);
        }
    }

    fn pending_unknown(&mut self, observed_at: HostReceiptTimeUs) -> Vec<PhysicalGatewayEvent> {
        let metadata = HostEventMetadata::new(self.last_scope, observed_at);
        std::mem::take(&mut self.outstanding_tx)
            .into_iter()
            .map(|tx_id| {
                PhysicalGatewayEvent::HostTxTerminalResultUnknown(HostTxTerminalResultUnknown::new(
                    metadata, tx_id,
                ))
            })
            .collect()
    }

    fn sequence_loss_before(
        &mut self,
        metadata: PhysicalEventMetadata,
        observed_at: HostReceiptTimeUs,
    ) -> Result<Vec<PhysicalGatewayEvent>, ()> {
        let sequence = metadata.stream_sequence().value();
        let mut output = Vec::new();
        if let Some(previous) = self.last_sequence {
            if sequence > previous.saturating_add(1) {
                let quantity = sequence - previous - 1;
                let quantity = u32::try_from(quantity)
                    .map(PhysicalDataLossQuantity::Exact)
                    .unwrap_or(PhysicalDataLossQuantity::Unknown);
                let loss = HostDataLoss::new(
                    HostEventMetadata::new(self.last_scope, observed_at),
                    quantity,
                    HostDataLossReason::GatewaySequenceGap,
                )
                .expect("a strictly positive sequence gap is valid loss evidence");
                output.push(PhysicalGatewayEvent::HostDataLoss(loss));
            } else if sequence <= previous {
                return Err(());
            }
        }
        self.last_sequence = Some(sequence);
        Ok(output)
    }

    fn host_protocol_fault(&self, observed_at: HostReceiptTimeUs) -> PhysicalGatewayEvent {
        PhysicalGatewayEvent::HostProtocolFault(HostProtocolFault::new(
            HostEventMetadata::new(self.last_scope, observed_at),
            HostProtocolFaultKind::CorruptPacket,
        ))
    }
}

#[derive(Debug)]
enum ParsedPacket {
    Capabilities {
        metadata: PhysicalEventMetadata,
        bitrate: u32,
        flags: u8,
    },
    GatewayEvent {
        metadata: PhysicalEventMetadata,
        event: ParsedGatewayEvent,
    },
}

#[derive(Debug)]
enum ParsedGatewayEvent {
    ObservedClassic {
        capture_point: CanCapturePoint,
        frame: CanFrame,
    },
    TxAccepted(CanTxId),
    TxTerminal {
        tx_id: CanTxId,
        outcome: PhysicalTxTerminalOutcome,
    },
    Health(GatewayHealthState),
    ControllerState(CanControllerState),
    DataLoss(PhysicalDataLossQuantity),
}

impl ParsedGatewayEvent {
    fn into_physical(self, metadata: PhysicalEventMetadata) -> Result<PhysicalGatewayEvent, ()> {
        match self {
            Self::ObservedClassic {
                capture_point,
                frame,
            } => PhysicalCanFrameObserved::new(metadata, capture_point, frame)
                .map(PhysicalGatewayEvent::CanFrameObserved)
                .map_err(|_| ()),
            Self::TxAccepted(tx_id) => Ok(PhysicalGatewayEvent::TxAccepted(
                PhysicalTxAccepted::new(metadata, tx_id),
            )),
            Self::TxTerminal { tx_id, outcome } => Ok(PhysicalGatewayEvent::TxTerminalResult(
                PhysicalTxTerminalResult::new(metadata, tx_id, outcome),
            )),
            Self::Health(state) => Ok(PhysicalGatewayEvent::Health(PhysicalGatewayHealth::new(
                metadata, state,
            ))),
            Self::ControllerState(state) => Ok(PhysicalGatewayEvent::ControllerStateChanged(
                PhysicalControllerStateChanged::new(metadata, state),
            )),
            Self::DataLoss(quantity) => {
                PhysicalDataLoss::new(metadata, quantity, PhysicalDataLossReason::ReceiveOverflow)
                    .map(PhysicalGatewayEvent::DataLoss)
                    .map_err(|_| ())
            }
        }
    }
}

fn parse_packet(
    packet: GatewayPacket,
    adapter: AdapterId,
    channel: PhysicalChannelId,
    received_at: HostReceiptTimeUs,
) -> Result<ParsedPacket, ()> {
    if packet.request_id() != GatewayRequestId::new(0) {
        return Err(());
    }
    let (metadata, body) = parse_metadata(packet.payload(), adapter, channel, received_at)?;
    match packet.packet_type() {
        GatewayPacketType::Capabilities if body.len() == CAPABILITY_BODY_BYTES => {
            Ok(ParsedPacket::Capabilities {
                metadata,
                bitrate: u32::from_le_bytes(body[..4].try_into().map_err(|_| ())?),
                flags: body[4],
            })
        }
        GatewayPacketType::GatewayEvent => Ok(ParsedPacket::GatewayEvent {
            metadata,
            event: parse_event(body)?,
        }),
        GatewayPacketType::CapabilityRequest
        | GatewayPacketType::TxRequest
        | GatewayPacketType::TxResult => Err(()),
        GatewayPacketType::Capabilities => Err(()),
    }
}

fn parse_metadata(
    payload: &[u8],
    adapter: AdapterId,
    channel: PhysicalChannelId,
    received_at: HostReceiptTimeUs,
) -> Result<(PhysicalEventMetadata, &[u8]), ()> {
    if payload.len() < METADATA_BYTES {
        return Err(());
    }
    let boot = u64::from_le_bytes(payload[0..8].try_into().map_err(|_| ())?);
    let configuration = u64::from_le_bytes(payload[8..16].try_into().map_err(|_| ())?);
    let sequence = u64::from_le_bytes(payload[16..24].try_into().map_err(|_| ())?);
    let device_time = u64::from_le_bytes(payload[24..32].try_into().map_err(|_| ())?);
    let provenance = decode_provenance(payload[32])?;
    // Adapter and channel are host-selected context, deliberately not data a
    // gateway may forge through a packet payload.
    Ok((
        PhysicalEventMetadata::new(
            adapter,
            channel,
            GatewayBootId::new(boot),
            PhysicalConfigEpoch::new(configuration),
            crate::events::GatewayStreamSequence::new(sequence),
            DeviceTimestamp::new(PhysicalTimeUs::new(device_time), provenance),
            received_at,
        ),
        &payload[METADATA_BYTES..],
    ))
}

fn parse_event(body: &[u8]) -> Result<ParsedGatewayEvent, ()> {
    let Some((&kind, body)) = body.split_first() else {
        return Err(());
    };
    match kind {
        EVENT_OBSERVED_CLASSIC => {
            if body.len() < 4 {
                return Err(());
            }
            let capture_point = match body[0] {
                0 => CanCapturePoint::AdapterBusCapture,
                1 => CanCapturePoint::AdapterLocalTxEcho,
                _ => return Err(()),
            };
            let identifier = CanIdentifier::standard(u32::from(u16::from_le_bytes(
                body[1..3].try_into().map_err(|_| ())?,
            )))
            .map_err(|_| ())?;
            let dlc = usize::from(body[3]);
            if dlc > 8 || body.len() != 4 + dlc {
                return Err(());
            }
            let frame = CanFrame::classic_data(identifier, &body[4..]).map_err(|_| ())?;
            Ok(ParsedGatewayEvent::ObservedClassic {
                capture_point,
                frame,
            })
        }
        EVENT_TX_ACCEPTED if body.len() == 8 => Ok(ParsedGatewayEvent::TxAccepted(CanTxId::new(
            u64::from_le_bytes(body.try_into().map_err(|_| ())?),
        ))),
        EVENT_TX_TERMINAL if body.len() == 9 => Ok(ParsedGatewayEvent::TxTerminal {
            tx_id: CanTxId::new(u64::from_le_bytes(body[..8].try_into().map_err(|_| ())?)),
            outcome: decode_terminal_outcome(body[8])?,
        }),
        EVENT_HEALTH if body.len() == 1 => Ok(ParsedGatewayEvent::Health(decode_health(body[0])?)),
        EVENT_CONTROLLER_STATE if body.len() == 1 => Ok(ParsedGatewayEvent::ControllerState(
            decode_controller_state(body[0])?,
        )),
        EVENT_GATEWAY_LOSS if body.len() == 5 => {
            let quantity = match body[0] {
                0 => PhysicalDataLossQuantity::Exact(u32::from_le_bytes(
                    body[1..5].try_into().map_err(|_| ())?,
                )),
                1 if body[1..].iter().all(|&byte| byte == 0) => PhysicalDataLossQuantity::Unknown,
                _ => return Err(()),
            };
            if matches!(quantity, PhysicalDataLossQuantity::Exact(0)) {
                return Err(());
            }
            Ok(ParsedGatewayEvent::DataLoss(quantity))
        }
        _ => Err(()),
    }
}

fn encode_provenance(provenance: DeviceTimestampProvenance) -> u8 {
    match provenance {
        DeviceTimestampProvenance::SoftwareReceive => 0,
        DeviceTimestampProvenance::HardwareCapture => 1,
    }
}

fn decode_provenance(value: u8) -> Result<DeviceTimestampProvenance, ()> {
    match value {
        0 => Ok(DeviceTimestampProvenance::SoftwareReceive),
        1 => Ok(DeviceTimestampProvenance::HardwareCapture),
        _ => Err(()),
    }
}

fn encode_health(state: GatewayHealthState) -> u8 {
    match state {
        GatewayHealthState::Ready => 0,
        GatewayHealthState::Degraded => 1,
        GatewayHealthState::Faulted => 2,
    }
}

fn decode_health(value: u8) -> Result<GatewayHealthState, ()> {
    match value {
        0 => Ok(GatewayHealthState::Ready),
        1 => Ok(GatewayHealthState::Degraded),
        2 => Ok(GatewayHealthState::Faulted),
        _ => Err(()),
    }
}

fn encode_controller_state(state: CanControllerState) -> u8 {
    match state {
        CanControllerState::Stopped => 0,
        CanControllerState::Running => 1,
        CanControllerState::ErrorPassive => 2,
        CanControllerState::BusOff => 3,
    }
}

fn decode_controller_state(value: u8) -> Result<CanControllerState, ()> {
    match value {
        0 => Ok(CanControllerState::Stopped),
        1 => Ok(CanControllerState::Running),
        2 => Ok(CanControllerState::ErrorPassive),
        3 => Ok(CanControllerState::BusOff),
        _ => Err(()),
    }
}

fn encode_terminal_outcome(outcome: PhysicalTxTerminalOutcome) -> u8 {
    match outcome {
        PhysicalTxTerminalOutcome::ControllerReportedSuccess => 0,
        PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::ArbitrationLost,
        ) => 1,
        PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::NoAcknowledgement,
        ) => 2,
        PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::BusOff,
        ) => 3,
        PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::ControllerError,
        ) => 4,
        PhysicalTxTerminalOutcome::Unknown => 5,
    }
}

fn decode_terminal_outcome(value: u8) -> Result<PhysicalTxTerminalOutcome, ()> {
    match value {
        0 => Ok(PhysicalTxTerminalOutcome::ControllerReportedSuccess),
        1 => Ok(PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::ArbitrationLost,
        )),
        2 => Ok(PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::NoAcknowledgement,
        )),
        3 => Ok(PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::BusOff,
        )),
        4 => Ok(PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::ControllerError,
        )),
        5 => Ok(PhysicalTxTerminalOutcome::Unknown),
        _ => Err(()),
    }
}
