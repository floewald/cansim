//! Envelope interoperability only: synthetic payloads are not session commands.
use cansim_physical::gateway_packet_v2::{
    GatewayPacketV2, GatewayPacketV2Codec, GatewayPacketV2StreamDecoder, GatewayPacketV2Type,
};
use cansim_physical::{
    GatewayPacket, GatewayPacketCodec, GatewayPacketDecodeError, GatewayPacketType,
    GatewayProtocolVersion, GatewayRequestId,
};

fn packet() -> GatewayPacketV2 {
    GatewayPacketV2::new(
        GatewayPacketV2Type::Start,
        GatewayRequestId::new(0x01020304),
        vec![0xaa, 0, 0x55],
    )
    .unwrap()
}

#[test]
fn shared_c_vectors_decode_and_reencode_exactly() {
    let source = include_str!("../../../hil/fixtures/gateway-envelope-v2.hex");
    assert_eq!(source.lines().next(), Some("# cansim-gateway-envelope-v2"));
    let mut count = 0;
    let mut seen = std::collections::BTreeSet::new();
    for line in source
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let (name, hex) = line.split_once(' ').unwrap();
        assert!(seen.insert(name), "duplicate vector label");
        assert_eq!(hex.len() % 2, 0);
        let bytes: Vec<_> = hex
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        let packet = GatewayPacketV2Codec::decode_framed(&bytes).unwrap();
        let expected = match name {
            "discover" | "empty" => GatewayPacketV2Type::Discover,
            "report" => GatewayPacketV2Type::DiscoveryReport,
            "evidence" => GatewayPacketV2Type::Evidence,
            "tx_request" => GatewayPacketV2Type::TxRequest,
            "tx_result" => GatewayPacketV2Type::TxResult,
            "start" => GatewayPacketV2Type::Start,
            "ready" => GatewayPacketV2Type::Ready,
            "stop" => GatewayPacketV2Type::Stop,
            "stopped" => GatewayPacketV2Type::Stopped,
            "refused" | "maximum" => GatewayPacketV2Type::Refused,
            _ => panic!("unexpected vector {name}"),
        };
        assert_eq!(packet.packet_type(), expected);
        assert_eq!(GatewayPacketV2Codec::encode(&packet), bytes, "{name}");
        assert!(
            GatewayPacketCodec::decode_framed(&bytes).is_err(),
            "legacy must not accept {name}"
        );
        if name == "maximum" {
            assert_eq!(bytes.len(), 130);
            assert_eq!(packet.payload(), &[0xaa; 114]);
        } else if name == "empty" {
            assert!(packet.payload().is_empty());
        } else {
            assert_eq!(packet.request_id(), GatewayRequestId::new(0x01020304));
            assert_eq!(packet.payload(), &[0xaa, 0, 0x55]);
        }
        count += 1;
    }
    assert_eq!(
        count, 12,
        "ten reserved types plus maximum and empty vectors"
    );
}

#[test]
fn legacy_and_v2_are_explicit_and_never_fallback() {
    let legacy = GatewayPacket::new(
        GatewayProtocolVersion::V1,
        GatewayPacketType::CapabilityRequest,
        0,
        GatewayRequestId::new(1),
        vec![],
    )
    .unwrap();
    let bytes = GatewayPacketCodec::encode(&legacy);
    assert!(matches!(
        GatewayPacketV2Codec::decode_framed(&bytes),
        Err(GatewayPacketDecodeError::UnsupportedVersion { .. })
    ));
    let encoded = GatewayPacketV2Codec::encode(&packet());
    assert!(matches!(
        GatewayPacketCodec::decode_framed(&encoded),
        Err(GatewayPacketDecodeError::UnsupportedVersion { .. })
    ));
    let mut stream = GatewayPacketV2StreamDecoder::new();
    assert!(matches!(
        stream.push(&bytes).as_slice(),
        [Err(GatewayPacketDecodeError::UnsupportedVersion { .. })]
    ));
    assert_eq!(stream.push(&encoded), vec![Ok(packet())]);
}

#[test]
fn all_split_points_and_damage_keep_valid_tail_without_automatic_reset() {
    let bytes = GatewayPacketV2Codec::encode(&packet());
    for split in 0..=bytes.len() {
        let mut stream = GatewayPacketV2StreamDecoder::new();
        let mut output = stream.push(&bytes[..split]);
        output.extend(stream.push(&bytes[split..]));
        assert_eq!(output, vec![Ok(packet())]);
    }
    for width in [1, 7, 256] {
        // A one-byte non-COBS frame followed by a good packet is a rejected
        // item plus a retained tail, never a reason to erase both.
        let joined = [&[0, 0, 0xff, 0][..], &bytes, &bytes].concat();
        let mut stream = GatewayPacketV2StreamDecoder::new();
        let output: Vec<_> = joined
            .chunks(width)
            .flat_map(|chunk| stream.push(chunk))
            .collect();
        assert_eq!(output.len(), 3);
        assert!(output[0].is_err());
        assert_eq!(&output[1..], &[Ok(packet()), Ok(packet())]);
    }
}

#[test]
fn bounds_oversize_recovery_and_explicit_parser_reset() {
    assert!(
        GatewayPacketV2::new(
            GatewayPacketV2Type::Evidence,
            GatewayRequestId::new(0),
            vec![1; 115]
        )
        .is_err()
    );
    let bytes = GatewayPacketV2Codec::encode(&packet());
    let mut stream = GatewayPacketV2StreamDecoder::new();
    assert_eq!(
        stream.push(&[1; 130]),
        vec![Err(GatewayPacketDecodeError::EncodedPacketTooLarge {
            max: 129
        })]
    );
    assert!(stream.push(&[1, 1]).is_empty());
    assert!(stream.push(&[0]).is_empty());
    assert_eq!(stream.push(&bytes), vec![Ok(packet())]);
    assert!(stream.push(&bytes[..4]).is_empty());
    stream.reset();
    assert_eq!(stream.push(&bytes), vec![Ok(packet())]);
}

#[test]
fn single_bit_damage_never_yields_a_valid_envelope() {
    let bytes = GatewayPacketV2Codec::encode(&packet());
    for position in 0..bytes.len() - 1 {
        for bit in 0..8 {
            let mut damaged = bytes.clone();
            damaged[position] ^= 1 << bit;
            assert!(
                GatewayPacketV2Codec::decode_framed(&damaged).is_err(),
                "byte {position}, bit {bit}"
            );
        }
    }
}
