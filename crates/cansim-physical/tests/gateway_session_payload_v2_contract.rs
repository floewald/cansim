//! Shared synthetic wire messages, not live session or authority evidence.
use cansim_physical::GatewayRequestId;
use cansim_physical::gateway_packet_v2::{
    GatewayPacketV2, GatewayPacketV2Codec, GatewayPacketV2Type,
};
use cansim_physical::gateway_session_payload_v2::*;

fn proposal() -> CaptureProposalV2 {
    CaptureProposalV2 {
        boot: 7,
        predecessor_epoch: 2,
        nonce: [0x11; 16],
    }
}
fn identity() -> CaptureIdentityV2 {
    CaptureIdentityV2 {
        boot: 7,
        capture_epoch: 3,
        nonce: [0x11; 16],
    }
}
fn ready() -> ReadyV2 {
    ReadyV2 {
        proposal: proposal(),
        capture_epoch: 3,
        configuration: 11,
        next_sequence: 42,
        device_time_us: 1000,
        nominal_bitrate_bps: 500000,
    }
}
fn stopped(disposition: TxDispositionV2) -> SessionPayloadV2 {
    SessionPayloadV2::Stopped {
        identity: identity(),
        next_sequence: 42,
        device_time_us: 1000,
        disposition,
    }
}
fn expected(name: &str) -> SessionPayloadV2 {
    match name {
        "discover" => SessionPayloadV2::Discover,
        "report_idle" | "report_active" | "report_failed" => {
            SessionPayloadV2::DiscoveryReport(DiscoveryReportV2 {
                boot: if name == "report_failed" { 0 } else { 7 },
                configuration: if name == "report_failed" { 0 } else { 11 },
                capture_epoch: if name == "report_active" { 3 } else { 0 },
                state: match name {
                    "report_idle" => CaptureStateV2::Idle,
                    "report_active" => CaptureStateV2::Capturing,
                    _ => CaptureStateV2::Failed,
                },
                nominal_bitrate_bps: 500000,
            })
        }
        "start" => SessionPayloadV2::Start(proposal()),
        "start_other_nonce" => SessionPayloadV2::Start(CaptureProposalV2 {
            nonce: [0x22; 16],
            ..proposal()
        }),
        "start_exhausted" => SessionPayloadV2::Start(CaptureProposalV2 {
            predecessor_epoch: u64::MAX,
            ..proposal()
        }),
        "ready" => SessionPayloadV2::Ready(ready()),
        "ready_max" => SessionPayloadV2::Ready(ReadyV2 {
            proposal: CaptureProposalV2 {
                predecessor_epoch: u64::MAX - 1,
                ..proposal()
            },
            capture_epoch: u64::MAX,
            configuration: u64::MAX,
            next_sequence: u64::MAX,
            device_time_us: u64::MAX,
            nominal_bitrate_bps: u32::MAX,
        }),
        "stop" => SessionPayloadV2::Stop(identity()),
        "stopped_none" => stopped(TxDispositionV2::None),
        "stopped_terminal" => stopped(TxDispositionV2::Terminal {
            tx_id: 9,
            outcome: SessionTerminalV2::ControllerSuccess,
        }),
        "stopped_unknown" => stopped(TxDispositionV2::Unknown { tx_id: 9 }),
        "refused_discover" => SessionPayloadV2::Refused {
            operation: GatewayPacketV2Type::Discover,
            reason: RefusalReasonV2::Unsupported,
            context: RefusalContextV2::None,
        },
        "refused_start" => SessionPayloadV2::Refused {
            operation: GatewayPacketV2Type::Start,
            reason: RefusalReasonV2::Busy,
            context: RefusalContextV2::Proposal(proposal()),
        },
        "refused_stop" => SessionPayloadV2::Refused {
            operation: GatewayPacketV2Type::Stop,
            reason: RefusalReasonV2::StaleIdentity,
            context: RefusalContextV2::Identity(identity()),
        },
        "refused_malformed" => SessionPayloadV2::Refused {
            operation: GatewayPacketV2Type::Start,
            reason: RefusalReasonV2::Malformed,
            context: RefusalContextV2::None,
        },
        "refused_exhausted" => SessionPayloadV2::Refused {
            operation: GatewayPacketV2Type::Start,
            reason: RefusalReasonV2::Exhausted,
            context: RefusalContextV2::Proposal(CaptureProposalV2 {
                predecessor_epoch: u64::MAX,
                ..proposal()
            }),
        },
        _ => panic!("unexpected vector {name}"),
    }
}
fn vectors() -> Vec<(String, GatewayPacketV2, Vec<u8>)> {
    let source = include_str!("../../../hil/fixtures/gateway-session-payload-v2.hex");
    assert_eq!(
        source.lines().next(),
        Some("# cansim-gateway-session-payload-v2")
    );
    let mut seen = std::collections::BTreeSet::new();
    let output: Vec<_> = source
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (name, hex) = line.split_once(' ').unwrap();
            assert!(seen.insert(name));
            assert_eq!(hex.len() % 2, 0);
            let bytes: Vec<_> = hex
                .as_bytes()
                .chunks_exact(2)
                .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
                .collect();
            let packet = GatewayPacketV2Codec::decode_framed(&bytes).unwrap();
            (name.to_owned(), packet, bytes)
        })
        .collect();
    assert_eq!(output.len(), 18);
    output
}
fn changed(packet: &GatewayPacketV2, payload: Vec<u8>) -> GatewayPacketV2 {
    // Recomputed valid CRC keeps body validation distinct from envelope damage.
    let candidate =
        GatewayPacketV2::new(packet.packet_type(), packet.request_id(), payload).unwrap();
    GatewayPacketV2Codec::decode_framed(&GatewayPacketV2Codec::encode(&candidate)).unwrap()
}

#[test]
fn shared_c_messages_decode_reencode_and_preserve_original_scalar_values() {
    for (name, packet, bytes) in vectors() {
        assert_eq!(packet.request_id(), GatewayRequestId::new(99));
        assert_eq!(SessionPayloadV2::decode(&packet).unwrap(), expected(&name));
        assert_eq!(
            GatewayPacketV2Codec::encode(&expected(&name).to_packet(packet.request_id()).unwrap()),
            bytes,
            "{name}"
        );
    }
}
#[test]
fn every_truncated_or_extended_body_and_zero_request_is_rejected() {
    for (name, packet, _) in vectors() {
        for length in 0..packet.payload().len() {
            assert!(
                SessionPayloadV2::decode(&changed(&packet, packet.payload()[..length].to_vec()))
                    .is_err(),
                "{name} truncated to {length}"
            );
        }
        let mut extra = packet.payload().to_vec();
        extra.push(0);
        assert!(
            SessionPayloadV2::decode(&changed(&packet, extra)).is_err(),
            "{name} trailing byte"
        );
        let zero = GatewayPacketV2::new(
            packet.packet_type(),
            GatewayRequestId::new(0),
            packet.payload().to_vec(),
        )
        .unwrap();
        assert!(SessionPayloadV2::decode(&zero).is_err());
        assert!(expected(&name).to_packet(GatewayRequestId::new(0)).is_err());
    }
}
#[test]
fn invalid_but_crc_valid_values_do_not_become_session_messages() {
    let rows = vectors();
    for (name, offset, value) in [
        ("report_idle", 24, 2),
        ("report_active", 24, 0),
        ("report_idle", 29, 3),
        ("ready", 32, 4),
        ("ready", 64, 1),
        ("ready", 69, 0),
        ("stopped_none", 48, 1),
        ("stopped_none", 49, 3),
        ("stopped_terminal", 58, 5),
        ("refused_start", 0, 0x22),
        ("refused_start", 1, 0),
        ("refused_start", 2, 9),
        ("refused_malformed", 1, 3),
    ] {
        let packet = &rows.iter().find(|row| row.0 == name).unwrap().1;
        let mut data = packet.payload().to_vec();
        data[offset] = value;
        assert!(
            SessionPayloadV2::decode(&changed(packet, data)).is_err(),
            "{name} offset {offset}"
        );
    }
    for (name, range) in [
        ("start", 16..32),
        ("stop", 8..16),
        ("stop", 16..32),
        ("ready", 65..69),
        ("stopped_terminal", 50..58),
        ("stopped_unknown", 50..58),
    ] {
        let packet = &rows.iter().find(|row| row.0 == name).unwrap().1;
        let mut data = packet.payload().to_vec();
        data[range].fill(0);
        assert!(
            SessionPayloadV2::decode(&changed(packet, data)).is_err(),
            "{name} zero field"
        );
    }
}
#[test]
fn encoding_rechecks_mutable_values_and_never_wraps_epochs_or_invents_identity() {
    let id = GatewayRequestId::new(1);
    let mut boundary = ready();
    boundary.proposal.predecessor_epoch = u64::MAX;
    assert!(SessionPayloadV2::Ready(boundary).to_packet(id).is_err());
    let mut proposal = proposal();
    proposal.nonce.fill(0);
    assert!(SessionPayloadV2::Start(proposal).to_packet(id).is_err());
    assert!(
        stopped(TxDispositionV2::Unknown { tx_id: 0 })
            .to_packet(id)
            .is_err()
    );
    assert!(
        SessionPayloadV2::Refused {
            operation: GatewayPacketV2Type::Stop,
            reason: RefusalReasonV2::Busy,
            context: RefusalContextV2::Proposal(proposal)
        }
        .to_packet(id)
        .is_err()
    );
    let first = expected("start").to_packet(id).unwrap();
    let second = expected("start_other_nonce").to_packet(id).unwrap();
    assert_ne!(
        SessionPayloadV2::decode(&first).unwrap(),
        SessionPayloadV2::decode(&second).unwrap()
    );
}
#[test]
fn opaque_evidence_and_tx_are_not_mistaken_for_lifecycle_or_authority() {
    for kind in [
        GatewayPacketV2Type::Evidence,
        GatewayPacketV2Type::TxRequest,
        GatewayPacketV2Type::TxResult,
    ] {
        let packet = GatewayPacketV2::new(kind, GatewayRequestId::new(99), vec![0; 32]).unwrap();
        assert!(SessionPayloadV2::decode(&packet).is_err());
    }
}

#[test]
fn supported_states_and_known_terminal_dispositions_round_trip() {
    let id = GatewayRequestId::new(99);
    for state in [
        CaptureStateV2::Idle,
        CaptureStateV2::Starting,
        CaptureStateV2::Capturing,
        CaptureStateV2::Stopping,
        CaptureStateV2::Stopped,
        CaptureStateV2::Failed,
    ] {
        let message = SessionPayloadV2::DiscoveryReport(DiscoveryReportV2 {
            boot: 7,
            configuration: 11,
            capture_epoch: if state == CaptureStateV2::Idle { 0 } else { 3 },
            state,
            nominal_bitrate_bps: 500000,
        });
        assert_eq!(
            SessionPayloadV2::decode(&message.to_packet(id).unwrap()).unwrap(),
            message
        );
    }
    for outcome in [
        SessionTerminalV2::ControllerSuccess,
        SessionTerminalV2::ArbitrationLost,
        SessionTerminalV2::NoAcknowledgement,
        SessionTerminalV2::BusOff,
        SessionTerminalV2::ControllerError,
    ] {
        let message = stopped(TxDispositionV2::Terminal { tx_id: 9, outcome });
        assert_eq!(
            SessionPayloadV2::decode(&message.to_packet(id).unwrap()).unwrap(),
            message
        );
    }
}
