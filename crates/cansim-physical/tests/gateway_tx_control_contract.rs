use cansim_motor_target_v1::TargetCommand;
use cansim_physical::{
    BenchGrantId, GatewayPacketType, GatewayRequestId, GatewayTxControlError, arm_request,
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
