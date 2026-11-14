use cansim_physical::GatewayRequestId;
use cansim_physical::gateway_capabilities_v3::GatewayCapabilitiesV3;
use cansim_physical::gateway_packet_v3::{GatewayPacketV3, GatewayPacketV3Type as Kind};
use cansim_physical::gateway_session_payload_v2::{
    CaptureIdentityV2, CaptureProposalV2, CaptureStateV2, RefusalContextV2, RefusalReasonV2,
};
use cansim_physical::gateway_session_payload_v3::*;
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
fn caps() -> GatewayCapabilitiesV3 {
    GatewayCapabilitiesV3 {
        nominal_bitrate_bps: 500000,
        supports_classic_can: true,
        supports_can_fd: true,
        data_bitrate_bps: Some(2000000),
    }
}
fn values() -> Vec<SessionPayloadV3> {
    vec![
        SessionPayloadV3::Discover,
        SessionPayloadV3::DiscoveryReport(DiscoveryReportV3 {
            boot: 7,
            configuration: 11,
            capture_epoch: 2,
            state: CaptureStateV2::Stopped,
            capabilities: caps(),
        }),
        SessionPayloadV3::Start(proposal()),
        SessionPayloadV3::Ready(ReadyV3 {
            proposal: proposal(),
            capture_epoch: 3,
            configuration: 11,
            next_sequence: 42,
            device_time_us: 1000,
            capabilities: caps(),
        }),
        SessionPayloadV3::Stop(identity()),
        SessionPayloadV3::Stopped {
            identity: identity(),
            next_sequence: 43,
            device_time_us: 2000,
        },
        SessionPayloadV3::Refused {
            operation: Kind::Start,
            reason: RefusalReasonV2::Busy,
            context: RefusalContextV2::Proposal(proposal()),
        },
    ]
}
#[test]
fn exact_control_grammar_and_every_truncation() {
    for (value, len) in values().into_iter().zip([0, 34, 32, 74, 32, 50, 35]) {
        let packet = value.to_packet(GatewayRequestId::new(1)).unwrap();
        assert_eq!(packet.payload().len(), len);
        assert_eq!(SessionPayloadV3::decode(&packet).unwrap(), value);
        for end in 0..len {
            let bad = GatewayPacketV3::new(
                packet.packet_type(),
                packet.request_id(),
                packet.payload()[..end].to_vec(),
            )
            .unwrap();
            assert!(SessionPayloadV3::decode(&bad).is_err());
        }
        let mut bytes = packet.payload().to_vec();
        bytes.push(0);
        assert!(
            SessionPayloadV3::decode(
                &GatewayPacketV3::new(packet.packet_type(), packet.request_id(), bytes).unwrap()
            )
            .is_err()
        );
        assert!(value.to_packet(GatewayRequestId::new(0)).is_err());
        assert!(
            SessionPayloadV3::decode(
                &GatewayPacketV3::new(
                    packet.packet_type(),
                    GatewayRequestId::new(0),
                    packet.payload().to_vec()
                )
                .unwrap()
            )
            .is_err()
        );
    }
}
#[test]
fn maximum_predecessor_can_be_refused_but_cannot_become_ready() {
    let mut p = proposal();
    p.predecessor_epoch = u64::MAX;
    assert!(
        SessionPayloadV3::Start(p)
            .to_packet(GatewayRequestId::new(1))
            .is_ok()
    );
    for epoch in [0, 1, u64::MAX] {
        let ready = SessionPayloadV3::Ready(ReadyV3 {
            proposal: p,
            capture_epoch: epoch,
            configuration: 11,
            next_sequence: 42,
            device_time_us: 1000,
            capabilities: caps(),
        });
        assert!(ready.to_packet(GatewayRequestId::new(1)).is_err());
    }
}
#[test]
fn stops_cannot_admit_v2_transmit_dispositions() {
    let p = values()[5].to_packet(GatewayRequestId::new(1)).unwrap();
    for tag in [1, 2] {
        let mut bytes = p.payload().to_vec();
        bytes[49] = tag;
        bytes.extend_from_slice(&1u64.to_le_bytes());
        if tag == 1 {
            bytes.push(0);
        }
        let bad = GatewayPacketV3::new(Kind::Stopped, p.request_id(), bytes).unwrap();
        assert!(SessionPayloadV3::decode(&bad).is_err());
    }
}

#[test]
fn actual_c_control_vectors_match_rust_values_and_bytes() {
    use cansim_physical::gateway_packet_v2::GatewayPacketV2Codec;
    use cansim_physical::gateway_packet_v3::GatewayPacketV3Codec;
    let lines: Vec<_> = include_str!("../../../hil/fixtures/gateway-session-payload-v3.hex")
        .lines()
        .collect();
    assert_eq!(lines.len(), 7);
    for ((line, expected), label) in lines.into_iter().zip(values()).zip([
        "discover", "report", "start", "ready", "stop", "stopped", "refused",
    ]) {
        let (name, hex) = line.split_once(' ').unwrap();
        assert_eq!(name, label);
        let bytes: Vec<u8> = hex
            .as_bytes()
            .chunks_exact(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect();
        let packet = GatewayPacketV3Codec::decode_framed(&bytes).unwrap();
        assert_eq!(SessionPayloadV3::decode(&packet).unwrap(), expected);
        assert_eq!(
            GatewayPacketV3Codec::encode(&expected.to_packet(GatewayRequestId::new(1)).unwrap()),
            bytes
        );
        assert!(GatewayPacketV2Codec::decode_framed(&bytes).is_err());
    }
}
#[test]
fn grammar_rejects_identity_state_capability_boundary_and_refusal_near_misses() {
    // Mutations keep exact length and envelope validity, so payload admission
    // must reject them rather than relying on the CRC/framing layer.
    for (which, offset, value) in [
        (1, 24, 0),
        (1, 24, 6),
        (1, 29, 2),
        (1, 29, 0x83),
        (3, 32, 4),
        (3, 64, 1),
        (3, 69, 1),
        (4, 8, 0),
        (5, 48, 1),
        (6, 0, 3),
        (6, 1, 0),
        (6, 2, 2),
    ] {
        let p = values()[which].to_packet(GatewayRequestId::new(1)).unwrap();
        let mut bytes = p.payload().to_vec();
        bytes[offset] = value;
        assert!(
            SessionPayloadV3::decode(
                &GatewayPacketV3::new(p.packet_type(), p.request_id(), bytes).unwrap()
            )
            .is_err(),
            "case {which}/{offset}"
        );
    }
    for which in [2, 3, 4, 5] {
        let p = values()[which].to_packet(GatewayRequestId::new(1)).unwrap();
        let mut bytes = p.payload().to_vec();
        bytes[16..32].fill(0);
        assert!(
            SessionPayloadV3::decode(
                &GatewayPacketV3::new(p.packet_type(), p.request_id(), bytes).unwrap()
            )
            .is_err()
        );
    }
    let p = GatewayPacketV3::new(Kind::Evidence, GatewayRequestId::new(1), vec![]).unwrap();
    assert!(SessionPayloadV3::decode(&p).is_err());
    let bad = SessionPayloadV3::Refused {
        operation: Kind::Stop,
        reason: RefusalReasonV2::Busy,
        context: RefusalContextV2::None,
    };
    assert!(bad.to_packet(GatewayRequestId::new(1)).is_err());
    for modes in 0u8..=255 {
        let mut bytes = caps().encode().unwrap();
        bytes[4] = modes;
        assert_eq!(GatewayCapabilitiesV3::decode(&bytes).is_ok(), modes == 3);
    }
    for (rate, data, valid) in [
        (0, Some(2), false),
        (1, Some(0), false),
        (u32::MAX, Some(1), true),
        (500000, None, true),
    ] {
        let mut c = caps();
        c.nominal_bitrate_bps = rate;
        c.data_bitrate_bps = data;
        c.supports_can_fd = data.is_some();
        assert_eq!(c.encode().is_ok(), valid);
        if valid {
            assert_eq!(
                GatewayCapabilitiesV3::decode(&c.encode().unwrap()).unwrap(),
                c
            );
        }
    }
}
