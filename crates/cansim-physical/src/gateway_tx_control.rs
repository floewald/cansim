//! Fixture-specific H2 control packets above the generic gateway envelope.
//!
//! These values describe only arm, one validated motor-target command, and
//! disarm. They have no serial I/O or CAN-controller side effect.

use cansim_core::AdapterId;
use cansim_motor_target_v1::TargetCommand;

use crate::{
    BenchGrantId, GatewayPacket, GatewayPacketType, GatewayProtocolVersion, GatewayRequestId,
    HostReceiptTimeUs, PhysicalChannelId, PhysicalEventMetadata, PhysicalTimeUs,
    gateway_device_payload::{METADATA_BYTES, decode_metadata},
};

const ARM: u8 = 1;
const MOVE_TO: u8 = 2;
const DISARM: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayTxControlError {
    ZeroRequestId,
    Envelope,
    UnexpectedResponse,
    RequestIdMismatch,
    InvalidPayloadLength,
    Metadata,
}

/// Gateway-issued authority returned only after the explicit arm request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GatewayArmGrant {
    metadata: PhysicalEventMetadata,
    grant_id: BenchGrantId,
    expires_at: PhysicalTimeUs,
}

impl GatewayArmGrant {
    #[must_use]
    pub const fn metadata(self) -> PhysicalEventMetadata {
        self.metadata
    }
    #[must_use]
    pub const fn grant_id(self) -> BenchGrantId {
        self.grant_id
    }
    #[must_use]
    pub const fn expires_at(self) -> PhysicalTimeUs {
        self.expires_at
    }
}

pub fn arm_request(request_id: GatewayRequestId) -> Result<GatewayPacket, GatewayTxControlError> {
    request(request_id, vec![ARM])
}

pub fn move_to_request(
    request_id: GatewayRequestId,
    grant_id: BenchGrantId,
    command: TargetCommand,
) -> Result<GatewayPacket, GatewayTxControlError> {
    let mut payload = Vec::with_capacity(20);
    payload.push(MOVE_TO);
    payload.extend_from_slice(&grant_id.bytes());
    payload.extend_from_slice(&command.target_ticks().to_le_bytes());
    payload.push(u8::from(command.enabled()));
    request(request_id, payload)
}

pub fn disarm_request(
    request_id: GatewayRequestId,
    grant_id: BenchGrantId,
) -> Result<GatewayPacket, GatewayTxControlError> {
    let mut payload = Vec::with_capacity(17);
    payload.push(DISARM);
    payload.extend_from_slice(&grant_id.bytes());
    request(request_id, payload)
}

/// Decodes the correlated, gateway-scoped grant response to an arm request.
pub fn decode_arm_grant(
    packet: &GatewayPacket,
    expected_request_id: GatewayRequestId,
    adapter: AdapterId,
    channel: PhysicalChannelId,
    received_at: HostReceiptTimeUs,
) -> Result<GatewayArmGrant, GatewayTxControlError> {
    if expected_request_id.value() == 0 {
        return Err(GatewayTxControlError::ZeroRequestId);
    }
    if packet.packet_type() != GatewayPacketType::TxResult {
        return Err(GatewayTxControlError::UnexpectedResponse);
    }
    if packet.request_id() != expected_request_id {
        return Err(GatewayTxControlError::RequestIdMismatch);
    }
    let payload = packet.payload();
    if payload.len() != METADATA_BYTES + 1 + 16 + 8 || payload[METADATA_BYTES] != ARM {
        return Err(GatewayTxControlError::InvalidPayloadLength);
    }
    let metadata = decode_metadata(&payload[..METADATA_BYTES], adapter, channel, received_at)
        .map_err(|_| GatewayTxControlError::Metadata)?;
    let grant_id = BenchGrantId::from_bytes(
        payload[METADATA_BYTES + 1..METADATA_BYTES + 17]
            .try_into()
            .map_err(|_| GatewayTxControlError::InvalidPayloadLength)?,
    );
    let expires_at = PhysicalTimeUs::new(u64::from_le_bytes(
        payload[METADATA_BYTES + 17..]
            .try_into()
            .map_err(|_| GatewayTxControlError::InvalidPayloadLength)?,
    ));
    Ok(GatewayArmGrant {
        metadata,
        grant_id,
        expires_at,
    })
}

fn request(
    request_id: GatewayRequestId,
    payload: Vec<u8>,
) -> Result<GatewayPacket, GatewayTxControlError> {
    if request_id.value() == 0 {
        return Err(GatewayTxControlError::ZeroRequestId);
    }
    GatewayPacket::new(
        GatewayProtocolVersion::V1,
        GatewayPacketType::TxRequest,
        0,
        request_id,
        payload,
    )
    .map_err(|_| GatewayTxControlError::Envelope)
}
