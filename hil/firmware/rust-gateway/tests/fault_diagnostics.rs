use cansim_physical::{GatewayRequestId, gateway_fault_payload_v2::*, gateway_packet_v2::*};
use cansim_rust_gateway_experiment::diagnostics::{FaultCollector, PlatformFailure, report_json};
use cansim_rust_gateway_experiment::{Fault, Guarded};

#[test]
fn first_failure_is_queryable_without_calling_can_status() {
    use cansim_rust_gateway_experiment::diagnostics::STATUS_NOT_SAMPLED;
    let mut runtime = Guarded::new(7, 1);
    let failure = PlatformFailure::sdk(FaultStage::CanReceive, 259);
    // This is the same entry point used by the firmware: no callback into the
    // potentially wedged driver is needed before entering Failed.
    failure.record_without_status(&mut runtime, Some(123));
    runtime.source_failed(123);
    PlatformFailure::sdk(FaultStage::Alerts, 999).record_without_status(&mut runtime, Some(124));
    let mut host = FaultCollector::new(GatewayRequestId::new(77)).unwrap();
    for b in host.request() {
        runtime.receive_byte(b, 125).unwrap();
    }
    let bytes = runtime.output().unwrap();
    runtime.complete_write(bytes.len()).unwrap();
    host.feed(&bytes).unwrap();
    let first = host.report().unwrap().first.unwrap();
    assert_eq!(first.stage, FaultStage::CanReceive);
    assert_eq!(first.error_code, 259);
    assert_eq!(first.status, Err(STATUS_NOT_SAMPLED));
    assert_eq!(runtime.failure(), Some(Fault::Source));
    assert!(
        runtime
            .dispatch(126, |_| panic!("no CAN authority"))
            .is_err()
    );
    let json: serde_json::Value =
        serde_json::from_str(&report_json(host.report().unwrap(), host.request_id())).unwrap();
    assert_eq!(
        json["first_fault"]["can_status"]["sdk_code"],
        STATUS_NOT_SAMPLED
    );
    assert_eq!(
        json["first_fault"]["can_status"]["disposition"],
        "not_sampled_or_sdk_error_check_image"
    );
    // The wire format carries no producer identity: an older peer can emit
    // the same number as an SDK error, so the projection stays ambiguous.
    let foreign = FaultReport {
        first: Some(FirstFault {
            status: Err(STATUS_NOT_SAMPLED),
            ..first
        }),
        ..host.report().unwrap()
    };
    let foreign_json: serde_json::Value =
        serde_json::from_str(&report_json(foreign, host.request_id())).unwrap();
    assert_eq!(
        foreign_json["first_fault"]["can_status"]["disposition"],
        "not_sampled_or_sdk_error_check_image"
    );
}

fn query(r: &mut Guarded, id: u32) {
    for byte in GatewayPacketV2Codec::encode(&fault_request(GatewayRequestId::new(id)).unwrap()) {
        r.receive_byte(byte, 20).unwrap();
    }
}
#[test]
fn native_startup_fixture_is_actual_rust_producer_output() {
    use cansim_physical::gateway_session_payload_v2::SessionPayloadV2;
    let mut r = Guarded::new(7, 1);
    let discover = GatewayPacketV2Codec::encode(
        &SessionPayloadV2::Discover
            .to_packet(GatewayRequestId::new(1))
            .unwrap(),
    );
    let exchange = |r: &mut Guarded, input: &[u8]| {
        for b in input {
            r.receive_byte(*b, 20).unwrap();
        }
        let bytes = r.output().unwrap();
        r.complete_write(bytes.len()).unwrap();
        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
    };
    let idle = exchange(&mut r, &discover);
    r.record_first_fault(FirstFault {
        reason: FaultReason::CanAlert,
        stage: FaultStage::Alerts,
        device_time_us: Some(123),
        error_code: -1102,
        alerts: Some(0x200),
        status: Err(258),
    });
    r.source_failed(123);
    let failed = exchange(&mut r, &discover);
    let fault = exchange(
        &mut r,
        &GatewayPacketV2Codec::encode(&fault_request(GatewayRequestId::new(1001)).unwrap()),
    );
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../fixtures/rust-first-fault-synthetic.json"
    ))
    .unwrap();
    assert_eq!(fixture["idle"], idle);
    assert_eq!(fixture["failed"], failed);
    assert_eq!(fixture["fault"], fault);
}

#[test]
fn actual_peer_fragmented_host_and_saved_json_keep_first_cause_and_no_authority() {
    let mut r = Guarded::new(u64::MAX, 1);
    let mut host = FaultCollector::new(GatewayRequestId::new(77)).unwrap();
    let failure = PlatformFailure::sdk(FaultStage::CanReceive, 259);
    let status = CanStatus {
        state: 1,
        tx_errors: 2,
        rx_errors: 3,
        rx_missed: 4,
        rx_overruns: 5,
        bus_errors: 6,
        arbitration_lost: 7,
        rx_queued: 8,
        tx_queued: 0,
    };
    let first = failure.snapshot(Some(u64::MAX), Ok(status));
    r.record_first_fault(first);
    r.source_failed(1);
    for b in host.request() {
        r.receive_byte(b, 2).unwrap();
    }
    let wire = r.output().unwrap();
    r.complete_write(wire.len()).unwrap();
    for chunk in wire.chunks(1) {
        host.feed(chunk).unwrap();
    }
    let report = host.report().unwrap();
    assert_eq!(report.first, Some(first));
    assert_eq!(report.capture_epoch, 0);
    let json = report_json(report, host.request_id());
    let path = std::env::temp_dir().join(format!("cansim-r4-{}.json", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    use std::io::Write;
    file.write_all(json.as_bytes()).unwrap();
    file.sync_all().unwrap();
    drop(file);
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(saved["boot"], u64::MAX.to_string());
    assert_eq!(saved["first_fault"]["device_time_us"], u64::MAX.to_string());
    assert_eq!(saved["first_fault"]["can_status"]["rx_missed"], 4);
    std::fs::remove_file(path).unwrap();
    assert_eq!(r.failure(), Some(Fault::Source));
    assert!(r.output().is_none());
    assert!(r.dispatch(3, |_| panic!("no CAN authority")).is_err());
    let mut wrong = FaultCollector::new(GatewayRequestId::new(78)).unwrap();
    assert!(wrong.feed(&wire).is_err());
    assert!(wrong.report().is_none());
    assert!(wrong.feed(&wire).is_err());
    let mut corrupt = wire;
    corrupt[4] ^= 0x80;
    let mut bad = FaultCollector::new(GatewayRequestId::new(77)).unwrap();
    assert!(bad.feed(&corrupt).is_err());
    assert!(bad.report().is_none());
}

#[test]
fn healthy_query_is_passive_and_malformed_query_cannot_create_a_report() {
    let mut r = Guarded::new(7, 1);
    query(&mut r, 77);
    let bytes = r.output().unwrap();
    r.complete_write(bytes.len()).unwrap();
    let report =
        FaultReport::decode(&GatewayPacketV2Codec::decode_framed(&bytes).unwrap()).unwrap();
    assert_eq!(report.first, None);
    assert_eq!(report.capture_epoch, 0);
    assert_eq!(r.failure(), None);
    assert_eq!(
        r.state(),
        cansim_physical::gateway_session_payload_v2::CaptureStateV2::Idle
    );
    let bad = GatewayPacketV2::new(
        GatewayPacketV2Type::FaultQuery,
        GatewayRequestId::new(78),
        vec![2],
    )
    .unwrap();
    for b in GatewayPacketV2Codec::encode(&bad) {
        r.receive_byte(b, 21).unwrap();
    }
    assert!(r.output().is_none());
}

#[test]
fn actual_non_write_reducer_fault_is_queryable_but_uncertain_write_never_reopens() {
    let mut r = Guarded::new(7, 1);
    assert!(!r.dispatch(20, |_| panic!("no intent")).unwrap());
    let failure = r
        .dispatch(19, |_| panic!("clock fault before enqueue"))
        .unwrap_err();
    assert_eq!(failure, Fault::Clock);
    let context = PlatformFailure::runtime(FaultStage::Dispatch, failure);
    // A later successful clock sample must not mask the unavailable clock
    // which CAUSED this failure. It is not an event-time measurement.
    let first = context.snapshot(Some(21), Err(259));
    r.record_first_fault(first);
    r.source_failed(21);
    query(&mut r, 77);
    let bytes = r
        .output()
        .expect("passive report survives non-write reducer fault");
    assert_eq!(
        FaultReport::decode(&GatewayPacketV2Codec::decode_framed(&bytes).unwrap())
            .unwrap()
            .first,
        Some(first)
    );
    r.complete_write(bytes.len()).unwrap();
    assert_eq!(r.failure(), Some(Fault::Clock));
    r.write_failed();
    r.source_failed(22);
    query(&mut r, 78);
    assert!(r.output().is_none());
    assert_eq!(r.failure(), Some(Fault::Clock));
}

#[test]
fn clock_failure_cannot_gain_a_timestamp_from_a_later_successful_read() {
    let context = PlatformFailure::runtime(FaultStage::Dispatch, Fault::Clock);
    assert_eq!(context.snapshot(Some(21), Err(259)).device_time_us, None);
}

#[test]
fn host_conflict_and_byte_exhaustion_cannot_be_repaired_by_a_later_good_reply() {
    let first = FaultReport {
        boot: 7,
        configuration: 1,
        capture_epoch: 0,
        first: None,
    };
    let id = GatewayRequestId::new(77);
    let wire = GatewayPacketV2Codec::encode(&first.to_packet(id).unwrap());
    let mut host = FaultCollector::new(id).unwrap();
    host.feed(&wire).unwrap();
    let changed = FaultReport { boot: 8, ..first };
    assert!(
        host.feed(&GatewayPacketV2Codec::encode(
            &changed.to_packet(id).unwrap()
        ))
        .is_err()
    );
    assert!(host.report().is_none());
    assert!(host.feed(&wire).is_err());
    let mut full = FaultCollector::new(id).unwrap();
    assert!(full.feed(&[0; 8193]).is_err());
    assert!(full.feed(&wire).is_err());
}

#[test]
fn failed_peer_reports_first_cause_without_recovery_and_closes_after_short_write() {
    let mut r = Guarded::new(7, 1);
    let first = FirstFault {
        reason: FaultReason::CanAlert,
        stage: FaultStage::Alerts,
        device_time_us: Some(10),
        error_code: -1102,
        alerts: Some(512),
        status: Err(259),
    };
    r.record_first_fault(first);
    r.source_failed(10);
    r.record_first_fault(FirstFault {
        error_code: 999,
        ..first
    });
    query(&mut r, 77);
    let bytes = r.output().unwrap();
    let packet = GatewayPacketV2Codec::decode_framed(&bytes).unwrap();
    assert_eq!(packet.request_id(), GatewayRequestId::new(77));
    assert_eq!(FaultReport::decode(&packet).unwrap().first, Some(first));
    assert_eq!(r.failure(), Some(Fault::Source));
    assert!(
        r.dispatch(21, |_| panic!("diagnostics cannot enqueue CAN"))
            .is_err()
    );
    assert!(r.complete_write(bytes.len() - 1).is_err());
    r.source_failed(22);
    query(&mut r, 78);
    assert!(r.output().is_none());
}
