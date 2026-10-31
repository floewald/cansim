use cansim_physical::{
    GatewayRequestId, gateway_fault_payload_v2::*, gateway_packet_v2::*,
    gateway_restart_payload_v2::*,
};

fn diagnostics() -> RestartDiagnostics {
    RestartDiagnostics {
        reset_reason: 5,
        disposition: RetentionDisposition::Valid,
        previous: Some(Breadcrumb {
            boot: 7,
            sequence: 18,
            stage: 40,
            phase: ProgressPhase::Entered,
            device_time_us: Some(123),
            error_code: 0,
            alerts: 0,
        }),
    }
}
#[test]
fn restart_v2_is_bounded_strict_and_does_not_change_legacy_report() {
    let fault = FaultReport {
        boot: 8,
        configuration: 1,
        capture_epoch: 0,
        first: Some(FirstFault {
            reason: FaultReason::CanAlert,
            stage: FaultStage::Alerts,
            device_time_us: Some(789),
            error_code: -1102,
            alerts: Some(0x200),
            status: Ok(CanStatus {
                state: 1,
                tx_errors: 0,
                rx_errors: 0,
                rx_missed: 0,
                rx_overruns: 0,
                bus_errors: 1,
                arbitration_lost: 0,
                rx_queued: 0,
                tx_queued: 0,
            }),
        }),
    };
    let id = GatewayRequestId::new(1001);
    let legacy = fault.to_packet(id).unwrap();
    assert_eq!(legacy.payload().len(), 80);
    let report = RestartReport {
        fault,
        restart: diagnostics(),
    };
    let packet = report.to_packet(id).unwrap();
    assert_eq!(packet.payload().len(), 112);
    assert_eq!(RestartReport::decode(&packet).unwrap(), report);
    assert!(FaultReport::decode(&packet).is_err());
    assert!(RestartReport::decode(&legacy).is_err());
    assert_eq!(restart_request(id).unwrap().payload(), [2]);
    for index in 80..112 {
        let mut bytes = packet.payload().to_vec();
        // Shape and tags are tested separately; arbitrary scalar mutations can
        // be valid, so do not pretend this grammar is an integrity checksum.
        bytes.truncate(index);
        assert!(
            RestartReport::decode(
                &GatewayPacketV2::new(GatewayPacketV2Type::FaultReport, id, bytes).unwrap()
            )
            .is_err()
        );
    }
    let mut invalid = report;
    invalid.restart.disposition = RetentionDisposition::Excluded;
    assert!(invalid.to_packet(id).is_err());
    invalid = report;
    invalid.restart.previous.as_mut().unwrap().phase = ProgressPhase::Failed;
    invalid.restart.previous.as_mut().unwrap().error_code = -1102;
    assert!(invalid.to_packet(id).is_ok());
    invalid.restart.previous.as_mut().unwrap().stage = 255;
    assert!(invalid.to_packet(id).is_err());
    for (offset, value) in [(0, 16), (1, 4), (2, 255), (3, 0)] {
        let mut bytes = packet.payload().to_vec();
        bytes[80 + offset] = value;
        assert!(
            RestartReport::decode(
                &GatewayPacketV2::new(GatewayPacketV2Type::FaultReport, id, bytes).unwrap()
            )
            .is_err()
        );
    }
    let mut cold = report;
    cold.restart.reset_reason = 1;
    assert!(
        cold.to_packet(id).is_err(),
        "power-on cannot claim trustworthy previous data"
    );
}
#[test]
fn absent_restart_entry_is_canonical_and_does_not_claim_health() {
    let report = RestartReport {
        fault: FaultReport {
            boot: 8,
            configuration: 1,
            capture_epoch: 0,
            first: None,
        },
        restart: RestartDiagnostics {
            reset_reason: 1,
            disposition: RetentionDisposition::Excluded,
            previous: None,
        },
    };
    let id = GatewayRequestId::new(1002);
    let packet = report.to_packet(id).unwrap();
    assert_eq!(packet.payload().len(), 58);
    assert_eq!(RestartReport::decode(&packet).unwrap(), report);
    let mut bytes = packet.payload().to_vec();
    *bytes.last_mut().unwrap() = 1;
    assert!(
        RestartReport::decode(
            &GatewayPacketV2::new(GatewayPacketV2Type::FaultReport, id, bytes).unwrap()
        )
        .is_err()
    );
}
