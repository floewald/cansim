use cansim_core::{CanCapturePoint, CanFdFlags, CanFrame, CanIdentifier, ErrorStateIndicator};
use cansim_physical::GatewayRequestId;
use cansim_physical::gateway_evidence_payload_v2::EvidenceMetadataV2;
use cansim_physical::gateway_evidence_payload_v3::*;
use cansim_physical::gateway_packet_v3::*;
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
fn evidence(frame: CanFrame) -> EvidencePayloadV3 {
    EvidencePayloadV3 {
        metadata: metadata(),
        body: EvidenceBodyV3::Frame {
            capture_point: CanCapturePoint::AdapterBusCapture,
            frame,
        },
    }
}
fn fd(length: usize, brs: bool, passive: bool) -> CanFrame {
    CanFrame::fd_data(
        CanIdentifier::extended(0x101).unwrap(),
        &vec![0xab; length],
        CanFdFlags::new(
            brs,
            if passive {
                ErrorStateIndicator::ErrorPassive
            } else {
                ErrorStateIndicator::ErrorActive
            },
        ),
    )
    .unwrap()
}
#[test]
fn all_legal_fd_lengths_and_flags_survive_exact_grammar() {
    for length in [0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 20, 24, 32, 48, 64] {
        for brs in [false, true] {
            for passive in [false, true] {
                let value = evidence(fd(length, brs, passive));
                let packet = value.to_packet().unwrap();
                assert_eq!(packet.payload().len(), 65 + length);
                assert_eq!(EvidencePayloadV3::decode(&packet).unwrap(), value);
            }
        }
    }
}
#[test]
fn rejects_semantic_near_misses_and_every_payload_truncation() {
    let value = evidence(fd(64, true, true));
    let packet = value.to_packet().unwrap();
    let check = |bytes: Vec<u8>| {
        assert!(
            EvidencePayloadV3::decode(
                &GatewayPacketV3::new(
                    GatewayPacketV3Type::Evidence,
                    GatewayRequestId::new(0),
                    bytes
                )
                .unwrap()
            )
            .is_err()
        )
    };
    for end in 0..packet.payload().len() {
        check(packet.payload()[..end].to_vec());
    }
    let mut extra = packet.payload().to_vec();
    extra.push(0);
    check(extra);
    for (index, byte) in [(56, 1), (57, 4), (58, 2), (59, 0x80), (59, 0x1f), (64, 16)] {
        let mut bytes = packet.payload().to_vec();
        bytes[index] = byte;
        check(bytes);
    }
    let mut bytes = packet.payload().to_vec();
    bytes[8..16].fill(0);
    check(bytes);
    let mut bytes = packet.payload().to_vec();
    bytes[16..32].fill(0);
    check(bytes);
    let classic =
        evidence(CanFrame::classic_data(CanIdentifier::standard(0x101).unwrap(), &[1; 8]).unwrap())
            .to_packet()
            .unwrap();
    for flags in [8, 16, 24] {
        let mut bytes = classic.payload().to_vec();
        bytes[59] = flags;
        check(bytes);
    }
    assert!(
        EvidencePayloadV3::decode(
            &GatewayPacketV3::new(
                GatewayPacketV3Type::Evidence,
                GatewayRequestId::new(1),
                packet.payload().to_vec()
            )
            .unwrap()
        )
        .is_err()
    );
}
#[test]
fn capabilities_require_consistent_modes_and_rates() {
    for (classic, fd, data, valid) in [
        (true, true, Some(2000000), true),
        (true, false, None, true),
        (false, true, Some(1), false),
        (true, true, None, false),
        (true, false, Some(1), false),
        (true, true, Some(0), false),
    ] {
        let value = EvidencePayloadV3 {
            metadata: metadata(),
            body: EvidenceBodyV3::Capabilities {
                supports_classic_can: classic,
                supports_can_fd: fd,
                nominal_bitrate_bps: 500000,
                data_bitrate_bps: data,
            },
        };
        let packet = value.to_packet();
        assert_eq!(packet.is_ok(), valid);
        if let Ok(packet) = packet {
            assert_eq!(EvidencePayloadV3::decode(&packet).unwrap(), value);
        }
    }
}

#[test]
fn actual_c_encoder_vectors_are_consumed_and_reencoded_exactly() {
    let fixture = include_str!("../../../hil/fixtures/gateway-receive-v3.hex");
    let mut names = Vec::new();
    for line in fixture.lines() {
        let (name, hex) = line.split_once(' ').unwrap();
        names.push(name);
        let bytes: Vec<u8> = hex
            .as_bytes()
            .chunks_exact(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect();
        let packet = GatewayPacketV3Codec::decode_framed(&bytes).unwrap();
        assert_eq!(GatewayPacketV3Codec::encode(&packet), bytes);
        match name {
            "max_envelope" => assert_eq!(packet.payload(), &[0xab; 242]),
            "fd64" => assert_eq!(
                EvidencePayloadV3::decode(&packet).unwrap(),
                evidence(fd(64, true, true))
            ),
            "capabilities" | "classic_capabilities" => {
                let fd = name == "capabilities";
                let expected = EvidencePayloadV3 {
                    metadata: metadata(),
                    body: EvidenceBodyV3::Capabilities {
                        nominal_bitrate_bps: 500000,
                        supports_classic_can: true,
                        supports_can_fd: fd,
                        data_bitrate_bps: fd.then_some(2000000),
                    },
                };
                assert_eq!(EvidencePayloadV3::decode(&packet).unwrap(), expected);
                assert_eq!(expected.to_packet().unwrap(), packet);
            }
            _ => panic!("unexpected C fixture {name}"),
        }
    }
    assert_eq!(
        names,
        vec![
            "max_envelope",
            "fd64",
            "capabilities",
            "classic_capabilities"
        ]
    );
}
#[test]
fn classic_remote_and_standard_identifier_limits_remain_exact() {
    use cansim_core::ClassicDlc;
    for extended in [false, true] {
        let id = if extended {
            CanIdentifier::extended(0x1fffffff)
        } else {
            CanIdentifier::standard(0x7ff)
        }
        .unwrap();
        for dlc in 0..=8 {
            let value = evidence(CanFrame::classic_remote(id, ClassicDlc::new(dlc).unwrap()));
            let packet = value.to_packet().unwrap();
            assert_eq!(packet.payload().len(), 65);
            assert_eq!(EvidencePayloadV3::decode(&packet).unwrap(), value);
            let mut invalid = packet.payload().to_vec();
            invalid[60..64].copy_from_slice(&(id.raw() + 1).to_le_bytes());
            assert!(
                EvidencePayloadV3::decode(
                    &GatewayPacketV3::new(
                        GatewayPacketV3Type::Evidence,
                        GatewayRequestId::new(0),
                        invalid
                    )
                    .unwrap()
                )
                .is_err()
            );
        }
    }
}
