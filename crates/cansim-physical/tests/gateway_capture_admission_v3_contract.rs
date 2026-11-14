use cansim_physical::gateway_capabilities_v3::GatewayCapabilitiesV3;
use cansim_physical::gateway_capture_admission_v3::*;
use cansim_physical::gateway_evidence_payload_v3::*;
use cansim_physical::gateway_packet_v3::*;
use cansim_physical::gateway_session_payload_v2::{CaptureProposalV2, CaptureStateV2};
use cansim_physical::gateway_session_payload_v3::*;
use cansim_physical::{GatewayPacketDecodeError, GatewayRequestId, HostReceiptTimeUs};
fn bytes(name: &str) -> Vec<u8> {
    let fixtures = [
        include_str!("../../../hil/fixtures/gateway-session-payload-v3.hex"),
        include_str!("../../../hil/fixtures/gateway-receive-v3.hex"),
    ]
    .concat();
    let hex = fixtures
        .lines()
        .find_map(|line| {
            let (key, hex) = line.split_once(' ')?;
            (key == name).then_some(hex)
        })
        .unwrap();
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}
fn packet(name: &str) -> GatewayPacketV3 {
    GatewayPacketV3Codec::decode_framed(&bytes(name)).unwrap()
}
fn profile() -> GatewayCapabilitiesV3 {
    GatewayCapabilitiesV3 {
        nominal_bitrate_bps: 500000,
        supports_classic_can: true,
        supports_can_fd: true,
        data_bitrate_bps: Some(2000000),
    }
}
fn host() -> CaptureAdmissionV3 {
    CaptureAdmissionV3::new(
        GatewayRequestId::new(1),
        CaptureProposalV2 {
            boot: 7,
            predecessor_epoch: 2,
            nonce: [0x11; 16],
        },
        profile(),
    )
    .unwrap()
}
fn feed(h: &mut CaptureAdmissionV3, p: GatewayPacketV3) -> CaptureAdmissionKindV3 {
    h.ingest(p, HostReceiptTimeUs::new(9000)).classification
}
fn active() -> CaptureAdmissionV3 {
    let mut h = host();
    feed(&mut h, packet("ready"));
    h
}
#[test]
fn actual_c_ready_and_full_fd_frame_admit_at_every_serial_split() {
    let wire = [bytes("report"), bytes("ready"), bytes("fd64")].concat();
    for split in 0..=wire.len() {
        let mut h = host();
        let mut decoder = GatewayPacketV3StreamDecoder::new();
        let mut frames = decoder.push(&wire[..split]);
        frames.extend(decoder.push(&wire[split..]));
        let records: Vec<_> = frames
            .into_iter()
            .map(|p| h.ingest_decoded(p, HostReceiptTimeUs::new(9000)).unwrap())
            .collect();
        assert!(matches!(
            records[0].classification,
            CaptureAdmissionKindV3::Bootstrap { concern: None }
        ));
        assert!(matches!(
            records[1].classification,
            CaptureAdmissionKindV3::Ready {
                duplicate: false,
                ..
            }
        ));
        assert!(matches!(
            records[2].classification,
            CaptureAdmissionKindV3::Evidence { concern: None, .. }
        ));
        assert_eq!(records[2].packet, packet("fd64"));
        assert_eq!(records[2].received_at, HostReceiptTimeUs::new(9000));
        assert_eq!(h.next_sequence(), Some(43));
        assert_eq!(h.state(), CaptureAdmissionStateV3::Capturing);
    }
}
#[test]
fn metadata_faults_preserve_horizon_and_latch_against_healthy_tail() {
    for case in 0..6 {
        let mut h = active();
        let mut e = EvidencePayloadV3::decode(&packet("fd64")).unwrap();
        match case {
            0 => e.metadata.identity.boot += 1,
            1 => e.metadata.identity.nonce[0] ^= 1,
            2 => e.metadata.configuration += 1,
            3 => e.metadata.stream_sequence += 1,
            4 => e.metadata.stream_sequence -= 1,
            _ => e.metadata.device_time_us -= 1,
        }
        assert!(matches!(
            feed(&mut h, e.to_packet().unwrap()),
            CaptureAdmissionKindV3::Fault(_)
        ));
        let first = h.first_fault();
        assert!(first.is_some());
        assert_eq!(h.next_sequence(), Some(42));
        feed(&mut h, packet("fd64"));
        feed(&mut h, packet("ready"));
        assert_eq!(h.first_fault(), first);
        assert_eq!(h.next_sequence(), Some(42));
    }
}
#[test]
fn ready_retry_during_stop_does_not_rewind_and_duplicate_stop_does_not_reopen() {
    let mut h = active();
    feed(&mut h, packet("fd64"));
    h.begin_stop(GatewayRequestId::new(1)).unwrap();
    assert!(matches!(
        feed(&mut h, packet("ready")),
        CaptureAdmissionKindV3::Ready {
            duplicate: true,
            ..
        }
    ));
    assert_eq!(h.state(), CaptureAdmissionStateV3::Stopping);
    assert_eq!(h.next_sequence(), Some(43));
    for _ in 0..2 {
        assert!(matches!(
            feed(&mut h, packet("stopped")),
            CaptureAdmissionKindV3::Stopped {
                clean: true,
                next_sequence: 43
            }
        ));
    }
    assert_eq!(h.state(), CaptureAdmissionStateV3::Stopped);
    feed(&mut h, packet("fd64"));
    assert_eq!(h.state(), CaptureAdmissionStateV3::Failed);
}

fn ready_value() -> ReadyV3 {
    let SessionPayloadV3::Ready(v) = SessionPayloadV3::decode(&packet("ready")).unwrap() else {
        panic!()
    };
    v
}
fn ready_packet(v: ReadyV3) -> GatewayPacketV3 {
    SessionPayloadV3::Ready(v)
        .to_packet(GatewayRequestId::new(1))
        .unwrap()
}
fn frame_value() -> EvidencePayloadV3 {
    EvidencePayloadV3::decode(&packet("fd64")).unwrap()
}
#[test]
fn bootstrap_and_wrong_ready_cannot_seed_horizon_or_hide_first_gap() {
    for case in 0..4 {
        let mut h = host();
        feed(&mut h, packet("fd64"));
        assert_eq!(h.next_sequence(), None);
        let mut r = ready_value();
        match case {
            0 => r.proposal.nonce[0] ^= 1,
            1 => r.capabilities.data_bitrate_bps = Some(1000000),
            2 => r.next_sequence = u64::MAX,
            _ => r.capabilities.nominal_bitrate_bps = 250000,
        };
        assert!(matches!(
            feed(&mut h, ready_packet(r)),
            CaptureAdmissionKindV3::Bootstrap {
                concern: Some(CaptureAdmissionFaultV3::MismatchedReady)
            }
        ));
        assert_eq!(h.state(), CaptureAdmissionStateV3::AwaitingReady);
        assert_eq!(h.next_sequence(), None);
        feed(&mut h, packet("ready"));
        let mut e = frame_value();
        e.metadata.stream_sequence = 43;
        assert!(matches!(
            feed(&mut h, e.to_packet().unwrap()),
            CaptureAdmissionKindV3::Fault(CaptureAdmissionFaultV3::SequenceGap {
                expected: 42,
                observed: 43
            })
        ));
    }
    let mut h = host();
    let p = packet("ready");
    let wrong = GatewayPacketV3::new(
        p.packet_type(),
        GatewayRequestId::new(2),
        p.payload().to_vec(),
    )
    .unwrap();
    feed(&mut h, wrong);
    assert_eq!(h.next_sequence(), None);
}
#[test]
fn ingress_failure_is_bootstrap_before_ready_and_permanent_after_it() {
    let mut h = host();
    let error = GatewayPacketDecodeError::CobsMalformed;
    let raw = h
        .ingest_decoded(Err(error), HostReceiptTimeUs::new(5))
        .unwrap_err();
    assert!(raw.bootstrap);
    assert_eq!(raw.received_at, HostReceiptTimeUs::new(5));
    assert_eq!(h.first_fault(), None);
    feed(&mut h, packet("ready"));
    let mut bad = bytes("fd64");
    bad[10] ^= 1;
    let mut decoder = GatewayPacketV3StreamDecoder::new();
    let decoded = decoder.push(&bad).pop().unwrap();
    assert!(decoded.is_err());
    assert!(
        !h.ingest_decoded(decoded, HostReceiptTimeUs::new(6))
            .unwrap_err()
            .bootstrap
    );
    feed(&mut h, packet("fd64"));
    assert_eq!(
        h.first_fault(),
        Some(CaptureAdmissionFaultV3::EnvelopeFault)
    );
    assert_eq!(h.next_sequence(), Some(42));
}
#[test]
fn source_and_profile_concerns_consume_the_observed_event_but_never_recover() {
    use cansim_physical::gateway_evidence_payload_v2::{
        EvidenceControllerV2, EvidenceHealthV2, EvidenceLossQuantityV2, EvidenceLossReasonV2,
    };
    let bodies = [
        EvidenceBodyV3::Loss {
            quantity: EvidenceLossQuantityV2::Unknown,
            reason: EvidenceLossReasonV2::GatewayEgressQueueOverflow,
        },
        EvidenceBodyV3::Health(EvidenceHealthV2::Faulted),
        EvidenceBodyV3::Controller(EvidenceControllerV2::BusOff),
        EvidenceBodyV3::Capabilities {
            nominal_bitrate_bps: 500000,
            supports_classic_can: true,
            supports_can_fd: true,
            data_bitrate_bps: Some(1000000),
        },
    ];
    for body in bodies {
        let mut h = active();
        let mut e = frame_value();
        e.body = body;
        assert!(matches!(
            feed(&mut h, e.to_packet().unwrap()),
            CaptureAdmissionKindV3::Evidence {
                concern: Some(_),
                ..
            }
        ));
        assert_eq!(h.next_sequence(), Some(43));
        let first = h.first_fault();
        h.begin_stop(GatewayRequestId::new(1)).unwrap();
        assert!(matches!(
            feed(&mut h, packet("stopped")),
            CaptureAdmissionKindV3::Stopped { clean: false, .. }
        ));
        assert_eq!(h.state(), CaptureAdmissionStateV3::Failed);
        feed(&mut h, packet("ready"));
        assert_eq!(h.first_fault(), first);
    }
    let mut classic = profile();
    classic.supports_can_fd = false;
    classic.data_bitrate_bps = None;
    let mut h =
        CaptureAdmissionV3::new(GatewayRequestId::new(1), ready_value().proposal, classic).unwrap();
    let mut r = ready_value();
    r.capabilities = classic;
    feed(&mut h, ready_packet(r));
    assert!(matches!(
        feed(&mut h, packet("fd64")),
        CaptureAdmissionKindV3::Evidence {
            concern: Some(CaptureAdmissionFaultV3::ProfileChanged),
            ..
        }
    ));
    assert_eq!(h.next_sequence(), Some(43));
}
#[test]
fn stop_requires_exact_request_identity_horizon_and_monotonic_boundary() {
    for case in 0..4 {
        let mut h = active();
        feed(&mut h, packet("fd64"));
        h.begin_stop(GatewayRequestId::new(1)).unwrap();
        let SessionPayloadV3::Stopped {
            mut identity,
            mut next_sequence,
            mut device_time_us,
        } = SessionPayloadV3::decode(&packet("stopped")).unwrap()
        else {
            panic!()
        };
        let mut request = 1;
        match case {
            0 => identity.nonce[0] ^= 1,
            1 => next_sequence += 1,
            2 => device_time_us = 999,
            _ => request = 2,
        };
        let p = SessionPayloadV3::Stopped {
            identity,
            next_sequence,
            device_time_us,
        }
        .to_packet(GatewayRequestId::new(request))
        .unwrap();
        assert!(matches!(
            feed(&mut h, p),
            CaptureAdmissionKindV3::Fault(CaptureAdmissionFaultV3::StopBoundary)
        ));
        assert_eq!(h.next_sequence(), Some(43));
        assert!(matches!(
            feed(&mut h, packet("stopped")),
            CaptureAdmissionKindV3::Stopped { clean: false, .. }
        ));
    }
}
#[test]
fn sequence_exhaustion_does_not_wrap_or_invent_a_clean_stop() {
    let mut r = ready_value();
    r.next_sequence = u64::MAX - 1;
    let mut h = host();
    feed(&mut h, ready_packet(r));
    let mut e = frame_value();
    e.metadata.stream_sequence = u64::MAX - 1;
    assert!(matches!(
        feed(&mut h, e.to_packet().unwrap()),
        CaptureAdmissionKindV3::Evidence { concern: None, .. }
    ));
    assert_eq!(h.next_sequence(), Some(u64::MAX));
    e.metadata.stream_sequence = u64::MAX;
    assert!(matches!(
        feed(&mut h, e.to_packet().unwrap()),
        CaptureAdmissionKindV3::Fault(CaptureAdmissionFaultV3::CounterExhausted)
    ));
    assert_eq!(h.next_sequence(), Some(u64::MAX));
}
#[test]
fn passive_reports_match_profile_and_state_without_confirming_stop() {
    for stopping in [false, true] {
        for state in [
            CaptureStateV2::Capturing,
            CaptureStateV2::Stopping,
            CaptureStateV2::Stopped,
            CaptureStateV2::Failed,
        ] {
            let mut h = active();
            if stopping {
                h.begin_stop(GatewayRequestId::new(2)).unwrap();
            }
            let r = DiscoveryReportV3 {
                boot: 7,
                configuration: 11,
                capture_epoch: 3,
                state,
                capabilities: profile(),
            };
            let got = feed(
                &mut h,
                SessionPayloadV3::DiscoveryReport(r)
                    .to_packet(GatewayRequestId::new(99))
                    .unwrap(),
            );
            let accepted = state == CaptureStateV2::Capturing
                || (stopping && state == CaptureStateV2::Stopping);
            assert_eq!(matches!(got, CaptureAdmissionKindV3::Control(_)), accepted);
            assert_eq!(h.next_sequence(), Some(42));
            assert_ne!(h.state(), CaptureAdmissionStateV3::Stopped);
        }
    }
    let mut h = active();
    let mut caps = profile();
    caps.data_bitrate_bps = Some(4000000);
    let r = DiscoveryReportV3 {
        boot: 7,
        configuration: 11,
        capture_epoch: 3,
        state: CaptureStateV2::Capturing,
        capabilities: caps,
    };
    assert!(matches!(
        feed(
            &mut h,
            SessionPayloadV3::DiscoveryReport(r)
                .to_packet(GatewayRequestId::new(99))
                .unwrap()
        ),
        CaptureAdmissionKindV3::Fault(CaptureAdmissionFaultV3::ProfileChanged)
    ));
}

#[test]
fn stop_preparation_and_start_refusal_keep_explicit_order_and_identity() {
    let mut h = host();
    assert!(h.begin_stop(GatewayRequestId::new(1)).is_err());
    let p = packet("refused");
    let foreign = GatewayPacketV3::new(
        p.packet_type(),
        GatewayRequestId::new(2),
        p.payload().to_vec(),
    )
    .unwrap();
    assert!(matches!(
        feed(&mut h, foreign),
        CaptureAdmissionKindV3::Bootstrap { concern: None }
    ));
    assert!(matches!(
        feed(&mut h, p),
        CaptureAdmissionKindV3::Fault(CaptureAdmissionFaultV3::StartRefused)
    ));
    feed(&mut h, packet("ready"));
    assert_eq!(h.next_sequence(), None);
    let mut h = active();
    assert!(h.begin_stop(GatewayRequestId::new(0)).is_err());
    assert_eq!(h.state(), CaptureAdmissionStateV3::Capturing);
    h.begin_stop(GatewayRequestId::new(1)).unwrap();
    assert!(h.begin_stop(GatewayRequestId::new(2)).is_err());
    assert_eq!(h.state(), CaptureAdmissionStateV3::Stopping);
}
#[test]
fn malformed_current_body_cannot_advance_horizon() {
    let mut h = active();
    let p = packet("fd64");
    let mut bytes = p.payload().to_vec();
    bytes.push(0);
    let bad = GatewayPacketV3::new(p.packet_type(), p.request_id(), bytes).unwrap();
    assert!(matches!(
        feed(&mut h, bad),
        CaptureAdmissionKindV3::Fault(CaptureAdmissionFaultV3::InvalidPayload)
    ));
    assert_eq!(h.next_sequence(), Some(42));
}
