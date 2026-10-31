use cansim_physical::{
    GatewayRequestId,
    gateway_fault_payload_v2::FaultReport,
    gateway_raw_restart_v3::{RawRestartReport, raw_restart_request},
    gateway_restart_payload_v2::{
        Breadcrumb, ProgressPhase, RestartDiagnostics, RestartReport, RetentionDisposition,
    },
};

#[test]
fn raw_reset_schema_roundtrips_substage_and_rejects_schema_two() {
    let id = GatewayRequestId::new(44);
    let report = RawRestartReport {
        restart: RestartReport {
            fault: FaultReport {
                boot: 8,
                configuration: 1,
                capture_epoch: 0,
                first: None,
            },
            restart: RestartDiagnostics {
                reset_reason: 7,
                disposition: RetentionDisposition::Valid,
                previous: Some(Breadcrumb {
                    boot: 7,
                    sequence: 42,
                    stage: 12,
                    phase: ProgressPhase::Entered,
                    device_time_us: Some(21),
                    error_code: 0,
                    alerts: 0,
                }),
            },
        },
        cpu0_raw: 16,
        cpu1_raw: 255,
    };
    let packet = report.to_packet(id).unwrap();
    assert_eq!(raw_restart_request(id).unwrap().payload(), [3]);
    assert_eq!(RawRestartReport::decode(&packet).unwrap(), report);
    assert!(RestartReport::decode(&packet).is_err());
    assert!(report.restart.to_packet(id).is_err());
    assert_eq!(packet.payload().len(), 60);
}

#[test]
fn schema3_maximum_fault_fits_existing_envelope_and_malformed_never_downgrades() {
    use cansim_physical::gateway_fault_payload_v2::{
        CanStatus, FaultReason, FaultStage, FirstFault,
    };
    use cansim_physical::gateway_packet_v2::{
        GatewayPacketV2, GatewayPacketV2Codec, GatewayPacketV2Type,
    };
    let id = GatewayRequestId::new(45);
    let report = RawRestartReport {
        restart: RestartReport {
            fault: FaultReport {
                boot: 8,
                configuration: 1,
                capture_epoch: 1,
                first: Some(FirstFault {
                    reason: FaultReason::CanAlert,
                    stage: FaultStage::Alerts,
                    device_time_us: Some(100),
                    error_code: -1,
                    alerts: Some(2),
                    status: Ok(CanStatus {
                        state: 1,
                        tx_errors: 0,
                        rx_errors: 0,
                        rx_missed: 0,
                        rx_overruns: 0,
                        bus_errors: 0,
                        arbitration_lost: 0,
                        rx_queued: 0,
                        tx_queued: 0,
                    }),
                }),
            },
            restart: RestartDiagnostics {
                reset_reason: 7,
                disposition: RetentionDisposition::Valid,
                previous: Some(Breadcrumb {
                    boot: 7,
                    sequence: 1,
                    stage: 11,
                    phase: ProgressPhase::Entered,
                    device_time_us: Some(10),
                    error_code: 0,
                    alerts: 0,
                }),
            },
        },
        cpu0_raw: 16,
        cpu1_raw: 9,
    };
    let packet = report.to_packet(id).unwrap();
    assert_eq!(
        packet.payload().len(),
        GatewayPacketV2Codec::MAX_PAYLOAD_BYTES
    );
    assert_eq!(
        RawRestartReport::decode(
            &GatewayPacketV2Codec::decode_framed(&GatewayPacketV2Codec::encode(&packet)).unwrap()
        )
        .unwrap(),
        report
    );
    for n in 0..packet.payload().len() {
        let partial = GatewayPacketV2::new(
            GatewayPacketV2Type::FaultReport,
            id,
            packet.payload()[..n].to_vec(),
        )
        .unwrap();
        assert!(RawRestartReport::decode(&partial).is_err());
    }
}
