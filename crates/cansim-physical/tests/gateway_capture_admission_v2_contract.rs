//! Actual portable-runtime output through real framing/admission, no devices.
use cansim_physical::gateway_capture_admission_v2::*;
use cansim_physical::gateway_evidence_payload_v2::{
    EvidenceBodyV2, EvidenceLossQuantityV2, EvidenceLossReasonV2, EvidenceMetadataV2,
    EvidencePayloadV2,
};
use cansim_physical::gateway_packet_v2::{
    GatewayPacketV2, GatewayPacketV2Codec, GatewayPacketV2StreamDecoder,
};
use cansim_physical::gateway_session_payload_v2::{CaptureProposalV2, SessionPayloadV2};
use cansim_physical::{GatewayRequestId, HostReceiptTimeUs};
use std::collections::BTreeMap;

fn proposal(second: bool) -> CaptureProposalV2 {
    CaptureProposalV2 {
        boot: 7,
        predecessor_epoch: u64::from(second),
        nonce: if second { [0x22; 16] } else { [0x11; 16] },
    }
}
fn host(second: bool) -> CaptureAdmissionV2 {
    CaptureAdmissionV2::new(GatewayRequestId::new(99), proposal(second), 500000).unwrap()
}
fn vectors() -> BTreeMap<String, Vec<u8>> {
    let source = include_str!("../../../hil/fixtures/gateway-rx-runtime-v2.hex");
    assert_eq!(
        source.lines().next(),
        Some("# cansim-gateway-rx-runtime-v2")
    );
    let mut rows = BTreeMap::new();
    for line in source
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let (name, hex) = line.split_once(' ').unwrap();
        assert_eq!(hex.len() % 2, 0);
        let bytes = hex
            .as_bytes()
            .chunks_exact(2)
            .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
            .collect();
        assert!(rows.insert(name.to_owned(), bytes).is_none());
    }
    assert_eq!(rows.len(), 24);
    rows
}
fn feed(
    host: &mut CaptureAdmissionV2,
    bytes: &[u8],
    width: usize,
) -> Vec<CaptureAdmissionRecordV2> {
    let mut parser = GatewayPacketV2StreamDecoder::new();
    bytes
        .chunks(width)
        .enumerate()
        .flat_map(|(i, chunk)| {
            parser
                .push(chunk)
                .into_iter()
                .map(|p| host.ingest(p.unwrap(), HostReceiptTimeUs::new(i as u64 + 1)))
                .collect::<Vec<_>>()
        })
        .collect()
}
fn packet(rows: &BTreeMap<String, Vec<u8>>, name: &str) -> GatewayPacketV2 {
    GatewayPacketV2Codec::decode_framed(&rows[name]).unwrap()
}
#[test]
fn passive_discovery_and_cold_ready_precede_first_current_frame_at_every_split() {
    let rows = vectors();
    let bytes = [
        &rows["cold.0"][..],
        &rows["cold.1"][..],
        &rows["cold.2"][..],
    ]
    .concat();
    for split in 0..=bytes.len() {
        let mut h = host(false);
        let mut parser = GatewayPacketV2StreamDecoder::new();
        let mut out = parser.push(&bytes[..split]);
        out.extend(parser.push(&bytes[split..]));
        let records: Vec<_> = out
            .into_iter()
            .enumerate()
            .map(|(i, p)| h.ingest(p.unwrap(), HostReceiptTimeUs::new(i as u64 + 1)))
            .collect();
        assert!(matches!(
            records[0].classification,
            CaptureAdmissionKindV2::Bootstrap { .. }
        ));
        assert!(matches!(
            records[1].classification,
            CaptureAdmissionKindV2::Ready {
                duplicate: false,
                ..
            }
        ));
        let CaptureAdmissionKindV2::Evidence {
            ref value,
            concern: None,
        } = records[2].classification
        else {
            panic!("not current evidence");
        };
        assert_eq!(value.metadata.stream_sequence, 0);
        assert_eq!(value.metadata.identity.capture_epoch, 1);
        assert_eq!(value.metadata.device_time_us, 110);
        assert_eq!(records[2].received_at, HostReceiptTimeUs::new(3));
        assert_eq!(h.next_sequence(), Some(1));
        assert_eq!(h.state(), CaptureAdmissionStateV2::Capturing);
    }
}
#[test]
fn warm_replacement_keeps_old_prefix_and_immutable_retry_floor() {
    let rows = vectors();
    let bytes = (1..=6)
        .flat_map(|n| rows[&format!("warm.{n}")].clone())
        .collect::<Vec<_>>();
    for width in [1, 7, 256] {
        let mut h = host(true);
        let records = feed(&mut h, &bytes, width);
        assert!(
            records[..2]
                .iter()
                .all(|r| matches!(r.classification, CaptureAdmissionKindV2::Bootstrap { .. }))
        );
        let CaptureAdmissionKindV2::Ready {
            value: first,
            duplicate: false,
        } = records[2].classification
        else {
            panic!("missing Ready");
        };
        assert_eq!(first.next_sequence, 2);
        assert_eq!(first.capture_epoch, 2);
        let CaptureAdmissionKindV2::Ready {
            value: retry,
            duplicate: true,
        } = records[4].classification
        else {
            panic!("missing exact retry");
        };
        assert_eq!(first, retry);
        assert_eq!(h.next_sequence(), Some(4));
        assert_eq!(h.state(), CaptureAdmissionStateV2::Capturing);
        for (index, sequence) in [(3, 2), (5, 3)] {
            let CaptureAdmissionKindV2::Evidence {
                ref value,
                concern: None,
            } = records[index].classification
            else {
                panic!("not current");
            };
            assert_eq!(value.metadata.stream_sequence, sequence);
            assert_eq!(value.metadata.identity.nonce, [0x22; 16]);
        }
    }
}
#[test]
fn missing_initial_ready_cannot_hide_gap_with_bootstrap_frames() {
    let rows = vectors();
    let mut h = host(false);
    let bootstrap = h.ingest(packet(&rows, "lost.1"), HostReceiptTimeUs::new(1));
    assert!(matches!(
        bootstrap.classification,
        CaptureAdmissionKindV2::Bootstrap { .. }
    ));
    assert_eq!(h.next_sequence(), None);
    h.ingest(packet(&rows, "lost.2"), HostReceiptTimeUs::new(2));
    let gap = h.ingest(packet(&rows, "lost.3"), HostReceiptTimeUs::new(3));
    assert_eq!(
        gap.classification,
        CaptureAdmissionKindV2::Fault(CaptureAdmissionFaultV2::SequenceGap {
            expected: 0,
            observed: 1
        })
    );
    assert_eq!(h.next_sequence(), Some(0));
    assert_eq!(h.state(), CaptureAdmissionStateV2::Failed);
    h.ingest(packet(&rows, "lost.0"), HostReceiptTimeUs::new(4));
    h.ingest(packet(&rows, "lost.1"), HostReceiptTimeUs::new(5));
    assert_eq!(h.state(), CaptureAdmissionStateV2::Failed);
    assert_eq!(h.next_sequence(), Some(0));
}
#[test]
fn wrong_ready_is_bootstrap_but_foreign_after_matching_ready_faults_without_horizon_change() {
    let rows = vectors();
    let mut h = host(true);
    let wrong = h.ingest(packet(&rows, "warm.0"), HostReceiptTimeUs::new(1));
    assert!(matches!(
        wrong.classification,
        CaptureAdmissionKindV2::Bootstrap { concern: Some(_) }
    ));
    assert_eq!(h.state(), CaptureAdmissionStateV2::AwaitingReady);
    h.ingest(packet(&rows, "warm.3"), HostReceiptTimeUs::new(2));
    let old = h.ingest(packet(&rows, "warm.1"), HostReceiptTimeUs::new(3));
    assert_eq!(
        old.classification,
        CaptureAdmissionKindV2::Fault(CaptureAdmissionFaultV2::ForeignScope)
    );
    assert_eq!(old.packet, packet(&rows, "warm.1"));
    assert_eq!(h.next_sequence(), Some(2));
    h.ingest(packet(&rows, "warm.4"), HostReceiptTimeUs::new(4));
    assert_eq!(h.state(), CaptureAdmissionStateV2::Failed);
    assert_eq!(h.next_sequence(), Some(2));
}
#[test]
fn explicit_stop_matches_identity_and_drained_horizon_without_actuator_claim() {
    let rows = vectors();
    let mut h = host(false);
    h.ingest(packet(&rows, "stop.0"), HostReceiptTimeUs::new(1));
    h.ingest(packet(&rows, "stop.1"), HostReceiptTimeUs::new(2));
    let stop = h.begin_stop(GatewayRequestId::new(100)).unwrap();
    assert!(matches!(
        SessionPayloadV2::decode(&stop).unwrap(),
        SessionPayloadV2::Stop(_)
    ));
    assert_eq!(h.state(), CaptureAdmissionStateV2::Stopping);
    let stopped = h.ingest(packet(&rows, "stop.2"), HostReceiptTimeUs::new(3));
    assert!(matches!(
        stopped.classification,
        CaptureAdmissionKindV2::Stopped { clean: true, .. }
    ));
    assert_eq!(h.state(), CaptureAdmissionStateV2::Stopped);
    let duplicate = h.ingest(packet(&rows, "stop.2"), HostReceiptTimeUs::new(4));
    assert!(matches!(
        duplicate.classification,
        CaptureAdmissionKindV2::Stopped { clean: true, .. }
    ));
    let mut missing = host(false);
    missing.ingest(packet(&rows, "stop.0"), HostReceiptTimeUs::new(1));
    missing.begin_stop(GatewayRequestId::new(100)).unwrap();
    assert!(matches!(
        missing
            .ingest(packet(&rows, "stop.2"), HostReceiptTimeUs::new(2))
            .classification,
        CaptureAdmissionKindV2::Fault(_)
    ));
    assert_eq!(missing.state(), CaptureAdmissionStateV2::Failed);
}
#[test]
fn ready_retry_can_cross_pending_stop_but_not_change_scope_or_clear_faults() {
    let rows = vectors();
    let mut h = host(false);
    h.ingest(packet(&rows, "retry_stop.0"), HostReceiptTimeUs::new(1));
    h.begin_stop(GatewayRequestId::new(100)).unwrap();
    let retry = h.ingest(packet(&rows, "retry_stop.1"), HostReceiptTimeUs::new(2));
    assert!(matches!(
        retry.classification,
        CaptureAdmissionKindV2::Ready {
            duplicate: true,
            ..
        }
    ));
    assert_eq!(h.state(), CaptureAdmissionStateV2::Stopping);
    assert_eq!(h.next_sequence(), Some(0));
    let stopped = h.ingest(packet(&rows, "retry_stop.2"), HostReceiptTimeUs::new(3));
    assert_eq!(
        stopped.classification,
        CaptureAdmissionKindV2::Stopped {
            next_sequence: 0,
            clean: true
        }
    );
    assert_eq!(h.state(), CaptureAdmissionStateV2::Stopped);
    // The same old Ready after the closed boundary cannot reopen capture.
    h.ingest(packet(&rows, "retry_stop.1"), HostReceiptTimeUs::new(4));
    assert_eq!(
        h.first_fault(),
        Some(CaptureAdmissionFaultV2::MismatchedReady)
    );

    let SessionPayloadV2::Ready(original) =
        SessionPayloadV2::decode(&packet(&rows, "retry_stop.1")).unwrap()
    else {
        panic!("not Ready");
    };
    for variant in 0..3 {
        let mut h = host(false);
        h.ingest(packet(&rows, "retry_stop.0"), HostReceiptTimeUs::new(1));
        h.begin_stop(GatewayRequestId::new(100)).unwrap();
        let mut changed = original;
        let mut id = GatewayRequestId::new(99);
        match variant {
            0 => changed.next_sequence = 1,
            1 => changed.proposal.nonce = [0x22; 16],
            _ => id = GatewayRequestId::new(101),
        }
        let changed = SessionPayloadV2::Ready(changed).to_packet(id).unwrap();
        h.ingest(changed, HostReceiptTimeUs::new(2));
        assert_eq!(
            h.first_fault(),
            Some(CaptureAdmissionFaultV2::MismatchedReady)
        );
        h.ingest(packet(&rows, "retry_stop.1"), HostReceiptTimeUs::new(3));
        assert_eq!(h.state(), CaptureAdmissionStateV2::Failed);
        assert_eq!(h.next_sequence(), Some(0));
        let stopped = h.ingest(packet(&rows, "retry_stop.2"), HostReceiptTimeUs::new(4));
        assert_eq!(
            stopped.classification,
            CaptureAdmissionKindV2::Stopped {
                next_sequence: 0,
                clean: false
            }
        );
        assert_eq!(h.state(), CaptureAdmissionStateV2::Failed);
    }
}
#[test]
fn source_loss_and_malformed_evidence_stay_retained_without_fault_recovery() {
    let rows = vectors();
    let ready = packet(&rows, "cold.1");
    let mut h = host(false);
    h.ingest(ready.clone(), HostReceiptTimeUs::new(1));
    let SessionPayloadV2::Ready(r) = SessionPayloadV2::decode(&ready).unwrap() else {
        panic!("not ready");
    };
    let loss = EvidencePayloadV2 {
        metadata: EvidenceMetadataV2 {
            identity: cansim_physical::gateway_session_payload_v2::CaptureIdentityV2 {
                boot: r.proposal.boot,
                capture_epoch: r.capture_epoch,
                nonce: r.proposal.nonce,
            },
            configuration: r.configuration,
            stream_sequence: 0,
            device_time_us: 110,
        },
        body: EvidenceBodyV2::Loss {
            quantity: EvidenceLossQuantityV2::Exact(1),
            reason: EvidenceLossReasonV2::GatewayEgressQueueOverflow,
        },
    }
    .to_packet()
    .unwrap();
    let record = h.ingest(loss.clone(), HostReceiptTimeUs::new(2));
    assert!(matches!(
        record.classification,
        CaptureAdmissionKindV2::Evidence {
            concern: Some(CaptureAdmissionFaultV2::SourceLoss),
            ..
        }
    ));
    assert_eq!(record.packet, loss);
    assert_eq!(h.state(), CaptureAdmissionStateV2::Failed);
    h.ingest(ready, HostReceiptTimeUs::new(3));
    assert_eq!(h.state(), CaptureAdmissionStateV2::Failed);
    let mut malformed = host(false);
    malformed.ingest(packet(&rows, "cold.1"), HostReceiptTimeUs::new(1));
    let p = packet(&rows, "cold.2");
    let invalid = GatewayPacketV2::new(p.packet_type(), p.request_id(), vec![0]).unwrap();
    assert!(matches!(
        malformed
            .ingest(invalid, HostReceiptTimeUs::new(2))
            .classification,
        CaptureAdmissionKindV2::Fault(CaptureAdmissionFaultV2::InvalidPayload)
    ));
    assert_eq!(malformed.next_sequence(), Some(0));
}

#[test]
fn contradictory_discovery_after_ready_cannot_keep_current_admission_healthy() {
    use cansim_physical::gateway_session_payload_v2::{CaptureStateV2, DiscoveryReportV2};
    let rows = vectors();
    let report = DiscoveryReportV2 {
        boot: 7,
        configuration: 11,
        capture_epoch: 1,
        state: CaptureStateV2::Capturing,
        nominal_bitrate_bps: 500000,
    };
    for changed in [
        DiscoveryReportV2 { boot: 8, ..report },
        DiscoveryReportV2 {
            configuration: 12,
            ..report
        },
        DiscoveryReportV2 {
            capture_epoch: 2,
            ..report
        },
        DiscoveryReportV2 {
            state: CaptureStateV2::Stopped,
            ..report
        },
        DiscoveryReportV2 {
            nominal_bitrate_bps: 250000,
            ..report
        },
    ] {
        let mut h = host(false);
        h.ingest(packet(&rows, "cold.1"), HostReceiptTimeUs::new(1));
        let matching = SessionPayloadV2::DiscoveryReport(report)
            .to_packet(GatewayRequestId::new(1))
            .unwrap();
        assert!(matches!(
            h.ingest(matching, HostReceiptTimeUs::new(2)).classification,
            CaptureAdmissionKindV2::Control(_)
        ));
        let changed = SessionPayloadV2::DiscoveryReport(changed)
            .to_packet(GatewayRequestId::new(1))
            .unwrap();
        assert!(matches!(
            h.ingest(changed, HostReceiptTimeUs::new(3)).classification,
            CaptureAdmissionKindV2::Fault(_)
        ));
        assert_eq!(h.state(), CaptureAdmissionStateV2::Failed);
        assert_eq!(h.next_sequence(), Some(0));
    }
}

#[test]
fn real_framing_errors_are_bootstrap_before_ready_and_latched_after_it() {
    let rows = vectors();
    let mut damaged = rows["cold.2"].clone();
    let offset = damaged.len() - 3;
    damaged[offset] ^= if damaged[offset] == 0x40 { 0x20 } else { 0x40 };
    let bytes = [&damaged[..], &rows["cold.2"][..]].concat();
    for after_ready in [false, true] {
        let mut h = host(false);
        if after_ready {
            h.ingest(packet(&rows, "cold.1"), HostReceiptTimeUs::new(1));
        }
        let mut parser = GatewayPacketV2StreamDecoder::new();
        let mut saw_error = false;
        for parsed in parser.push(&bytes) {
            let record = h.ingest_decoded(parsed, HostReceiptTimeUs::new(2));
            if let Err(fault) = record {
                saw_error = true;
                assert_eq!(fault.bootstrap, !after_ready);
                assert_eq!(fault.received_at, HostReceiptTimeUs::new(2));
            }
        }
        assert!(saw_error);
        assert_eq!(
            h.state(),
            if after_ready {
                CaptureAdmissionStateV2::Failed
            } else {
                CaptureAdmissionStateV2::AwaitingReady
            }
        );
        assert_eq!(h.next_sequence(), if after_ready { Some(0) } else { None });
    }
}
