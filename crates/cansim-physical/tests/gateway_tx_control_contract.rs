use cansim_core::AdapterId;
use cansim_motor_target_v1::TargetCommand;
use cansim_physical::{
    BenchGrantId, GatewayPacket, GatewayPacketType, GatewayProtocolVersion, GatewayRequestId,
    GatewayTxControlError, GatewayTxRejectionReason, GatewayTxResponse, GatewayTxSession,
    HostReceiptTimeUs, PhysicalChannelId, arm_request, decode_arm_grant, decode_tx_accepted,
    decode_tx_terminal, disarm_request, move_to_request,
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

#[test]
fn controller_acceptance_and_terminal_result_are_distinct_correlated_facts() {
    let mut metadata = Vec::new();
    metadata.extend_from_slice(&11_u64.to_le_bytes());
    metadata.extend_from_slice(&12_u64.to_le_bytes());
    metadata.extend_from_slice(&13_u64.to_le_bytes());
    metadata.extend_from_slice(&14_u64.to_le_bytes());
    metadata.push(0);
    let accepted = GatewayPacket::new(
        GatewayProtocolVersion::V1,
        GatewayPacketType::TxResult,
        0,
        GatewayRequestId::new(8),
        [metadata.clone(), vec![2], 99_u64.to_le_bytes().to_vec()].concat(),
    )
    .unwrap();
    let terminal = GatewayPacket::new(
        GatewayProtocolVersion::V1,
        GatewayPacketType::TxResult,
        0,
        GatewayRequestId::new(8),
        [metadata, vec![3], 99_u64.to_le_bytes().to_vec(), vec![0]].concat(),
    )
    .unwrap();
    assert!(
        decode_tx_accepted(
            &accepted,
            GatewayRequestId::new(8),
            AdapterId::new(7),
            PhysicalChannelId::new(0),
            HostReceiptTimeUs::new(50)
        )
        .is_ok()
    );
    assert!(
        decode_tx_terminal(
            &terminal,
            GatewayRequestId::new(8),
            AdapterId::new(7),
            PhysicalChannelId::new(0),
            HostReceiptTimeUs::new(50)
        )
        .is_ok()
    );
}

#[test]
fn host_lifecycle_cannot_build_move_to_before_a_correlated_arm_grant() {
    let mut session = GatewayTxSession::new(AdapterId::new(7), PhysicalChannelId::new(0));
    assert_eq!(
        session.move_to(
            GatewayRequestId::new(2),
            TargetCommand::move_to(725).unwrap()
        ),
        Err(GatewayTxControlError::NotArmed)
    );
    assert!(session.begin_arm(GatewayRequestId::new(1)).is_ok());
    assert_eq!(
        session.begin_arm(GatewayRequestId::new(2)),
        Err(GatewayTxControlError::ArmAlreadyPending)
    );
}

#[test]
fn host_lifecycle_retains_every_h2_result_in_order_until_disarm_acknowledges() {
    let mut session = GatewayTxSession::new(AdapterId::new(7), PhysicalChannelId::new(0));
    let arm_request_id = GatewayRequestId::new(1);
    session.begin_arm(arm_request_id).unwrap();
    let grant = result_packet(
        arm_request_id,
        [
            vec![1],
            GRANT.bytes().to_vec(),
            99_u64.to_le_bytes().to_vec(),
        ]
        .concat(),
    );
    assert!(matches!(
        session
            .accept_result(&grant, HostReceiptTimeUs::new(50))
            .unwrap(),
        GatewayTxResponse::Armed(_)
    ));

    let move_request_id = GatewayRequestId::new(2);
    session
        .move_to(move_request_id, TargetCommand::move_to(725).unwrap())
        .unwrap();
    let accepted = result_packet(
        move_request_id,
        [vec![2], 99_u64.to_le_bytes().to_vec()].concat(),
    );
    assert!(matches!(
        session
            .accept_result(&accepted, HostReceiptTimeUs::new(51))
            .unwrap(),
        GatewayTxResponse::Accepted(_)
    ));
    let terminal = result_packet(
        move_request_id,
        [vec![3], 99_u64.to_le_bytes().to_vec(), vec![0]].concat(),
    );
    assert!(matches!(
        session
            .accept_result(&terminal, HostReceiptTimeUs::new(52))
            .unwrap(),
        GatewayTxResponse::Terminal(_)
    ));

    let disarm_request_id = GatewayRequestId::new(3);
    session.begin_disarm(disarm_request_id).unwrap();
    let disarmed = result_packet(disarm_request_id, vec![4]);
    assert!(matches!(
        session
            .accept_result(&disarmed, HostReceiptTimeUs::new(53))
            .unwrap(),
        GatewayTxResponse::Disarmed(_)
    ));
}

#[test]
fn explicit_gateway_rejection_consumes_the_one_command_but_keeps_disarm_available() {
    let mut session = GatewayTxSession::new(AdapterId::new(7), PhysicalChannelId::new(0));
    session.begin_arm(GatewayRequestId::new(1)).unwrap();
    let grant = result_packet(
        GatewayRequestId::new(1),
        [
            vec![1],
            GRANT.bytes().to_vec(),
            99_u64.to_le_bytes().to_vec(),
        ]
        .concat(),
    );
    session
        .accept_result(&grant, HostReceiptTimeUs::new(50))
        .unwrap();
    session
        .move_to(
            GatewayRequestId::new(2),
            TargetCommand::move_to(725).unwrap(),
        )
        .unwrap();
    let rejected = result_packet(GatewayRequestId::new(2), vec![5, 6]);
    assert!(matches!(
        session
            .accept_result(&rejected, HostReceiptTimeUs::new(51))
            .unwrap(),
        GatewayTxResponse::Rejected(rejection)
            if rejection.reason() == GatewayTxRejectionReason::ControllerQueueUnavailable
    ));
    assert_eq!(
        session.move_to(
            GatewayRequestId::new(3),
            TargetCommand::move_to(725).unwrap()
        ),
        Err(GatewayTxControlError::NotArmed)
    );
    assert!(session.begin_disarm(GatewayRequestId::new(4)).is_ok());
}

fn result_packet(request_id: GatewayRequestId, body: Vec<u8>) -> GatewayPacket {
    let mut payload = Vec::new();
    payload.extend_from_slice(&11_u64.to_le_bytes());
    payload.extend_from_slice(&12_u64.to_le_bytes());
    payload.extend_from_slice(&13_u64.to_le_bytes());
    payload.extend_from_slice(&14_u64.to_le_bytes());
    payload.push(0);
    payload.extend_from_slice(&body);
    GatewayPacket::new(
        GatewayProtocolVersion::V1,
        GatewayPacketType::TxResult,
        0,
        request_id,
        payload,
    )
    .unwrap()
}
