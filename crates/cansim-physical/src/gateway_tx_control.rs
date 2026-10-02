//! Fixture-specific H2 control packets above the generic gateway envelope.
//!
//! These values describe only arm, one validated motor-target command, and
//! disarm. They have no serial I/O or CAN-controller side effect.

use cansim_motor_target_v1::TargetCommand;

use crate::{
    BenchGrantId, GatewayPacket, GatewayPacketType, GatewayProtocolVersion, GatewayRequestId,
};

const ARM: u8 = 1;
const MOVE_TO: u8 = 2;
const DISARM: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayTxControlError {
    ZeroRequestId,
    Envelope,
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
