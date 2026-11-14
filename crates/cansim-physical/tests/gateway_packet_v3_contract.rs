//! Offline wire compatibility only; no endpoint or controller admission.
use cansim_physical::gateway_packet_v2::*;
use cansim_physical::gateway_packet_v3::*;
use cansim_physical::{GatewayPacketCodec, GatewayRequestId};

fn packet(payload: Vec<u8>) -> GatewayPacketV3 {
    GatewayPacketV3::new(
        GatewayPacketV3Type::Evidence,
        GatewayRequestId::new(0),
        payload,
    )
    .unwrap()
}
#[test]
fn full_fd_sized_and_maximum_envelopes_roundtrip_without_broadening_v2() {
    for length in [0, 129, 242] {
        let value = packet(vec![0xab; length]);
        let bytes = GatewayPacketV3Codec::encode(&value);
        assert!(bytes.len() <= 259);
        assert_eq!(GatewayPacketV3Codec::decode_framed(&bytes).unwrap(), value);
        assert!(GatewayPacketV2Codec::decode_framed(&bytes).is_err());
        assert!(GatewayPacketCodec::decode_framed(&bytes).is_err());
        for split in 0..=bytes.len() {
            let mut stream = GatewayPacketV3StreamDecoder::new();
            let mut got = stream.push(&bytes[..split]);
            got.extend(stream.push(&bytes[split..]));
            assert_eq!(got, vec![Ok(value.clone())]);
        }
    }
    assert!(
        GatewayPacketV3::new(
            GatewayPacketV3Type::Evidence,
            GatewayRequestId::new(0),
            vec![0; 243]
        )
        .is_err()
    );
    assert_eq!(GatewayPacketV2Codec::MAX_PAYLOAD_BYTES, 114);
    assert_eq!(GatewayPacketCodec::MAX_ENCODED_PACKET_BYTES, 129);
    let old = GatewayPacketV2::new(
        GatewayPacketV2Type::Discover,
        GatewayRequestId::new(1),
        vec![],
    )
    .unwrap();
    assert!(GatewayPacketV3Codec::decode_framed(&GatewayPacketV2Codec::encode(&old)).is_err());
}
#[test]
fn damaged_truncated_and_oversized_packets_recover_only_at_delimiter() {
    let value = packet(vec![0x55; 242]);
    let bytes = GatewayPacketV3Codec::encode(&value);
    for end in 0..bytes.len() {
        assert!(GatewayPacketV3Codec::decode_framed(&bytes[..end]).is_err());
    }
    for index in 0..bytes.len() - 1 {
        let mut damaged = bytes.clone();
        damaged[index] ^= 1;
        assert!(GatewayPacketV3Codec::decode_framed(&damaged).is_err());
    }
    let mut stream = GatewayPacketV3StreamDecoder::new();
    let oversized = vec![1; 259];
    let errors = stream.push(&oversized);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].is_err());
    assert!(stream.push(&bytes).is_empty()); // This frame's delimiter only ends discard.
    assert_eq!(stream.push(&bytes), vec![Ok(value)]);
    let _ = stream.push(&bytes[..7]);
    stream.reset();
    assert_eq!(stream.push(&bytes).len(), 1);
}
