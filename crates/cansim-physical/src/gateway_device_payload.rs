//! Strict receive-side H1.4a payload mapping above the COBS/CRC envelope.
//!
//! This checkpoint supports only correlated capability discovery. It has no
//! serial I/O, event ingress, arm/grant, or CAN transmit operation.

use std::fmt;

use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier};

use crate::{
    DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayPacket, GatewayPacketType,
    GatewayProtocolVersion, GatewayRequestId, GatewayStreamSequence, HostReceiptTimeUs,
    PhysicalAdapterCapabilities, PhysicalCanFrameObserved, PhysicalChannelId, PhysicalConfigEpoch,
    PhysicalEventMetadata, PhysicalTimeUs,
};

const METADATA_BYTES: usize = 33;
const CAPABILITY_BODY_BYTES: usize = 5;
const CAPABILITY_CLASSIC: u8 = 1;
const EVENT_OBSERVED_CLASSIC: u8 = 1;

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

fn decode_metadata(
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
        write!(f, "invalid H1.4a gateway capability payload: {self:?}")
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
}
