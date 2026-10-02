//! Fixture-specific H2 control packets above the generic gateway envelope.
//!
//! These values describe only arm, one validated motor-target command, and
//! disarm. They have no serial I/O or CAN-controller side effect.

use cansim_core::{AdapterId, CanTxId};
use cansim_motor_target_v1::TargetCommand;

use crate::{
    BenchGrantId, GatewayPacket, GatewayPacketType, GatewayProtocolVersion, GatewayRequestId,
    HostReceiptTimeUs, PhysicalChannelId, PhysicalEventMetadata, PhysicalTimeUs,
    PhysicalTxAccepted, PhysicalTxControllerFailure, PhysicalTxTerminalOutcome,
    PhysicalTxTerminalResult,
    gateway_device_payload::{METADATA_BYTES, decode_metadata},
};

const ARM: u8 = 1;
const MOVE_TO: u8 = 2;
const DISARM: u8 = 3;
const ACCEPTED: u8 = 2;
const TERMINAL: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayTxControlError {
    ZeroRequestId,
    Envelope,
    UnexpectedResponse,
    RequestIdMismatch,
    InvalidPayloadLength,
    Metadata,
    InvalidTerminalOutcome,
    ArmAlreadyPending,
    ArmNotPending,
    NotArmed,
}

/// Host-side, non-I/O lifecycle for one explicit H2 arm/grant session.
#[derive(Debug)]
pub struct GatewayTxSession {
    adapter: AdapterId,
    channel: PhysicalChannelId,
    state: GatewayTxSessionState,
}

#[derive(Debug, Clone, Copy)]
enum GatewayTxSessionState {
    Disarmed,
    ArmPending(GatewayRequestId),
    Armed(GatewayArmGrant),
    DisarmPending,
}

impl GatewayTxSession {
    #[must_use]
    pub const fn new(adapter: AdapterId, channel: PhysicalChannelId) -> Self {
        Self {
            adapter,
            channel,
            state: GatewayTxSessionState::Disarmed,
        }
    }

    pub fn begin_arm(
        &mut self,
        request_id: GatewayRequestId,
    ) -> Result<GatewayPacket, GatewayTxControlError> {
        if !matches!(self.state, GatewayTxSessionState::Disarmed) {
            return Err(GatewayTxControlError::ArmAlreadyPending);
        }
        let packet = arm_request(request_id)?;
        self.state = GatewayTxSessionState::ArmPending(request_id);
        Ok(packet)
    }

    pub fn accept_arm_grant(
        &mut self,
        packet: &GatewayPacket,
        received_at: HostReceiptTimeUs,
    ) -> Result<GatewayArmGrant, GatewayTxControlError> {
        let GatewayTxSessionState::ArmPending(request_id) = self.state else {
            return Err(GatewayTxControlError::ArmNotPending);
        };
        let grant = decode_arm_grant(packet, request_id, self.adapter, self.channel, received_at)?;
        self.state = GatewayTxSessionState::Armed(grant);
        Ok(grant)
    }

    pub fn move_to(
        &self,
        request_id: GatewayRequestId,
        command: TargetCommand,
    ) -> Result<GatewayPacket, GatewayTxControlError> {
        let GatewayTxSessionState::Armed(grant) = self.state else {
            return Err(GatewayTxControlError::NotArmed);
        };
        move_to_request(request_id, grant.grant_id(), command)
    }

    pub fn begin_disarm(
        &mut self,
        request_id: GatewayRequestId,
    ) -> Result<GatewayPacket, GatewayTxControlError> {
        let GatewayTxSessionState::Armed(grant) = self.state else {
            return Err(GatewayTxControlError::NotArmed);
        };
        let packet = disarm_request(request_id, grant.grant_id())?;
        self.state = GatewayTxSessionState::DisarmPending;
        Ok(packet)
    }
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

pub fn decode_tx_accepted(
    packet: &GatewayPacket,
    expected_request_id: GatewayRequestId,
    adapter: AdapterId,
    channel: PhysicalChannelId,
    received_at: HostReceiptTimeUs,
) -> Result<PhysicalTxAccepted, GatewayTxControlError> {
    let (metadata, body) =
        decode_result_prefix(packet, expected_request_id, adapter, channel, received_at)?;
    if body.len() != 9 || body[0] != ACCEPTED {
        return Err(GatewayTxControlError::InvalidPayloadLength);
    }
    let tx_id = CanTxId::new(u64::from_le_bytes(
        body[1..]
            .try_into()
            .map_err(|_| GatewayTxControlError::InvalidPayloadLength)?,
    ));
    Ok(PhysicalTxAccepted::new(metadata, tx_id))
}

pub fn decode_tx_terminal(
    packet: &GatewayPacket,
    expected_request_id: GatewayRequestId,
    adapter: AdapterId,
    channel: PhysicalChannelId,
    received_at: HostReceiptTimeUs,
) -> Result<PhysicalTxTerminalResult, GatewayTxControlError> {
    let (metadata, body) =
        decode_result_prefix(packet, expected_request_id, adapter, channel, received_at)?;
    if body.len() != 10 || body[0] != TERMINAL {
        return Err(GatewayTxControlError::InvalidPayloadLength);
    }
    let tx_id = CanTxId::new(u64::from_le_bytes(
        body[1..9]
            .try_into()
            .map_err(|_| GatewayTxControlError::InvalidPayloadLength)?,
    ));
    let outcome = match body[9] {
        0 => PhysicalTxTerminalOutcome::ControllerReportedSuccess,
        1 => PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::ArbitrationLost,
        ),
        2 => PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::NoAcknowledgement,
        ),
        3 => PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::BusOff,
        ),
        4 => PhysicalTxTerminalOutcome::ControllerReportedFailure(
            PhysicalTxControllerFailure::ControllerError,
        ),
        5 => PhysicalTxTerminalOutcome::Unknown,
        _ => return Err(GatewayTxControlError::InvalidTerminalOutcome),
    };
    Ok(PhysicalTxTerminalResult::new(metadata, tx_id, outcome))
}

fn decode_result_prefix(
    packet: &GatewayPacket,
    expected_request_id: GatewayRequestId,
    adapter: AdapterId,
    channel: PhysicalChannelId,
    received_at: HostReceiptTimeUs,
) -> Result<(PhysicalEventMetadata, &[u8]), GatewayTxControlError> {
    if expected_request_id.value() == 0 {
        return Err(GatewayTxControlError::ZeroRequestId);
    }
    if packet.packet_type() != GatewayPacketType::TxResult {
        return Err(GatewayTxControlError::UnexpectedResponse);
    }
    if packet.request_id() != expected_request_id {
        return Err(GatewayTxControlError::RequestIdMismatch);
    }
    if packet.payload().len() <= METADATA_BYTES {
        return Err(GatewayTxControlError::InvalidPayloadLength);
    }
    let metadata = decode_metadata(
        &packet.payload()[..METADATA_BYTES],
        adapter,
        channel,
        received_at,
    )
    .map_err(|_| GatewayTxControlError::Metadata)?;
    Ok((metadata, &packet.payload()[METADATA_BYTES..]))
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
