//! Synthetic producer/consumer grammar checks, not current-session or HIL proof.
use cansim_core::{
    CanCapturePoint, CanFdFlags, CanFrame, CanIdentifier, ClassicDlc, ErrorStateIndicator,
};
use cansim_physical::GatewayRequestId;
use cansim_physical::gateway_evidence_payload_v2::*;
use cansim_physical::gateway_packet_v2::{
    GatewayPacketV2, GatewayPacketV2Codec, GatewayPacketV2StreamDecoder, GatewayPacketV2Type,
};
use cansim_physical::gateway_session_payload_v2::CaptureIdentityV2;

fn metadata() -> EvidenceMetadataV2 {
    EvidenceMetadataV2 {
        identity: CaptureIdentityV2 {
            boot: 7,
            capture_epoch: 3,
            nonce: [0x11; 16],
        },
        configuration: 11,
        stream_sequence: 42,
        device_time_us: 1000,
    }
}
fn expected(name: &str) -> EvidencePayloadV2 {
    let mut metadata = metadata();
    let body = match name {
        "standard" | "extended" | "remote" | "extended_remote" | "empty" | "echo" => {
            let id = if name.starts_with("extended") {
                CanIdentifier::extended(0x101)
            } else {
                CanIdentifier::standard(0x101)
            }
            .unwrap();
            let frame = if name.contains("remote") {
                CanFrame::classic_remote(id, ClassicDlc::new(8).unwrap())
            } else {
                CanFrame::classic_data(
                    id,
                    if name == "empty" {
                        &[]
                    } else {
                        &[0, 1, 2, 3, 4, 5, 6, 255]
                    },
                )
                .unwrap()
            };
            EvidenceBodyV2::Frame {
                capture_point: if name == "echo" {
                    CanCapturePoint::AdapterLocalTxEcho
                } else {
                    CanCapturePoint::AdapterBusCapture
                },
                frame,
            }
        }
        "capabilities" | "other_session" | "maxima" => {
            if name == "other_session" {
                metadata.identity.capture_epoch = 4;
                metadata.identity.nonce = [0x22; 16];
            }
            if name == "maxima" {
                metadata = EvidenceMetadataV2 {
                    identity: CaptureIdentityV2 {
                        boot: 0,
                        capture_epoch: u64::MAX,
                        nonce: [0xff; 16],
                    },
                    configuration: u64::MAX,
                    stream_sequence: u64::MAX,
                    device_time_us: u64::MAX,
                };
            }
            EvidenceBodyV2::Capabilities {
                nominal_bitrate_bps: if name == "maxima" { u32::MAX } else { 500000 },
            }
        }
        "ready" => EvidenceBodyV2::Health(EvidenceHealthV2::Ready),
        "degraded" => EvidenceBodyV2::Health(EvidenceHealthV2::Degraded),
        "faulted" => EvidenceBodyV2::Health(EvidenceHealthV2::Faulted),
        "stopped" => EvidenceBodyV2::Controller(EvidenceControllerV2::Stopped),
        "running" => EvidenceBodyV2::Controller(EvidenceControllerV2::Running),
        "passive" => EvidenceBodyV2::Controller(EvidenceControllerV2::ErrorPassive),
        "bus_off" => EvidenceBodyV2::Controller(EvidenceControllerV2::BusOff),
        "loss_unknown" => EvidenceBodyV2::Loss {
            quantity: EvidenceLossQuantityV2::Unknown,
            reason: EvidenceLossReasonV2::ControllerReceiveOverflow,
        },
        "loss_exact" => EvidenceBodyV2::Loss {
            quantity: EvidenceLossQuantityV2::Exact(u32::MAX),
            reason: EvidenceLossReasonV2::ControllerReceiveOverflow,
        },
        "loss_queue" => EvidenceBodyV2::Loss {
            quantity: EvidenceLossQuantityV2::Exact(2),
            reason: EvidenceLossReasonV2::GatewayEgressQueueOverflow,
        },
        _ => panic!("unknown fixture {name}"),
    };
    EvidencePayloadV2 { metadata, body }
}
fn vectors() -> Vec<(String, GatewayPacketV2, Vec<u8>)> {
    let source = include_str!("../../../hil/fixtures/gateway-evidence-payload-v2.hex");
    assert_eq!(
        source.lines().next(),
        Some("# cansim-gateway-evidence-payload-v2")
    );
    let mut names = std::collections::BTreeSet::new();
    let result: Vec<_> = source
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (name, hex) = line.split_once(' ').unwrap();
            assert!(names.insert(name));
            assert_eq!(hex.len() % 2, 0);
            let bytes: Vec<_> = hex
                .as_bytes()
                .chunks_exact(2)
                .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
                .collect();
            (
                name.to_owned(),
                GatewayPacketV2Codec::decode_framed(&bytes).unwrap(),
                bytes,
            )
        })
        .collect();
    assert_eq!(result.len(), 19);
    result
}
fn changed(packet: &GatewayPacketV2, bytes: Vec<u8>) -> GatewayPacketV2 {
    // A valid envelope/CRC ensures the evidence grammar, not integrity, refuses it.
    let p = GatewayPacketV2::new(packet.packet_type(), packet.request_id(), bytes).unwrap();
    GatewayPacketV2Codec::decode_framed(&GatewayPacketV2Codec::encode(&p)).unwrap()
}
#[test]
fn actual_c_vectors_preserve_identity_forms_counts_and_clocks() {
    for (name, packet, bytes) in vectors() {
        assert_eq!(packet.request_id(), GatewayRequestId::new(0));
        let value = EvidencePayloadV2::decode(&packet).unwrap();
        assert_eq!(value, expected(&name), "{name}");
        assert_eq!(
            GatewayPacketV2Codec::encode(&value.to_packet().unwrap()),
            bytes,
            "{name}"
        );
        // Real streaming envelope parser, including attachments split in a COBS block.
        for split in 0..=bytes.len() {
            let mut stream = GatewayPacketV2StreamDecoder::new();
            let mut out = stream.push(&bytes[..split]);
            out.extend(stream.push(&bytes[split..]));
            assert_eq!(out.len(), 1);
            assert_eq!(
                EvidencePayloadV2::decode(out[0].as_ref().unwrap()).unwrap(),
                value
            );
        }
    }
}
#[test]
fn exact_lengths_and_unsolicited_lane_are_required() {
    for (name, packet, _) in vectors() {
        for len in 0..packet.payload().len() {
            assert!(
                EvidencePayloadV2::decode(&changed(&packet, packet.payload()[..len].to_vec()))
                    .is_err(),
                "{name}:{len}"
            );
        }
        let mut bytes = packet.payload().to_vec();
        bytes.push(0);
        assert!(EvidencePayloadV2::decode(&changed(&packet, bytes)).is_err());
        let correlated = GatewayPacketV2::new(
            packet.packet_type(),
            GatewayRequestId::new(1),
            packet.payload().to_vec(),
        )
        .unwrap();
        assert!(EvidencePayloadV2::decode(&correlated).is_err());
    }
}
#[test]
fn valid_crc_invalid_fields_cannot_become_evidence() {
    for (name, packet, _) in vectors() {
        let mut mutations = vec![(56, 1), (57, 4), (57, 255)];
        match name.as_str() {
            "standard" => mutations.extend([(58, 2), (59, 4), (59, 128), (61, 8), (64, 9)]),
            "extended" => mutations.extend([(63, 32), (64, 255)]),
            "remote" | "extended_remote" => mutations.push((64, 9)),
            "capabilities" => mutations.push((62, 3)),
            "ready" => mutations.push((58, 3)),
            "running" => mutations.push((58, 4)),
            "loss_unknown" => mutations.extend([(58, 2), (59, 1), (63, 2)]),
            "loss_exact" => mutations.push((63, 255)),
            _ => {}
        }
        for (offset, value) in mutations {
            let mut bytes = packet.payload().to_vec();
            bytes[offset] = value;
            assert!(
                EvidencePayloadV2::decode(&changed(&packet, bytes)).is_err(),
                "{name}:{offset}={value}"
            );
        }
        for range in [8..16, 16..32] {
            let mut bytes = packet.payload().to_vec();
            bytes[range].fill(0);
            assert!(
                EvidencePayloadV2::decode(&changed(&packet, bytes)).is_err(),
                "{name}:zero identity"
            );
        }
        if name == "capabilities" || name == "loss_exact" {
            let mut bytes = packet.payload().to_vec();
            bytes[if name == "capabilities" {
                58..62
            } else {
                59..63
            }]
            .fill(0);
            assert!(EvidencePayloadV2::decode(&changed(&packet, bytes)).is_err());
        }
    }
}
#[test]
fn classic_identity_near_misses_remain_distinct_without_inferred_data() {
    let standard = expected("standard");
    let extended = expected("extended");
    assert_ne!(standard, extended);
    assert_ne!(standard.to_packet().unwrap(), extended.to_packet().unwrap());
    let remote = expected("remote");
    if let EvidenceBodyV2::Frame { frame, .. } = &remote.body {
        assert_eq!(frame.payload(), None);
        assert_eq!(frame.data_length_code(), 8);
    } else {
        panic!("not frame");
    }
    // Remote DLC is a request, never eight zero bytes in a data frame.
    assert_eq!(remote.to_packet().unwrap().payload().len(), 65);
    assert_eq!(expected("empty").to_packet().unwrap().payload().len(), 65);
    assert_ne!(remote, expected("empty"));
}
#[test]
fn classic_boundaries_round_trip_for_every_dlc_and_form() {
    for id in [
        CanIdentifier::standard(0).unwrap(),
        CanIdentifier::standard(0x7ff).unwrap(),
        CanIdentifier::extended(0).unwrap(),
        CanIdentifier::extended(0x1fff_ffff).unwrap(),
    ] {
        for dlc in 0..=8 {
            for frame in [
                CanFrame::classic_data(id, &([0x55; 8])[..usize::from(dlc)]).unwrap(),
                CanFrame::classic_remote(id, ClassicDlc::new(dlc).unwrap()),
            ] {
                let value = EvidencePayloadV2 {
                    metadata: metadata(),
                    body: EvidenceBodyV2::Frame {
                        capture_point: CanCapturePoint::AdapterBusCapture,
                        frame,
                    },
                };
                assert_eq!(
                    EvidencePayloadV2::decode(&value.to_packet().unwrap()).unwrap(),
                    value
                );
            }
        }
    }
}
#[test]
fn encoding_revalidates_mutable_values_and_refuses_virtual_or_fd() {
    let mut value = expected("standard");
    value.metadata.identity.capture_epoch = 0;
    assert!(value.to_packet().is_err());
    value.metadata = metadata();
    value.metadata.identity.nonce = [0; 16];
    assert!(value.to_packet().is_err());
    value.metadata = metadata();
    value.body = EvidenceBodyV2::Loss {
        quantity: EvidenceLossQuantityV2::Exact(0),
        reason: EvidenceLossReasonV2::ControllerReceiveOverflow,
    };
    assert!(value.to_packet().is_err());
    value.body = EvidenceBodyV2::Capabilities {
        nominal_bitrate_bps: 0,
    };
    assert!(value.to_packet().is_err());
    let id = CanIdentifier::standard(1).unwrap();
    value.body = EvidenceBodyV2::Frame {
        capture_point: CanCapturePoint::VirtualBusMonitor,
        frame: CanFrame::classic_data(id, &[]).unwrap(),
    };
    assert!(value.to_packet().is_err());
    value.body = EvidenceBodyV2::Frame {
        capture_point: CanCapturePoint::AdapterBusCapture,
        frame: CanFrame::fd_data(
            id,
            &[],
            CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
        )
        .unwrap(),
    };
    assert!(value.to_packet().is_err());
}
#[test]
fn control_and_tx_packets_cannot_become_receive_evidence() {
    for kind in [
        GatewayPacketV2Type::Discover,
        GatewayPacketV2Type::DiscoveryReport,
        GatewayPacketV2Type::Start,
        GatewayPacketV2Type::Ready,
        GatewayPacketV2Type::Stop,
        GatewayPacketV2Type::Stopped,
        GatewayPacketV2Type::Refused,
        GatewayPacketV2Type::TxRequest,
        GatewayPacketV2Type::TxResult,
    ] {
        let packet = GatewayPacketV2::new(
            kind,
            GatewayRequestId::new(0),
            expected("ready").to_packet().unwrap().payload().to_vec(),
        )
        .unwrap();
        assert!(EvidencePayloadV2::decode(&packet).is_err());
    }
}
