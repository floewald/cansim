use cansim_core::{CanCapturePoint, CanFrame, CanIdentifier};
use cansim_physical::{
    GatewayRequestId,
    gateway_evidence_payload_v2::EvidencePayloadV2,
    gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Codec, GatewayPacketV2Type as Kind},
    gateway_session_payload_v2::{CaptureStateV2, SessionPayloadV2},
};
use cansim_rust_gateway_experiment::{Fault, Runtime, Witness};

fn vector(key: &str) -> Vec<u8> {
    let text = include_str!("../../../fixtures/session-v2-rx-cli.hex");
    let hex = text
        .lines()
        .find_map(|line| {
            let (k, v) = line.split_once(' ')?;
            (k == key).then_some(v)
        })
        .unwrap();
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}
fn input(runtime: &mut Runtime, bytes: &[u8], at: u64) {
    for byte in bytes {
        runtime.receive_byte(*byte, at).unwrap();
    }
}
fn output(runtime: &mut Runtime) -> Vec<u8> {
    let bytes = runtime.output().unwrap();
    runtime.complete_write(bytes.len()).unwrap();
    bytes
}
fn packet(runtime: &Runtime) -> GatewayPacketV2 {
    GatewayPacketV2Codec::decode_framed(&runtime.output().unwrap()).unwrap()
}
fn frame() -> CanFrame {
    CanFrame::classic_data(CanIdentifier::standard(0x101).unwrap(), &[0x55, 0xaa]).unwrap()
}
fn active() -> Runtime {
    let mut r = Runtime::new(7, 11);
    input(&mut r, &vector("write.1"), 100);
    assert_eq!(output(&mut r), vector("read.1"));
    r
}

#[test]
fn actual_c_vectors_cover_discovery_fragmented_start_frame_and_stop() {
    let mut r = Runtime::new(7, 11);
    input(&mut r, &vector("write.0"), 0);
    assert_eq!(output(&mut r), vector("read.0"));
    for byte in vector("write.1") {
        r.receive_byte(byte, 100).unwrap();
    }
    assert_eq!(r.state(), CaptureStateV2::Starting);
    assert!(
        !r.observe(frame(), 101).unwrap(),
        "no capture before full Ready write"
    );
    assert_eq!(output(&mut r), vector("read.1"));
    assert_eq!(r.state(), CaptureStateV2::Capturing);
    assert!(r.observe(frame(), 110).unwrap());
    let evidence = packet(&r);
    assert_eq!(output(&mut r), vector("read.2"));
    assert!(matches!(
        EvidencePayloadV2::decode(&evidence).unwrap().body,
        cansim_physical::gateway_evidence_payload_v2::EvidenceBodyV2::Frame {
            capture_point: CanCapturePoint::AdapterBusCapture,
            ..
        }
    ));
    input(&mut r, &vector("write.2"), 120);
    assert_eq!(r.state(), CaptureStateV2::Stopping);
    assert!(!r.observe(frame(), 121).unwrap());
    assert_eq!(output(&mut r), vector("read.3"));
    assert_eq!(r.state(), CaptureStateV2::Stopped);
}

#[test]
fn retries_preserve_boundaries_but_stopped_start_and_foreign_stop_cannot_reactivate() {
    let mut r = active();
    input(&mut r, &vector("write.1"), 500);
    assert_eq!(output(&mut r), vector("read.1"));
    let stop = GatewayPacketV2Codec::decode_framed(&vector("write.2")).unwrap();
    let SessionPayloadV2::Stop(mut identity) = SessionPayloadV2::decode(&stop).unwrap() else {
        panic!()
    };
    identity.nonce[0] ^= 1;
    input(
        &mut r,
        &GatewayPacketV2Codec::encode(
            &SessionPayloadV2::Stop(identity)
                .to_packet(stop.request_id())
                .unwrap(),
        ),
        501,
    );
    assert_eq!(packet(&r).packet_type(), Kind::Refused);
    output(&mut r);
    assert_eq!(r.state(), CaptureStateV2::Capturing);
    input(&mut r, &vector("write.2"), 600);
    let closed = output(&mut r);
    input(&mut r, &vector("write.2"), 700);
    assert_eq!(output(&mut r), closed);
    input(&mut r, &vector("write.1"), 800);
    assert_eq!(packet(&r).packet_type(), Kind::Refused);
    output(&mut r);
    assert_eq!(r.state(), CaptureStateV2::Stopped);
}

#[test]
fn old_prefix_precedes_new_ready_and_one_reserved_transition_cannot_expand_queue() {
    let mut r = active();
    for at in 110..114 {
        assert!(r.observe(frame(), at).unwrap());
    }
    let SessionPayloadV2::Start(mut next) =
        SessionPayloadV2::decode(&GatewayPacketV2Codec::decode_framed(&vector("write.1")).unwrap())
            .unwrap()
    else {
        panic!()
    };
    next.predecessor_epoch = 1;
    next.nonce = [0x22; 16];
    input(
        &mut r,
        &GatewayPacketV2Codec::encode(
            &SessionPayloadV2::Start(next)
                .to_packet(GatewayRequestId::new(200))
                .unwrap(),
        ),
        120,
    );
    assert_eq!(r.queued(), 5);
    for sequence in 0..4 {
        let p = packet(&r);
        let e = EvidencePayloadV2::decode(&p).unwrap();
        assert_eq!(e.metadata.identity.capture_epoch, 1);
        assert_eq!(e.metadata.stream_sequence, sequence);
        output(&mut r);
    }
    let SessionPayloadV2::Ready(ready) = SessionPayloadV2::decode(&packet(&r)).unwrap() else {
        panic!()
    };
    assert_eq!(ready.capture_epoch, 2);
    assert_eq!(ready.next_sequence, 4);
    assert_eq!(r.state(), CaptureStateV2::Starting);
    output(&mut r);
    assert_eq!(r.state(), CaptureStateV2::Capturing);
}

#[test]
fn partial_write_overflow_clock_and_source_faults_are_permanent_not_recovery() {
    let mut partial = Runtime::new(7, 11);
    input(&mut partial, &vector("write.1"), 100);
    assert_eq!(partial.complete_write(1), Err(Fault::Write));
    assert_eq!(partial.state(), CaptureStateV2::Failed);
    assert!(partial.output().is_none());
    assert!(partial.receive_byte(0, 200).is_err());
    let mut full = active();
    for at in 110..114 {
        full.observe(frame(), at).unwrap();
    }
    assert_eq!(full.observe(frame(), 114), Err(Fault::Capacity));
    assert_eq!(
        full.queued(),
        4,
        "uncertain queued prefix is retained, not sent or cleared"
    );
    assert!(full.output().is_none());
    let mut source = active();
    source.fail(Fault::Source);
    assert!(source.observe(frame(), 200).is_err());
    assert!(source.output().is_none());
    let mut clock = active();
    assert_eq!(clock.observe(frame(), 99), Err(Fault::Clock));
}

#[test]
fn malformed_and_tx_requests_never_become_capture_or_transmission() {
    let mut r = Runtime::new(7, 11);
    input(&mut r, &[1; 200], 0);
    input(&mut r, &[0], 0);
    let tx = GatewayPacketV2::new(Kind::TxRequest, GatewayRequestId::new(9), vec![]).unwrap();
    input(&mut r, &GatewayPacketV2Codec::encode(&tx), 0);
    assert_eq!(r.state(), CaptureStateV2::Idle);
    assert!(r.output().is_none());
    input(&mut r, &vector("write.0"), 1);
    assert_eq!(output(&mut r), vector("read.0"));
}

#[test]
fn witness_only_marks_completed_steps_without_catchup_and_clock_failure_latches() {
    let mut w = Witness::new(0);
    assert_eq!(w.after_step(99_999), None);
    assert_eq!(w.after_step(100_000), Some(true));
    assert_eq!(w.after_step(1_000_000), Some(false));
    assert_eq!(w.after_step(1_000_001), None);
    assert_eq!(w.after_step(999_999), None);
    assert_eq!(
        w.after_step(2_000_000),
        None,
        "backwards clock disables witness, no recovery"
    );
}

#[test]
fn witness_latches_backwards_time_even_between_edges() {
    let mut w = Witness::new(0);
    assert_eq!(w.after_step(90_000), None);
    assert_eq!(w.after_step(80_000), None);
    assert_eq!(w.after_step(100_000), None);
    assert_eq!(w.after_step(2_000_000), None);
}

#[test]
fn sdk_timeout_is_idle_but_real_driver_failure_is_not_hidden() {
    use cansim_rust_gateway_experiment::sdk_idle;
    assert_eq!(sdk_idle::<usize>(Err(0x107), 0x107), Ok(None));
    assert_eq!(sdk_idle(Ok(1usize), 0x107), Ok(Some(1)));
    assert_eq!(sdk_idle::<usize>(Err(-1), 0x107), Err(-1));
}

#[test]
fn sdk_classic_frame_mapping_preserves_format_remote_dlc_and_rejects_near_misses() {
    use cansim_rust_gateway_experiment::capture_frame;
    assert_ne!(
        capture_frame(0x101, false, false, 2, &[1, 2]).unwrap(),
        capture_frame(0x101, true, false, 2, &[1, 2]).unwrap()
    );
    assert!(capture_frame(0x101, false, true, 8, &[]).is_ok());
    for (id, remote, dlc, data) in [
        (0x800, false, 2, &[1, 2][..]),
        (0x101, false, 9, &[0; 9][..]),
        (0x101, false, 2, &[1][..]),
        (0x101, true, 8, &[1][..]),
    ] {
        assert!(capture_frame(id, false, remote, dlc, data).is_err());
    }
}
#[test]
fn r6_raw_restart_query_is_explicit_and_never_downgrades() {
    use cansim_physical::{
        gateway_raw_restart_v3::{RawRestartReport, raw_restart_request},
        gateway_restart_payload_v2::{RestartDiagnostics, RetentionDisposition},
    };
    use cansim_rust_gateway_experiment::Guarded;
    let id = GatewayRequestId::new(123);
    let mut gateway = Guarded::new(7, 1);
    gateway.set_restart_diagnostics(RestartDiagnostics {
        reset_reason: 7,
        disposition: RetentionDisposition::Missing,
        previous: None,
    });
    gateway.set_raw_reset_reasons(16, 9);
    for b in GatewayPacketV2Codec::encode(&raw_restart_request(id).unwrap()) {
        gateway.receive_byte(b, 100).unwrap();
    }
    let response = GatewayPacketV2Codec::decode_framed(&gateway.output().unwrap()).unwrap();
    let report = RawRestartReport::decode(&response).unwrap();
    assert_eq!((report.cpu0_raw, report.cpu1_raw), (16, 9));
    assert_eq!(report.restart.fault.boot, 7);
}

#[test]
fn r6_returns_legacy_uart_stage_for_schema2_consumers() {
    use cansim_physical::gateway_restart_payload_v2::*;
    use cansim_rust_gateway_experiment::Guarded;
    let id = GatewayRequestId::new(124);
    let mut gateway = Guarded::new(7, 1);
    gateway.set_restart_diagnostics(RestartDiagnostics {
        reset_reason: 7,
        disposition: RetentionDisposition::Valid,
        previous: Some(Breadcrumb {
            boot: 6,
            sequence: 5,
            stage: 12,
            phase: ProgressPhase::Entered,
            device_time_us: Some(7),
            error_code: 0,
            alerts: 0,
        }),
    });
    gateway.set_raw_reset_reasons(16, 9);
    for b in GatewayPacketV2Codec::encode(&restart_request(id).unwrap()) {
        gateway.receive_byte(b, 100).unwrap();
    }
    let response = GatewayPacketV2Codec::decode_framed(&gateway.output().unwrap()).unwrap();
    assert_eq!(
        RestartReport::decode(&response)
            .unwrap()
            .restart
            .previous
            .unwrap()
            .stage,
        10
    );
}
