use cansim_core::AdapterId;
use cansim_motor_target_v1::TargetCommand;
use cansim_physical::{
    BenchGrantId, GatewayPacket, GatewayPacketType, GatewayProtocolVersion, GatewayRequestId,
    GatewayTxControlError, HostReceiptTimeUs, PhysicalChannelId, arm_request, decode_arm_grant,
    disarm_request, move_to_request,
};

const GRANT: BenchGrantId = BenchGrantId::from_bytes([7; 16]);

#[test]
fn h2_control_packets_are_correlated_and_fixture_specific_not_raw_frames() {
    let arm = arm_request(GatewayRequestId::new(1)).unwrap();
    let move_to = move_to_request(
        GatewayRequestId::new(2),
        GRANT,
        TargetCommand::move_to(725).unwrap(),
    )
    .unwrap();
    let disarm = disarm_request(GatewayRequestId::new(3), GRANT).unwrap();
    assert_eq!(arm.packet_type(), GatewayPacketType::TxRequest);
    assert_eq!(arm.payload(), [1]);
    assert_eq!(
        move_to.payload(),
        &[
            2, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 0xd5, 0x02, 1
        ]
    );
    assert_eq!(
        disarm.payload(),
        &[3, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7]
    );
}

#[test]
fn zero_request_id_cannot_create_a_control_packet() {
    assert_eq!(
        arm_request(GatewayRequestId::new(0)),
        Err(GatewayTxControlError::ZeroRequestId)
    );
}

#[test]
fn arm_grant_requires_matching_request_and_preserves_gateway_metadata() {
    let mut payload = Vec::new();
    payload.extend_from_slice(&11_u64.to_le_bytes());
    payload.extend_from_slice(&12_u64.to_le_bytes());
    payload.extend_from_slice(&13_u64.to_le_bytes());
    payload.extend_from_slice(&14_u64.to_le_bytes());
    payload.push(0);
    payload.push(1);
    payload.extend_from_slice(&GRANT.bytes());
    payload.extend_from_slice(&99_u64.to_le_bytes());
    let packet = GatewayPacket::new(
        GatewayProtocolVersion::V1,
        GatewayPacketType::TxResult,
        0,
        GatewayRequestId::new(4),
        payload,
    )
    .unwrap();
    let grant = decode_arm_grant(
        &packet,
        GatewayRequestId::new(4),
        AdapterId::new(7),
        PhysicalChannelId::new(0),
        HostReceiptTimeUs::new(50),
    )
    .unwrap();
    assert_eq!(grant.grant_id(), GRANT);
    assert_eq!(grant.expires_at().value(), 99);
    assert_eq!(grant.metadata().scope().adapter(), AdapterId::new(7));
    assert_eq!(
        decode_arm_grant(
            &packet,
            GatewayRequestId::new(5),
            AdapterId::new(7),
            PhysicalChannelId::new(0),
            HostReceiptTimeUs::new(50)
        ),
        Err(GatewayTxControlError::RequestIdMismatch)
    );
}
