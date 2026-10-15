//! Actual C guarded producer bytes, not controller or physical-CAN proof.
use cansim_physical::gateway_capture_admission_v2::*;
use cansim_physical::gateway_packet_v2::{
    GatewayPacketV2, GatewayPacketV2Codec, GatewayPacketV2StreamDecoder,
};
use cansim_physical::gateway_session_payload_v2::{
    CaptureProposalV2, SessionPayloadV2, TxDispositionV2,
};
use cansim_physical::gateway_tx_payload_v2::{TxResultBodyV2, TxResultPayloadV2};
use cansim_physical::{GatewayRequestId, HostReceiptTimeUs};
use std::collections::BTreeMap;
fn rows() -> BTreeMap<String, Vec<u8>> {
    let text = include_str!("../../../hil/fixtures/gateway-guarded-runtime-v2.hex");
    assert_eq!(
        text.lines().next(),
        Some("# cansim-gateway-guarded-runtime-v2")
    );
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|line| {
            let (key, hex) = line.split_once(' ').unwrap();
            let bytes = hex
                .as_bytes()
                .chunks_exact(2)
                .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
                .collect();
            (key.to_owned(), bytes)
        })
        .collect()
}
fn host(second: bool) -> CaptureAdmissionV2 {
    CaptureAdmissionV2::new_guarded(
        GatewayRequestId::new(99),
        CaptureProposalV2 {
            boot: 7,
            predecessor_epoch: u64::from(second),
            nonce: if second { [0x22; 16] } else { [0x11; 16] },
        },
        500000,
    )
    .unwrap()
}
fn packet(rows: &BTreeMap<String, Vec<u8>>, key: &str) -> GatewayPacketV2 {
    GatewayPacketV2Codec::decode_framed(&rows[key]).unwrap()
}
#[test]
fn old_cancellation_precedes_ready_and_new_horizon_without_controller_acceptance() {
    let rows = rows();
    for width in [1, 7, 256] {
        let bytes = (0..4)
            .flat_map(|n| rows[&format!("replace.{n}")].clone())
            .collect::<Vec<_>>();
        let mut decoder = GatewayPacketV2StreamDecoder::new();
        let mut h = host(true);
        let mut records = Vec::new();
        for part in bytes.chunks(width) {
            for p in decoder.push(part) {
                records.push(h.ingest(p.unwrap(), HostReceiptTimeUs::new(1)));
            }
        }
        assert!(matches!(
            records[0].classification,
            CaptureAdmissionKindV2::Bootstrap {
                concern: Some(CaptureAdmissionFaultV2::MismatchedReady)
            }
        ));
        assert!(records[1..3].iter().all(|r| matches!(
            r.classification,
            CaptureAdmissionKindV2::Bootstrap { concern: None }
        )));
        assert!(matches!(
            records[3].classification,
            CaptureAdmissionKindV2::Ready {
                duplicate: false,
                ..
            }
        ));
        assert_eq!(h.next_sequence(), Some(2));
        assert_eq!(h.state(), CaptureAdmissionStateV2::Capturing);
    }
}
#[test]
fn actual_accepted_terminal_and_stop_are_correlated_and_ordered() {
    let rows = rows();
    for scenario in ["terminal", "unknown"] {
        let mut h = host(false);
        h.ingest(
            packet(&rows, &format!("{scenario}.0")),
            HostReceiptTimeUs::new(1),
        );
        for n in 1..=2 {
            let r = h.ingest(
                packet(&rows, &format!("{scenario}.{n}")),
                HostReceiptTimeUs::new(n),
            );
            assert!(matches!(
                r.classification,
                CaptureAdmissionKindV2::TxEvidence { concern: None, .. }
            ));
        }
        // Busy refusal belongs to the other Start proposal, not this attempt.
        let busy = h.ingest(
            packet(&rows, &format!("{scenario}.3")),
            HostReceiptTimeUs::new(4),
        );
        assert!(matches!(
            busy.classification,
            CaptureAdmissionKindV2::Control(_)
        ));
        h.begin_stop(GatewayRequestId::new(100)).unwrap();
        let final_index = if scenario == "unknown" { 6 } else { 5 };
        for n in 4..final_index {
            h.ingest(
                packet(&rows, &format!("{scenario}.{n}")),
                HostReceiptTimeUs::new(n as u64),
            );
        }
        let stopped = h.ingest(
            packet(&rows, &format!("{scenario}.{final_index}")),
            HostReceiptTimeUs::new(10),
        );
        if scenario == "terminal" {
            assert!(matches!(
                stopped.classification,
                CaptureAdmissionKindV2::Stopped { clean: true, .. }
            ));
        } else {
            // Unknown latched at its own position. A healthy terminal tail is
            // retained raw but cannot advance that failed attempt's horizon.
            assert!(matches!(
                stopped.classification,
                CaptureAdmissionKindV2::Fault(CaptureAdmissionFaultV2::StopBoundary)
            ));
            assert_eq!(
                h.first_fault(),
                Some(CaptureAdmissionFaultV2::ControllerUnknown)
            );
        }
        assert_eq!(
            h.state(),
            if scenario == "terminal" {
                CaptureAdmissionStateV2::Stopped
            } else {
                CaptureAdmissionStateV2::Failed
            }
        );
    }
}
#[test]
fn wrong_terminal_request_or_tx_id_and_false_stop_cannot_advance_horizon() {
    let rows = rows();
    for variant in 0..3 {
        let mut h = host(false);
        for n in 0..3 {
            h.ingest(
                packet(&rows, &format!("terminal.{n}")),
                HostReceiptTimeUs::new(n),
            );
        }
        h.begin_stop(GatewayRequestId::new(100)).unwrap();
        let original = packet(&rows, "terminal.4");
        let mut value = TxResultPayloadV2::decode(&original).unwrap();
        let p = match variant {
            0 => value.to_packet(GatewayRequestId::new(12)).unwrap(),
            1 => {
                let TxResultBodyV2::Terminal { ref mut tx_id, .. } = value.body else {
                    panic!()
                };
                *tx_id = 2;
                value.to_packet(original.request_id()).unwrap()
            }
            _ => {
                let SessionPayloadV2::Stopped {
                    identity,
                    next_sequence,
                    device_time_us,
                    ..
                } = SessionPayloadV2::decode(&packet(&rows, "terminal.5")).unwrap()
                else {
                    panic!()
                };
                SessionPayloadV2::Stopped {
                    identity,
                    next_sequence: next_sequence - 1,
                    device_time_us,
                    disposition: TxDispositionV2::None,
                }
                .to_packet(GatewayRequestId::new(100))
                .unwrap()
            }
        };
        let r = h.ingest(p, HostReceiptTimeUs::new(4));
        assert!(matches!(r.classification, CaptureAdmissionKindV2::Fault(_)));
        assert_eq!(h.next_sequence(), Some(2));
        assert_eq!(h.state(), CaptureAdmissionStateV2::Failed);
    }
}
#[test]
fn receive_only_mode_still_refuses_tx_and_guarded_rejections_retain_original_scope() {
    let rows = rows();
    let mut rx = CaptureAdmissionV2::new(
        GatewayRequestId::new(99),
        CaptureProposalV2 {
            boot: 7,
            predecessor_epoch: 0,
            nonce: [0x11; 16],
        },
        500000,
    )
    .unwrap();
    rx.ingest(packet(&rows, "stale.0"), HostReceiptTimeUs::new(1));
    let rejected = packet(&rows, "stale.1");
    assert!(matches!(
        rx.ingest(rejected.clone(), HostReceiptTimeUs::new(2))
            .classification,
        CaptureAdmissionKindV2::Fault(_)
    ));
    let mut h = host(false);
    h.ingest(packet(&rows, "stale.0"), HostReceiptTimeUs::new(1));
    let r = h.ingest(rejected, HostReceiptTimeUs::new(2));
    let CaptureAdmissionKindV2::TxEvidence {
        value,
        concern: None,
    } = r.classification
    else {
        panic!()
    };
    let TxResultBodyV2::Rejected {
        request: Some(original),
        ..
    } = value.body
    else {
        panic!()
    };
    assert_eq!(value.metadata.configuration, 11);
    assert_eq!(original.scope.configuration, 12);
    assert_eq!(h.next_sequence(), Some(1));
}
#[test]
fn retired_controller_id_cannot_be_reused_to_correlate_an_old_terminal() {
    let rows = rows();
    let mut h = host(false);
    for n in [0, 1, 2, 4] {
        h.ingest(
            packet(&rows, &format!("terminal.{n}")),
            HostReceiptTimeUs::new(n),
        );
    }
    assert_eq!(h.next_sequence(), Some(3));
    let mut reused = TxResultPayloadV2::decode(&packet(&rows, "terminal.2")).unwrap();
    reused.metadata.stream_sequence = 3;
    reused.metadata.device_time_us = 180;
    let r = h.ingest(
        reused.to_packet(GatewayRequestId::new(20)).unwrap(),
        HostReceiptTimeUs::new(6),
    );
    assert!(matches!(
        r.classification,
        CaptureAdmissionKindV2::Fault(CaptureAdmissionFaultV2::TxBoundary)
    ));
    assert_eq!(h.next_sequence(), Some(3));
}
#[test]
fn rx_and_tx_share_one_ordered_horizon_and_stopped_terminal_reference() {
    let rows = rows();
    let bytes = (0..8)
        .flat_map(|n| rows[&format!("mixed.{n}")].clone())
        .collect::<Vec<_>>();
    for split in 0..=bytes.len() {
        let mut h = host(false);
        let mut d = GatewayPacketV2StreamDecoder::new();
        let mut packets = d.push(&bytes[..split]);
        packets.extend(d.push(&bytes[split..]));
        let mut received = Vec::new();
        for (i, p) in packets.into_iter().enumerate() {
            if i == 7 {
                h.begin_stop(GatewayRequestId::new(100)).unwrap();
            }
            received.push(h.ingest(p.unwrap(), HostReceiptTimeUs::new(i as u64)));
        }
        assert!(matches!(
            received[2].classification,
            CaptureAdmissionKindV2::Evidence { concern: None, .. }
        ));
        assert!(matches!(
            received[4].classification,
            CaptureAdmissionKindV2::Evidence { concern: None, .. }
        ));
        assert!(matches!(
            received[7].classification,
            CaptureAdmissionKindV2::Stopped {
                next_sequence: 6,
                clean: true
            }
        ));
        assert_eq!(h.state(), CaptureAdmissionStateV2::Stopped);
    }
}
