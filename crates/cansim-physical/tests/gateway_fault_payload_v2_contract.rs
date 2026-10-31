use cansim_physical::{GatewayRequestId, gateway_fault_payload_v2::*, gateway_packet_v2::*};

#[test]
fn fault_report_is_versioned_exact_and_retains_unavailable_values() {
    let report = FaultReport {
        boot: 7,
        configuration: 1,
        capture_epoch: 3,
        first: Some(FirstFault {
            reason: FaultReason::CanAlert,
            stage: FaultStage::Alerts,
            device_time_us: Some(1234),
            error_code: -1102,
            alerts: Some(128),
            status: Err(259),
        }),
    };
    let packet = report.to_packet(GatewayRequestId::new(17)).unwrap();
    let bytes = GatewayPacketV2Codec::encode(&packet);
    let decoded = GatewayPacketV2Codec::decode_framed(&bytes).unwrap();
    assert_eq!(FaultReport::decode(&decoded), Ok(report));
    assert!(packet.payload().len() <= 114);
    let mut malformed = packet.payload().to_vec();
    malformed[0] = 2;
    assert!(
        FaultReport::decode(
            &GatewayPacketV2::new(packet.packet_type(), packet.request_id(), malformed).unwrap()
        )
        .is_err()
    );
    let mut trailing = packet.payload().to_vec();
    trailing.push(0);
    assert!(
        FaultReport::decode(
            &GatewayPacketV2::new(packet.packet_type(), packet.request_id(), trailing).unwrap()
        )
        .is_err()
    );
    assert!(report.to_packet(GatewayRequestId::new(0)).is_err());
    assert!(decode_fault_request(&fault_request(GatewayRequestId::new(17)).unwrap()).is_ok());
    assert!(decode_fault_request(&decoded).is_err());
}

#[test]
fn first_latch_is_immutable_and_healthy_is_not_a_zero_valued_fault() {
    let mut latch = FirstFaultLatch::default();
    let first = FirstFault {
        reason: FaultReason::Sdk,
        stage: FaultStage::UartRead,
        device_time_us: None,
        error_code: 259,
        alerts: None,
        status: Err(-1),
    };
    assert_eq!(latch.get(), None);
    latch.record(first);
    latch.record(FirstFault {
        error_code: 99,
        ..first
    });
    assert_eq!(latch.get(), Some(first));
    for value in [None, Some(first)] {
        let report = FaultReport {
            boot: 0,
            configuration: 1,
            capture_epoch: 0,
            first: value,
        };
        assert_eq!(
            FaultReport::decode(&report.to_packet(GatewayRequestId::new(1)).unwrap()),
            Ok(report)
        );
    }
}

#[test]
fn maximum_report_and_all_discriminants_are_strict() {
    let report = FaultReport {
        boot: u64::MAX,
        configuration: u64::MAX,
        capture_epoch: u64::MAX,
        first: Some(FirstFault {
            reason: FaultReason::CanAlert,
            stage: FaultStage::Alerts,
            device_time_us: Some(u64::MAX),
            error_code: i32::MIN,
            alerts: Some(u32::MAX),
            status: Ok(CanStatus {
                state: 3,
                tx_errors: 1,
                rx_errors: 2,
                rx_missed: 3,
                rx_overruns: 4,
                bus_errors: 5,
                arbitration_lost: 6,
                rx_queued: 7,
                tx_queued: 8,
            }),
        }),
    };
    let packet = report.to_packet(GatewayRequestId::new(1)).unwrap();
    assert_eq!(packet.payload().len(), 80);
    assert_eq!(FaultReport::decode(&packet), Ok(report));
    for (offset, value) in [
        (0, 2),
        (25, 2),
        (26, 255),
        (27, 255),
        (28, 2),
        (41, 2),
        (46, 2),
        (47, 4),
    ] {
        let mut b = packet.payload().to_vec();
        b[offset] = value;
        let bad = GatewayPacketV2::new(packet.packet_type(), packet.request_id(), b).unwrap();
        assert!(FaultReport::decode(&bad).is_err(), "offset{offset}");
    }
    for len in 0..packet.payload().len() {
        let bad = GatewayPacketV2::new(
            packet.packet_type(),
            packet.request_id(),
            packet.payload()[..len].to_vec(),
        )
        .unwrap();
        assert!(FaultReport::decode(&bad).is_err());
    }
}
