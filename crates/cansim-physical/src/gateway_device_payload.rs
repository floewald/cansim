//! Strict receive-side H1.4a payload mapping above the COBS/CRC envelope.
//!
//! This checkpoint maps one correlated receive-only gateway session. It has no
//! serial I/O, arm/grant, or CAN transmit operation.

use std::fmt;

use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier};

use crate::{
    CanControllerState, DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId,
    GatewayHealthState, GatewayPacket, GatewayPacketCodec, GatewayPacketDecodeError,
    GatewayPacketStreamDecoder, GatewayPacketType, GatewayProtocolVersion, GatewayRequestId,
    GatewayStreamSequence, HostDataLoss, HostDataLossReason, HostEventMetadata, HostProtocolFault,
    HostProtocolFaultKind, HostReceiptTimeUs, PhysicalAdapterCapabilities,
    PhysicalCanFrameObserved, PhysicalChannelId, PhysicalConfigEpoch,
    PhysicalControllerStateChanged, PhysicalDataLoss, PhysicalDataLossQuantity,
    PhysicalDataLossReason, PhysicalEventMetadata, PhysicalEventScope, PhysicalGatewayEvent,
    PhysicalGatewayHealth, PhysicalTimeUs,
};

pub(crate) const METADATA_BYTES: usize = 33;
const CAPABILITY_BODY_BYTES: usize = 5;
const CAPABILITY_CLASSIC: u8 = 1;
const EVENT_OBSERVED_CLASSIC: u8 = 1;
const EVENT_HEALTH: u8 = 3;
const EVENT_CONTROLLER_STATE: u8 = 5;
const EVENT_GATEWAY_LOSS: u8 = 6;

/// Host-side state for one receive-only H1.4a gateway session.
///
/// It owns neither a serial device nor a CAN controller. Callers provide one
/// already envelope-validated packet at a time and retain ownership of retry,
/// timeout, reconnect, and byte-stream resynchronization. This state ensures
/// that an unsolicited event cannot establish source scope and that a gap in
/// gateway ordering becomes explicit host evidence before later facts are used.
#[derive(Debug)]
pub struct GatewayReceiveSession {
    adapter: AdapterId,
    channel: PhysicalChannelId,
    outstanding_capability_request: Option<GatewayRequestId>,
    last_scope: Option<PhysicalEventScope>,
    last_sequence: Option<u64>,
}

impl GatewayReceiveSession {
    /// Creates an unestablished receive-only session for one host-selected
    /// adapter/channel. Gateway payloads can never override that selection.
    #[must_use]
    pub const fn new(adapter: AdapterId, channel: PhysicalChannelId) -> Self {
        Self {
            adapter,
            channel,
            outstanding_capability_request: None,
            last_scope: None,
            last_sequence: None,
        }
    }

    /// Builds and records the sole outstanding capability request.
    ///
    /// The returned packet is only protocol data. Sending it over a port is a
    /// separate adapter responsibility and cannot transmit a CAN frame.
    pub fn begin_capabilities(
        &mut self,
        request_id: GatewayRequestId,
    ) -> Result<GatewayPacket, GatewayDevicePayloadError> {
        if self.outstanding_capability_request.is_some() {
            return Err(GatewayDevicePayloadError::CapabilityRequestAlreadyOutstanding);
        }
        let request = capability_request(request_id)?;
        self.outstanding_capability_request = Some(request_id);
        Ok(request)
    }

    /// Drops correlated scope and sequence state at a confirmed serial
    /// disconnect/reconnect boundary. A later gateway event must not be joined
    /// to the prior stream; a fresh correlated capability report is required.
    pub fn reset(&mut self) {
        self.outstanding_capability_request = None;
        self.last_scope = None;
        self.last_sequence = None;
    }

    /// Accepts one decoded envelope packet into this session's typed evidence.
    ///
    /// Invalid, uncorrelated, out-of-scope, or non-monotonic packets become a
    /// host protocol-fault fact. They cannot establish scope, conceal a gap,
    /// or create a CAN observation. A forward sequence gap emits host loss
    /// evidence immediately before the validated gateway fact.
    #[must_use]
    pub fn ingest(
        &mut self,
        packet: &GatewayPacket,
        received_at: HostReceiptTimeUs,
    ) -> Vec<PhysicalGatewayEvent> {
        match packet.packet_type() {
            GatewayPacketType::Capabilities => self.accept_capabilities(packet, received_at),
            GatewayPacketType::GatewayEvent => self.accept_gateway_event(packet, received_at),
            GatewayPacketType::CapabilityRequest
            | GatewayPacketType::TxRequest
            | GatewayPacketType::TxResult => vec![
                self.host_protocol_fault(received_at, HostProtocolFaultKind::UnexpectedPacketType),
            ],
        }
    }

    /// Advances the shared gateway sequence through a validated H2 result.
    ///
    /// Capability reports, passive gateway events, and correlated H2 results
    /// use one monotonically increasing gateway stream. H2 result decoding is
    /// deliberately owned by [`GatewayTxSession`](crate::GatewayTxSession),
    /// but the receive session still owns the stream horizon. Call this only
    /// after that control session has validated the result's request, scope,
    /// and payload. It emits only any preceding host-loss or protocol-fault
    /// evidence; the lifecycle result itself remains a control fact.
    #[must_use]
    pub fn advance_through_correlated_result(
        &mut self,
        metadata: PhysicalEventMetadata,
        received_at: HostReceiptTimeUs,
    ) -> Vec<PhysicalGatewayEvent> {
        if let Some(reason) = self.metadata_rejection(metadata) {
            return vec![self.host_protocol_fault(received_at, reason)];
        }
        self.sequence_loss_before(metadata, received_at)
    }

    fn accept_capabilities(
        &mut self,
        packet: &GatewayPacket,
        received_at: HostReceiptTimeUs,
    ) -> Vec<PhysicalGatewayEvent> {
        let Some(expected_request_id) = self.outstanding_capability_request else {
            return vec![
                self.host_protocol_fault(
                    received_at,
                    HostProtocolFaultKind::UnexpectedCapabilities,
                ),
            ];
        };
        let capabilities = match decode_capability_report(
            packet,
            expected_request_id,
            self.adapter,
            self.channel,
            received_at,
        ) {
            Ok(capabilities) => capabilities,
            Err(error) => {
                let reason = if matches!(error, GatewayDevicePayloadError::RequestIdMismatch) {
                    HostProtocolFaultKind::CapabilityRequestMismatch
                } else {
                    HostProtocolFaultKind::InvalidCapabilityPayload
                };
                return vec![self.host_protocol_fault(received_at, reason)];
            }
        };
        let metadata = capabilities.metadata();
        if self
            .last_scope
            .is_some_and(|scope| scope != metadata.scope())
        {
            return vec![
                self.host_protocol_fault(received_at, HostProtocolFaultKind::ScopeMismatch),
            ];
        }
        if !self.sequence_advances(metadata) {
            return vec![
                self.host_protocol_fault(received_at, HostProtocolFaultKind::NonAdvancingSequence),
            ];
        }

        let mut output = self.sequence_loss_before(metadata, received_at);
        self.outstanding_capability_request = None;
        self.last_scope = Some(metadata.scope());
        output.push(PhysicalGatewayEvent::Capabilities(capabilities));
        output
    }

    fn accept_gateway_event(
        &mut self,
        packet: &GatewayPacket,
        received_at: HostReceiptTimeUs,
    ) -> Vec<PhysicalGatewayEvent> {
        let Ok(event) = decode_gateway_event(packet, self.adapter, self.channel, received_at)
        else {
            return vec![
                self.host_protocol_fault(received_at, HostProtocolFaultKind::InvalidEventPayload),
            ];
        };
        let Some(metadata) = event.gateway_metadata() else {
            return vec![
                self.host_protocol_fault(received_at, HostProtocolFaultKind::InvalidEventPayload),
            ];
        };
        if let Some(reason) = self.metadata_rejection(metadata) {
            return vec![self.host_protocol_fault(received_at, reason)];
        }

        let mut output = self.sequence_loss_before(metadata, received_at);
        output.push(event);
        output
    }

    // Only payload-valid packets reach these guards. Missing capability is an
    // ordering rejection, not damaged bytes; none of the guards mutate scope
    // or the shared H1/H2 sequence horizon.
    fn metadata_rejection(&self, metadata: PhysicalEventMetadata) -> Option<HostProtocolFaultKind> {
        match self.last_scope {
            None => Some(HostProtocolFaultKind::EventBeforeCapabilities),
            Some(scope) if scope != metadata.scope() => Some(HostProtocolFaultKind::ScopeMismatch),
            Some(_) if !self.sequence_advances(metadata) => {
                Some(HostProtocolFaultKind::NonAdvancingSequence)
            }
            Some(_) => None,
        }
    }

    fn sequence_advances(&self, metadata: PhysicalEventMetadata) -> bool {
        self.last_sequence
            .is_none_or(|previous| metadata.stream_sequence().value() > previous)
    }

    fn sequence_loss_before(
        &mut self,
        metadata: PhysicalEventMetadata,
        received_at: HostReceiptTimeUs,
    ) -> Vec<PhysicalGatewayEvent> {
        let sequence = metadata.stream_sequence().value();
        let mut output = Vec::new();
        if let Some(previous) = self.last_sequence
            && sequence > previous.saturating_add(1)
        {
            let quantity = sequence - previous - 1;
            let quantity = u32::try_from(quantity)
                .map(PhysicalDataLossQuantity::Exact)
                .unwrap_or(PhysicalDataLossQuantity::Unknown);
            let loss = HostDataLoss::new(
                HostEventMetadata::new(self.last_scope, received_at),
                quantity,
                HostDataLossReason::GatewaySequenceGap,
            )
            .expect("a strictly positive gateway sequence gap is valid host loss evidence");
            output.push(PhysicalGatewayEvent::HostDataLoss(loss));
        }
        self.last_sequence = Some(sequence);
        output
    }

    fn host_protocol_fault(
        &self,
        observed_at: HostReceiptTimeUs,
        kind: HostProtocolFaultKind,
    ) -> PhysicalGatewayEvent {
        PhysicalGatewayEvent::HostProtocolFault(HostProtocolFault::new(
            HostEventMetadata::new(self.last_scope, observed_at),
            kind,
        ))
    }
}

/// Byte-stream boundary for the receive-only H1.4a host protocol.
///
/// It accepts arbitrary serial-like byte chunks and emits only validated typed
/// evidence. It owns no operating-system port, retry policy, or CAN transmit
/// capability; a future platform adapter provides those outer concerns.
#[derive(Debug)]
pub struct GatewayReceiveByteStream {
    decoder: GatewayPacketStreamDecoder,
    session: GatewayReceiveSession,
}

impl GatewayReceiveByteStream {
    /// Creates a disconnected, host-selected receive-only gateway stream.
    #[must_use]
    pub const fn new(adapter: AdapterId, channel: PhysicalChannelId) -> Self {
        Self {
            decoder: GatewayPacketStreamDecoder::new(),
            session: GatewayReceiveSession::new(adapter, channel),
        }
    }

    /// Creates the one COBS/CRC-framed host request allowed in H1.4a.
    pub fn begin_capabilities(
        &mut self,
        request_id: GatewayRequestId,
    ) -> Result<Vec<u8>, GatewayDevicePayloadError> {
        self.session
            .begin_capabilities(request_id)
            .map(|packet| GatewayPacketCodec::encode(&packet))
    }

    /// Decodes one arbitrary byte chunk into typed facts or explicit faults.
    #[must_use]
    pub fn receive_bytes(
        &mut self,
        received_at: HostReceiptTimeUs,
        bytes: &[u8],
    ) -> Vec<PhysicalGatewayEvent> {
        let mut output = Vec::new();
        for item in self.decoder.push(bytes) {
            match item {
                Ok(packet) => output.extend(self.session.ingest(&packet, received_at)),
                Err(error) => output.push(
                    self.session
                        .host_protocol_fault(received_at, packet_decode_fault(error)),
                ),
            }
        }
        output
    }

    /// Discards partial bytes and source scope at a confirmed transport boundary.
    pub fn reset(&mut self) {
        self.decoder.reset();
        self.session.reset();
    }
}

fn packet_decode_fault(error: GatewayPacketDecodeError) -> HostProtocolFaultKind {
    match error {
        GatewayPacketDecodeError::EmptyPacket
        | GatewayPacketDecodeError::MissingDelimiter
        | GatewayPacketDecodeError::CobsMalformed => HostProtocolFaultKind::PacketFramingInvalid,
        GatewayPacketDecodeError::CrcMismatch { .. } => HostProtocolFaultKind::PacketCrcMismatch,
        GatewayPacketDecodeError::DecodedPacketTooLarge { .. }
        | GatewayPacketDecodeError::EncodedPacketTooLarge { .. } => {
            HostProtocolFaultKind::PacketTooLarge
        }
        GatewayPacketDecodeError::PacketTooShort { .. }
        | GatewayPacketDecodeError::LengthMismatch { .. } => {
            HostProtocolFaultKind::PacketLengthInvalid
        }
        GatewayPacketDecodeError::UnsupportedVersion { .. }
        | GatewayPacketDecodeError::UnknownPacketType { .. }
        | GatewayPacketDecodeError::UnsupportedFlags { .. } => {
            HostProtocolFaultKind::UnsupportedPacketEnvelope
        }
    }
}

/// Constructs the only H1.4a host-to-gateway packet: a correlated empty
/// capability request. It cannot describe a CAN frame or transmit command.
pub fn capability_request(
    request_id: GatewayRequestId,
) -> Result<GatewayPacket, GatewayDevicePayloadError> {
    if request_id.value() == 0 {
        return Err(GatewayDevicePayloadError::ZeroCapabilityRequestId);
    }
    GatewayPacket::new(
        GatewayProtocolVersion::V1,
        GatewayPacketType::CapabilityRequest,
        0,
        request_id,
        Vec::new(),
    )
    .map_err(GatewayDevicePayloadError::Envelope)
}

/// Decodes one correlated H1.4a Classic-CAN capability report.
pub fn decode_capability_report(
    packet: &GatewayPacket,
    expected_request_id: GatewayRequestId,
    adapter: AdapterId,
    channel: PhysicalChannelId,
    received_at: HostReceiptTimeUs,
) -> Result<PhysicalAdapterCapabilities, GatewayDevicePayloadError> {
    if expected_request_id.value() == 0 {
        return Err(GatewayDevicePayloadError::ZeroCapabilityRequestId);
    }
    if packet.packet_type() != GatewayPacketType::Capabilities {
        return Err(GatewayDevicePayloadError::UnexpectedPacketType);
    }
    if packet.request_id() != expected_request_id {
        return Err(GatewayDevicePayloadError::RequestIdMismatch);
    }
    let payload = packet.payload();
    if payload.len() != METADATA_BYTES + CAPABILITY_BODY_BYTES {
        return Err(GatewayDevicePayloadError::InvalidPayloadLength);
    }
    let metadata = decode_metadata(&payload[..METADATA_BYTES], adapter, channel, received_at)?;
    let bitrate = u32::from_le_bytes(
        payload[33..37]
            .try_into()
            .map_err(|_| GatewayDevicePayloadError::InvalidPayloadLength)?,
    );
    let flags = payload[37];
    if flags & !CAPABILITY_CLASSIC != 0 {
        return Err(GatewayDevicePayloadError::UnsupportedCapabilityFlags);
    }
    PhysicalAdapterCapabilities::new(metadata, bitrate, flags & CAPABILITY_CLASSIC != 0, false)
        .map_err(GatewayDevicePayloadError::InvalidCapabilities)
}

/// Decodes one unsolicited Classic-CAN adapter observation without inferring
/// any send, local echo, or transmit lifecycle fact.
pub fn decode_observed_classic_event(
    packet: &GatewayPacket,
    adapter: AdapterId,
    channel: PhysicalChannelId,
    received_at: HostReceiptTimeUs,
) -> Result<PhysicalCanFrameObserved, GatewayDevicePayloadError> {
    if packet.packet_type() != GatewayPacketType::GatewayEvent {
        return Err(GatewayDevicePayloadError::UnexpectedPacketType);
    }
    if packet.request_id().value() != 0 {
        return Err(GatewayDevicePayloadError::UnexpectedEventRequestId);
    }
    let payload = packet.payload();
    if payload.len() < METADATA_BYTES + 5 || payload[METADATA_BYTES] != EVENT_OBSERVED_CLASSIC {
        return Err(GatewayDevicePayloadError::UnsupportedEvent);
    }
    let metadata = decode_metadata(&payload[..METADATA_BYTES], adapter, channel, received_at)?;
    let body = &payload[METADATA_BYTES + 1..];
    let capture_point = match body[0] {
        0 => CanCapturePoint::AdapterBusCapture,
        1 => CanCapturePoint::AdapterLocalTxEcho,
        _ => return Err(GatewayDevicePayloadError::UnsupportedEvent),
    };
    let identifier = CanIdentifier::standard(u32::from(u16::from_le_bytes(
        body[1..3]
            .try_into()
            .map_err(|_| GatewayDevicePayloadError::InvalidPayloadLength)?,
    )))
    .map_err(|_| GatewayDevicePayloadError::UnsupportedEvent)?;
    let dlc = usize::from(body[3]);
    if dlc > 8 || body.len() != 4 + dlc {
        return Err(GatewayDevicePayloadError::InvalidPayloadLength);
    }
    let frame = CanFrame::classic_data(identifier, &body[4..])
        .map_err(|_| GatewayDevicePayloadError::UnsupportedEvent)?;
    PhysicalCanFrameObserved::new(metadata, capture_point, frame)
        .map_err(|_| GatewayDevicePayloadError::UnsupportedEvent)
}

/// Decodes the complete receive-only H1.4a event subset into one typed fact.
pub fn decode_gateway_event(
    packet: &GatewayPacket,
    adapter: AdapterId,
    channel: PhysicalChannelId,
    received_at: HostReceiptTimeUs,
) -> Result<PhysicalGatewayEvent, GatewayDevicePayloadError> {
    if packet.packet_type() != GatewayPacketType::GatewayEvent {
        return Err(GatewayDevicePayloadError::UnexpectedPacketType);
    }
    if packet.request_id().value() != 0 {
        return Err(GatewayDevicePayloadError::UnexpectedEventRequestId);
    }
    let payload = packet.payload();
    if payload.len() <= METADATA_BYTES {
        return Err(GatewayDevicePayloadError::InvalidPayloadLength);
    }
    let metadata = decode_metadata(&payload[..METADATA_BYTES], adapter, channel, received_at)?;
    let body = &payload[METADATA_BYTES..];
    match body[0] {
        EVENT_OBSERVED_CLASSIC => {
            decode_observed_classic_event(packet, adapter, channel, received_at)
                .map(PhysicalGatewayEvent::CanFrameObserved)
        }
        EVENT_HEALTH if body.len() == 2 => {
            let state = match body[1] {
                0 => GatewayHealthState::Ready,
                1 => GatewayHealthState::Degraded,
                2 => GatewayHealthState::Faulted,
                _ => return Err(GatewayDevicePayloadError::UnsupportedEvent),
            };
            Ok(PhysicalGatewayEvent::Health(PhysicalGatewayHealth::new(
                metadata, state,
            )))
        }
        EVENT_CONTROLLER_STATE if body.len() == 2 => {
            let state = match body[1] {
                0 => CanControllerState::Stopped,
                1 => CanControllerState::Running,
                2 => CanControllerState::ErrorPassive,
                3 => CanControllerState::BusOff,
                _ => return Err(GatewayDevicePayloadError::UnsupportedEvent),
            };
            Ok(PhysicalGatewayEvent::ControllerStateChanged(
                PhysicalControllerStateChanged::new(metadata, state),
            ))
        }
        EVENT_GATEWAY_LOSS if body.len() == 6 => {
            let quantity = match body[1] {
                0 => PhysicalDataLossQuantity::Exact(u32::from_le_bytes(
                    body[2..6]
                        .try_into()
                        .map_err(|_| GatewayDevicePayloadError::InvalidPayloadLength)?,
                )),
                1 if body[2..].iter().all(|&byte| byte == 0) => PhysicalDataLossQuantity::Unknown,
                _ => return Err(GatewayDevicePayloadError::UnsupportedEvent),
            };
            PhysicalDataLoss::new(metadata, quantity, PhysicalDataLossReason::ReceiveOverflow)
                .map(PhysicalGatewayEvent::DataLoss)
                .map_err(|_| GatewayDevicePayloadError::UnsupportedEvent)
        }
        _ => Err(GatewayDevicePayloadError::UnsupportedEvent),
    }
}

pub(crate) fn decode_metadata(
    bytes: &[u8],
    adapter: AdapterId,
    channel: PhysicalChannelId,
    received_at: HostReceiptTimeUs,
) -> Result<PhysicalEventMetadata, GatewayDevicePayloadError> {
    let boot = u64::from_le_bytes(
        bytes[0..8]
            .try_into()
            .map_err(|_| GatewayDevicePayloadError::InvalidPayloadLength)?,
    );
    let config = u64::from_le_bytes(
        bytes[8..16]
            .try_into()
            .map_err(|_| GatewayDevicePayloadError::InvalidPayloadLength)?,
    );
    let sequence = u64::from_le_bytes(
        bytes[16..24]
            .try_into()
            .map_err(|_| GatewayDevicePayloadError::InvalidPayloadLength)?,
    );
    let time = u64::from_le_bytes(
        bytes[24..32]
            .try_into()
            .map_err(|_| GatewayDevicePayloadError::InvalidPayloadLength)?,
    );
    if bytes[32] != 0 {
        return Err(GatewayDevicePayloadError::UnsupportedTimestampProvenance);
    }
    Ok(PhysicalEventMetadata::new(
        adapter,
        channel,
        GatewayBootId::new(boot),
        PhysicalConfigEpoch::new(config),
        GatewayStreamSequence::new(sequence),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(time),
            DeviceTimestampProvenance::SoftwareReceive,
        ),
        received_at,
    ))
}

/// A payload failed the fixed H1.4a capability grammar before it could become a physical fact.
#[derive(Debug)]
pub enum GatewayDevicePayloadError {
    ZeroCapabilityRequestId,
    CapabilityRequestAlreadyOutstanding,
    UnexpectedPacketType,
    RequestIdMismatch,
    UnexpectedEventRequestId,
    InvalidPayloadLength,
    UnsupportedEvent,
    UnsupportedCapabilityFlags,
    UnsupportedTimestampProvenance,
    Envelope(crate::GatewayPacketValidationError),
    InvalidCapabilities(crate::PhysicalAdapterCapabilitiesError),
}
impl fmt::Display for GatewayDevicePayloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid H1.4a gateway device payload: {self:?}")
    }
}
impl std::error::Error for GatewayDevicePayloadError {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn correlated_software_timestamp_capability_maps_without_adapter_spoofing() {
        let request = GatewayRequestId::new(9);
        assert!(capability_request(request).is_ok());
        let mut payload = Vec::new();
        payload.extend_from_slice(&1_u64.to_le_bytes());
        payload.extend_from_slice(&2_u64.to_le_bytes());
        payload.extend_from_slice(&3_u64.to_le_bytes());
        payload.extend_from_slice(&4_u64.to_le_bytes());
        payload.push(0);
        payload.extend_from_slice(&500_000_u32.to_le_bytes());
        payload.push(1);
        let packet = GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::Capabilities,
            0,
            request,
            payload,
        )
        .unwrap();
        let value = decode_capability_report(
            &packet,
            request,
            AdapterId::new(7),
            PhysicalChannelId::new(0),
            HostReceiptTimeUs::new(99),
        )
        .unwrap();
        assert_eq!(value.nominal_bitrate(), 500_000);
        assert!(value.supports_classic_can());
        assert!(!value.supports_can_fd());
        assert_eq!(value.metadata().scope().adapter(), AdapterId::new(7));
    }
    #[test]
    fn zero_or_tx_or_hardware_timestamp_cannot_establish_capabilities() {
        assert!(capability_request(GatewayRequestId::new(0)).is_err());
        let tx = GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::TxRequest,
            0,
            GatewayRequestId::new(1),
            Vec::new(),
        )
        .unwrap();
        assert!(
            decode_capability_report(
                &tx,
                GatewayRequestId::new(1),
                AdapterId::new(1),
                PhysicalChannelId::new(0),
                HostReceiptTimeUs::new(1)
            )
            .is_err()
        );
        let request = GatewayRequestId::new(2);
        let mut payload = metadata_payload(1);
        payload[32] = 1;
        payload.extend_from_slice(&500_000_u32.to_le_bytes());
        payload.push(CAPABILITY_CLASSIC);
        let hardware_timestamp = GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::Capabilities,
            0,
            request,
            payload,
        )
        .unwrap();
        assert!(
            decode_capability_report(
                &hardware_timestamp,
                request,
                AdapterId::new(1),
                PhysicalChannelId::new(0),
                HostReceiptTimeUs::new(1)
            )
            .is_err()
        );
    }

    #[test]
    fn exact_unsolicited_classic_event_preserves_raw_bytes_and_host_scope() {
        let mut payload = Vec::new();
        payload.extend_from_slice(&1_u64.to_le_bytes());
        payload.extend_from_slice(&2_u64.to_le_bytes());
        payload.extend_from_slice(&3_u64.to_le_bytes());
        payload.extend_from_slice(&4_u64.to_le_bytes());
        payload.push(0);
        payload.extend_from_slice(&[EVENT_OBSERVED_CLASSIC, 0, 0x01, 0x01, 3, 0xd5, 0x02, 1]);
        let packet = GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::GatewayEvent,
            0,
            GatewayRequestId::new(0),
            payload,
        )
        .unwrap();
        let observed = decode_observed_classic_event(
            &packet,
            AdapterId::new(7),
            PhysicalChannelId::new(0),
            HostReceiptTimeUs::new(99),
        )
        .unwrap();
        assert_eq!(observed.frame().identifier().raw(), 0x101);
        assert_eq!(observed.frame().payload().unwrap(), [0xd5, 0x02, 1]);
        assert_eq!(observed.metadata().scope().adapter(), AdapterId::new(7));
    }

    #[test]
    fn health_controller_and_loss_are_typed_not_fabricated_frames() {
        for body in [
            [EVENT_HEALTH, 0].as_slice(),
            [EVENT_CONTROLLER_STATE, 3].as_slice(),
            [EVENT_GATEWAY_LOSS, 0, 2, 0, 0, 0].as_slice(),
        ] {
            let mut payload = Vec::new();
            payload.extend_from_slice(&1_u64.to_le_bytes());
            payload.extend_from_slice(&2_u64.to_le_bytes());
            payload.extend_from_slice(&3_u64.to_le_bytes());
            payload.extend_from_slice(&4_u64.to_le_bytes());
            payload.push(0);
            payload.extend_from_slice(body);
            let packet = GatewayPacket::new(
                GatewayProtocolVersion::V1,
                GatewayPacketType::GatewayEvent,
                0,
                GatewayRequestId::new(0),
                payload,
            )
            .unwrap();
            assert!(!matches!(
                decode_gateway_event(
                    &packet,
                    AdapterId::new(1),
                    PhysicalChannelId::new(0),
                    HostReceiptTimeUs::new(1)
                )
                .unwrap(),
                PhysicalGatewayEvent::CanFrameObserved(_)
            ));
        }
    }

    #[test]
    fn receive_session_requires_correlated_capabilities_before_events() {
        let mut session = GatewayReceiveSession::new(AdapterId::new(7), PhysicalChannelId::new(0));
        let request = GatewayRequestId::new(9);
        assert_eq!(
            session.begin_capabilities(request).unwrap().packet_type(),
            GatewayPacketType::CapabilityRequest
        );

        let report = capability_report_packet(request, 10);
        let established = session.ingest(&report, HostReceiptTimeUs::new(100));
        assert!(matches!(
            established.as_slice(),
            [PhysicalGatewayEvent::Capabilities(_)]
        ));

        let event = observed_packet(11, 0x101, &[0xd5, 0x02, 1]);
        let received = session.ingest(&event, HostReceiptTimeUs::new(101));
        assert!(matches!(
            received.as_slice(),
            [PhysicalGatewayEvent::CanFrameObserved(observed)]
                if observed.frame().identifier().raw() == 0x101
        ));
    }

    #[test]
    fn receive_session_turns_forward_sequence_gap_into_host_loss() {
        let mut session = GatewayReceiveSession::new(AdapterId::new(7), PhysicalChannelId::new(0));
        let request = GatewayRequestId::new(9);
        session.begin_capabilities(request).unwrap();
        let _ = session.ingest(
            &capability_report_packet(request, 10),
            HostReceiptTimeUs::new(100),
        );

        let received = session.ingest(
            &observed_packet(13, 0x101, &[1]),
            HostReceiptTimeUs::new(101),
        );
        assert!(matches!(
            received.as_slice(),
            [
                PhysicalGatewayEvent::HostDataLoss(loss),
                PhysicalGatewayEvent::CanFrameObserved(_)
            ] if loss.reason() == HostDataLossReason::GatewaySequenceGap
                && loss.quantity() == PhysicalDataLossQuantity::Exact(2)
                && loss.metadata().last_known_scope().is_some()
        ));
    }

    #[test]
    fn correlated_h2_result_advances_the_shared_sequence_before_later_observation() {
        let mut session = GatewayReceiveSession::new(AdapterId::new(7), PhysicalChannelId::new(0));
        let request = GatewayRequestId::new(9);
        session.begin_capabilities(request).unwrap();
        let _ = session.ingest(
            &capability_report_packet(request, 10),
            HostReceiptTimeUs::new(100),
        );

        let metadata = decode_capability_report(
            &capability_report_packet(request, 11),
            request,
            AdapterId::new(7),
            PhysicalChannelId::new(0),
            HostReceiptTimeUs::new(101),
        )
        .unwrap()
        .metadata();
        assert!(
            session
                .advance_through_correlated_result(metadata, HostReceiptTimeUs::new(101))
                .is_empty()
        );

        let received = session.ingest(
            &observed_packet(12, 0x101, &[1]),
            HostReceiptTimeUs::new(102),
        );
        assert!(matches!(
            received.as_slice(),
            [PhysicalGatewayEvent::CanFrameObserved(_)]
        ));
    }

    #[test]
    fn receive_session_rejects_unsolicited_or_duplicate_sequence_as_host_fault() {
        let mut session = GatewayReceiveSession::new(AdapterId::new(7), PhysicalChannelId::new(0));
        let before_handshake = session.ingest(
            &observed_packet(10, 0x101, &[1]),
            HostReceiptTimeUs::new(100),
        );
        assert!(matches!(
            before_handshake.as_slice(),
            [PhysicalGatewayEvent::HostProtocolFault(fault)]
                if fault.metadata().last_known_scope().is_none()
        ));

        let request = GatewayRequestId::new(9);
        session.begin_capabilities(request).unwrap();
        let _ = session.ingest(
            &capability_report_packet(request, 10),
            HostReceiptTimeUs::new(101),
        );
        let _ = session.ingest(
            &observed_packet(11, 0x101, &[1]),
            HostReceiptTimeUs::new(102),
        );
        let duplicate = session.ingest(
            &observed_packet(11, 0x101, &[1]),
            HostReceiptTimeUs::new(103),
        );
        assert!(matches!(
            duplicate.as_slice(),
            [PhysicalGatewayEvent::HostProtocolFault(fault)]
                if fault.metadata().last_known_scope().is_some()
        ));
    }

    #[test]
    fn receive_session_reset_requires_a_fresh_capability_report() {
        let mut session = GatewayReceiveSession::new(AdapterId::new(7), PhysicalChannelId::new(0));
        let request = GatewayRequestId::new(9);
        session.begin_capabilities(request).unwrap();
        let _ = session.ingest(
            &capability_report_packet(request, 10),
            HostReceiptTimeUs::new(100),
        );
        session.reset();
        let after_reset = session.ingest(
            &observed_packet(11, 0x101, &[1]),
            HostReceiptTimeUs::new(101),
        );
        assert!(matches!(
            after_reset.as_slice(),
            [PhysicalGatewayEvent::HostProtocolFault(fault)]
                if fault.metadata().last_known_scope().is_none()
        ));
    }

    #[test]
    fn byte_stream_requires_handshake_and_recovers_after_corrupt_bytes() {
        let mut stream =
            GatewayReceiveByteStream::new(AdapterId::new(7), PhysicalChannelId::new(0));
        let request = GatewayRequestId::new(9);
        let request_bytes = stream.begin_capabilities(request).unwrap();
        assert!(GatewayPacketCodec::decode_framed(&request_bytes).is_ok());

        let corrupt = stream.receive_bytes(HostReceiptTimeUs::new(100), &[0x02, 0xFF, 0]);
        assert!(matches!(
            corrupt.as_slice(),
            [PhysicalGatewayEvent::HostProtocolFault(_)]
        ));

        let capabilities = GatewayPacketCodec::encode(&capability_report_packet(request, 10));
        let split = capabilities.len() / 2;
        assert!(
            stream
                .receive_bytes(HostReceiptTimeUs::new(101), &capabilities[..split])
                .is_empty()
        );
        assert!(matches!(
            stream
                .receive_bytes(HostReceiptTimeUs::new(102), &capabilities[split..])
                .as_slice(),
            [PhysicalGatewayEvent::Capabilities(_)]
        ));

        let observed = GatewayPacketCodec::encode(&observed_packet(11, 0x101, &[1]));
        assert!(matches!(
            stream
                .receive_bytes(HostReceiptTimeUs::new(103), &observed)
                .as_slice(),
            [PhysicalGatewayEvent::CanFrameObserved(_)]
        ));
    }

    #[test]
    fn startup_valid_event_is_distinct_from_bad_envelope_and_cannot_poison_horizon() {
        let mut stream =
            GatewayReceiveByteStream::new(AdapterId::new(7), PhysicalChannelId::new(0));
        let request = GatewayRequestId::new(9);
        stream.begin_capabilities(request).unwrap();

        // A still-active gateway may send traffic before the reopened host has
        // a correlated scope. This is valid framing, not corrupted serial data.
        let early = GatewayPacketCodec::encode(&observed_packet(900, 0x101, &[1]));
        assert!(GatewayPacketCodec::decode_framed(&early).is_ok());
        let rejected = stream.receive_bytes(HostReceiptTimeUs::new(100), &early);
        let [PhysicalGatewayEvent::HostProtocolFault(fault)] = rejected.as_slice() else {
            panic!("startup traffic must remain unaccepted");
        };
        assert_eq!(fault.kind(), HostProtocolFaultKind::EventBeforeCapabilities);
        assert!(fault.metadata().last_known_scope().is_none());
        assert_eq!(
            fault.metadata().host_observed_at(),
            HostReceiptTimeUs::new(100)
        );

        let damaged = stream.receive_bytes(HostReceiptTimeUs::new(101), &[2, 0xff, 0]);
        let [PhysicalGatewayEvent::HostProtocolFault(fault)] = damaged.as_slice() else {
            panic!("malformed input must remain visible");
        };
        assert_eq!(fault.kind(), HostProtocolFaultKind::PacketLengthInvalid);
        assert!(fault.metadata().last_known_scope().is_none());

        let capability = GatewayPacketCodec::encode(&capability_report_packet(request, 10));
        let split = capability.len() / 2;
        assert!(
            stream
                .receive_bytes(HostReceiptTimeUs::new(102), &capability[..split])
                .is_empty()
        );
        let mut remainder = capability[split..].to_vec();
        remainder.extend(GatewayPacketCodec::encode(&observed_packet(
            11,
            0x101,
            &[2],
        )));
        let accepted = stream.receive_bytes(HostReceiptTimeUs::new(103), &remainder);
        // The rejected sequence 900 must not block capability 10 / event 11,
        // invent a sequence-gap loss, or fabricate gateway metadata on faults.
        assert!(matches!(
            accepted.as_slice(),
            [
                PhysicalGatewayEvent::Capabilities(_),
                PhysicalGatewayEvent::CanFrameObserved(_)
            ]
        ));
    }

    #[test]
    fn startup_semantic_near_misses_keep_reason_and_do_not_change_scope_or_horizon() {
        let mut session = GatewayReceiveSession::new(AdapterId::new(7), PhysicalChannelId::new(0));
        let request = GatewayRequestId::new(9);
        session.begin_capabilities(request).unwrap();
        let malformed = GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::GatewayEvent,
            0,
            GatewayRequestId::new(0),
            vec![],
        )
        .unwrap();
        // Missing capability must not conceal a malformed observation payload.
        assert_fault(
            session.ingest(&malformed, HostReceiptTimeUs::new(1)),
            HostProtocolFaultKind::InvalidEventPayload,
            false,
        );
        assert_fault(
            session.ingest(
                &capability_report_packet(GatewayRequestId::new(8), 900),
                HostReceiptTimeUs::new(2),
            ),
            HostProtocolFaultKind::CapabilityRequestMismatch,
            false,
        );
        let malformed_capability = GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::Capabilities,
            0,
            request,
            vec![],
        )
        .unwrap();
        assert_fault(
            session.ingest(&malformed_capability, HostReceiptTimeUs::new(3)),
            HostProtocolFaultKind::InvalidCapabilityPayload,
            false,
        );
        assert!(matches!(
            session
                .ingest(
                    &capability_report_packet(request, 10),
                    HostReceiptTimeUs::new(4)
                )
                .as_slice(),
            [PhysicalGatewayEvent::Capabilities(_)]
        ));
        assert_fault(
            session.ingest(
                &capability_report_packet(request, 900),
                HostReceiptTimeUs::new(5),
            ),
            HostProtocolFaultKind::UnexpectedCapabilities,
            true,
        );

        let observed = observed_packet(900, 0x101, &[1]);
        let mut wrong_scope = observed.payload().to_vec();
        wrong_scope[..8].copy_from_slice(&99_u64.to_le_bytes());
        let wrong_scope = GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::GatewayEvent,
            0,
            GatewayRequestId::new(0),
            wrong_scope,
        )
        .unwrap();
        assert_fault(
            session.ingest(&wrong_scope, HostReceiptTimeUs::new(6)),
            HostProtocolFaultKind::ScopeMismatch,
            true,
        );
        assert_fault(
            session.ingest(&observed_packet(10, 0x101, &[1]), HostReceiptTimeUs::new(7)),
            HostProtocolFaultKind::NonAdvancingSequence,
            true,
        );
        let unexpected = capability_request(GatewayRequestId::new(1)).unwrap();
        assert_fault(
            session.ingest(&unexpected, HostReceiptTimeUs::new(8)),
            HostProtocolFaultKind::UnexpectedPacketType,
            true,
        );
        // All rejected high/duplicate packets leave the accepted horizon at 10.
        assert!(matches!(
            session
                .ingest(&observed_packet(11, 0x101, &[2]), HostReceiptTimeUs::new(9))
                .as_slice(),
            [PhysicalGatewayEvent::CanFrameObserved(_)]
        ));
    }

    #[test]
    fn startup_envelope_failures_are_specific_and_recover_at_delimiter() {
        let mut stream =
            GatewayReceiveByteStream::new(AdapterId::new(7), PhysicalChannelId::new(0));
        assert_fault(
            stream.receive_bytes(HostReceiptTimeUs::new(1), &[3, 1, 0]),
            HostProtocolFaultKind::PacketFramingInvalid,
            false,
        );
        let packet = observed_packet(900, 0x101, &[1]);
        let mut damaged_crc = GatewayPacketCodec::encode(&packet);
        let last = damaged_crc.len() - 2;
        damaged_crc[last] = if damaged_crc[last] == 1 { 2 } else { 1 };
        assert!(matches!(
            GatewayPacketCodec::decode_framed(&damaged_crc),
            Err(GatewayPacketDecodeError::CrcMismatch { .. })
        ));
        assert_fault(
            stream.receive_bytes(HostReceiptTimeUs::new(2), &damaged_crc),
            HostProtocolFaultKind::PacketCrcMismatch,
            false,
        );
        let mut oversize = vec![1; GatewayPacketCodec::MAX_ENCODED_PACKET_BYTES + 1];
        oversize.push(0);
        assert_fault(
            stream.receive_bytes(HostReceiptTimeUs::new(3), &oversize),
            HostProtocolFaultKind::PacketTooLarge,
            false,
        );
        // A malformed packet never prevents the next delimiter-framed event
        // from being decoded, but capability admission is still required.
        assert_fault(
            stream.receive_bytes(
                HostReceiptTimeUs::new(4),
                &GatewayPacketCodec::encode(&packet),
            ),
            HostProtocolFaultKind::EventBeforeCapabilities,
            false,
        );
    }

    fn assert_fault(
        events: Vec<PhysicalGatewayEvent>,
        expected: HostProtocolFaultKind,
        scope_known: bool,
    ) {
        let [PhysicalGatewayEvent::HostProtocolFault(fault)] = events.as_slice() else {
            panic!("expected only {expected:?}, got {events:?}");
        };
        assert_eq!(fault.kind(), expected);
        assert_eq!(fault.metadata().last_known_scope().is_some(), scope_known);
        assert!(events[0].gateway_metadata().is_none());
    }

    #[test]
    fn fault_bench_damaged_fourth_observation_recovers_with_explicit_one_position_loss() {
        let request = GatewayRequestId::new(9);
        let mut bytes = GatewayPacketCodec::encode(&capability_report_packet(request, 10));
        for sequence in 11..=15 {
            let mut framed = GatewayPacketCodec::encode(&observed_packet(sequence, 0x101, &[1]));
            if sequence == 14 {
                // Same bounded mutation as the opt-in firmware UART policy:
                // COBS requires254 following bytes; max encoded length is129.
                framed[0] = 0xff;
                assert!(matches!(
                    GatewayPacketCodec::decode_framed(&framed),
                    Err(GatewayPacketDecodeError::CobsMalformed)
                ));
            }
            bytes.extend(framed);
        }
        let run = |chunk_size| {
            let mut stream =
                GatewayReceiveByteStream::new(AdapterId::new(7), PhysicalChannelId::new(0));
            stream.begin_capabilities(request).unwrap();
            bytes
                .chunks(chunk_size)
                .flat_map(|chunk| stream.receive_bytes(HostReceiptTimeUs::new(100), chunk))
                .collect::<Vec<_>>()
        };
        let facts = run(bytes.len());
        assert_eq!(facts, run(1));
        assert_eq!(facts, run(7));
        assert!(matches!(facts.as_slice(), [
            PhysicalGatewayEvent::Capabilities(_),
            PhysicalGatewayEvent::CanFrameObserved(_),
            PhysicalGatewayEvent::CanFrameObserved(_),
            PhysicalGatewayEvent::CanFrameObserved(_),
            PhysicalGatewayEvent::HostProtocolFault(fault),
            PhysicalGatewayEvent::HostDataLoss(loss),
            PhysicalGatewayEvent::CanFrameObserved(last)
        ] if fault.kind() == HostProtocolFaultKind::PacketFramingInvalid
            && loss.reason() == HostDataLossReason::GatewaySequenceGap
            && loss.quantity() == PhysicalDataLossQuantity::Exact(1)
            && last.metadata().stream_sequence().value() == 15));
        // The missing position is a gateway observation, not proof that the
        // physical CAN frame was lost; the UART test altered its envelope only.
    }

    fn capability_report_packet(request: GatewayRequestId, sequence: u64) -> GatewayPacket {
        let mut payload = metadata_payload(sequence);
        payload.extend_from_slice(&500_000_u32.to_le_bytes());
        payload.push(CAPABILITY_CLASSIC);
        GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::Capabilities,
            0,
            request,
            payload,
        )
        .unwrap()
    }

    fn observed_packet(sequence: u64, identifier: u16, data: &[u8]) -> GatewayPacket {
        let mut payload = metadata_payload(sequence);
        payload.push(EVENT_OBSERVED_CLASSIC);
        payload.push(0);
        payload.extend_from_slice(&identifier.to_le_bytes());
        payload.push(u8::try_from(data.len()).unwrap());
        payload.extend_from_slice(data);
        GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::GatewayEvent,
            0,
            GatewayRequestId::new(0),
            payload,
        )
        .unwrap()
    }

    fn metadata_payload(sequence: u64) -> Vec<u8> {
        let mut payload = Vec::new();
        payload.extend_from_slice(&1_u64.to_le_bytes());
        payload.extend_from_slice(&2_u64.to_le_bytes());
        payload.extend_from_slice(&sequence.to_le_bytes());
        payload.extend_from_slice(&4_u64.to_le_bytes());
        payload.push(0);
        payload
    }
}
