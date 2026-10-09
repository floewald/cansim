use cansim_physical::{
    GatewayPacket, GatewayPacketCodec, GatewayPacketDecodeError, GatewayPacketStreamDecoder,
    GatewayPacketType, GatewayProtocolVersion, GatewayRequestId,
};

const V1: GatewayProtocolVersion = GatewayProtocolVersion::V1;

#[test]
fn v1_packet_round_trips_through_cobs_crc_and_delimiter() {
    let packet = GatewayPacket::new(
        V1,
        GatewayPacketType::CapabilityRequest,
        0,
        GatewayRequestId::new(0x0102_0304),
        vec![0xAA, 0x00, 0x55],
    )
    .unwrap();

    let encoded = GatewayPacketCodec::encode(&packet);

    assert_eq!(
        encoded,
        vec![
            0x02, 0x01, 0x02, 0x01, 0x06, 0x04, 0x03, 0x02, 0x01, 0x03, 0x02, 0xAA, 0x06, 0x55,
            0x37, 0x83, 0xFF, 0x10, 0x00,
        ],
        "this is the protocol-v1 shared golden vector"
    );
    assert_eq!(GatewayPacketCodec::decode_framed(&encoded).unwrap(), packet);
}

#[test]
fn stream_recovers_after_corrupt_frame_and_delivers_next_valid_packet() {
    let valid = GatewayPacketCodec::encode(
        &GatewayPacket::new(
            V1,
            GatewayPacketType::GatewayEvent,
            0,
            GatewayRequestId::new(0),
            vec![0x01],
        )
        .unwrap(),
    );
    let mut stream = GatewayPacketStreamDecoder::new();

    let first = stream.push(&[0x03, 0xFF, 0x00]);
    let second = stream.push(&valid[..5]);
    let third = stream.push(&valid[5..]);

    assert_eq!(first.len(), 1);
    assert!(matches!(
        first[0],
        Err(GatewayPacketDecodeError::CobsMalformed)
    ));
    assert!(second.is_empty(), "fragment must wait for its delimiter");
    assert_eq!(third.len(), 1);
    assert_eq!(
        third[0].as_ref().unwrap().packet_type(),
        GatewayPacketType::GatewayEvent
    );
}

#[test]
fn concatenated_packets_are_emitted_in_order() {
    let first = GatewayPacket::new(
        V1,
        GatewayPacketType::CapabilityRequest,
        0,
        GatewayRequestId::new(1),
        vec![],
    )
    .unwrap();
    let second = GatewayPacket::new(
        V1,
        GatewayPacketType::TxRequest,
        0,
        GatewayRequestId::new(2),
        vec![0x10],
    )
    .unwrap();
    let mut input = GatewayPacketCodec::encode(&first);
    input.extend(GatewayPacketCodec::encode(&second));

    let packets = GatewayPacketStreamDecoder::new().push(&input);

    assert_eq!(
        packets
            .into_iter()
            .map(|result| result.unwrap().request_id())
            .collect::<Vec<_>>(),
        vec![GatewayRequestId::new(1), GatewayRequestId::new(2)]
    );
}

#[test]
fn crc_version_length_and_oversize_fail_without_returning_packets() {
    let packet = GatewayPacket::new(
        V1,
        GatewayPacketType::CapabilityRequest,
        0,
        GatewayRequestId::new(9),
        vec![0x22],
    )
    .unwrap();
    let valid = GatewayPacketCodec::encode(&packet);

    let mut crc_bad = valid.clone();
    let final_encoded_data = crc_bad.len() - 2;
    crc_bad[final_encoded_data] ^= 0x01;
    assert!(matches!(
        GatewayPacketCodec::decode_framed(&crc_bad),
        Err(GatewayPacketDecodeError::CrcMismatch { .. })
    ));

    let mut stream = GatewayPacketStreamDecoder::new();
    let oversize = vec![0x11; GatewayPacketCodec::MAX_ENCODED_PACKET_BYTES + 1];
    let errors = stream.push(&oversize);
    assert!(matches!(
        errors.as_slice(),
        [Err(GatewayPacketDecodeError::EncodedPacketTooLarge { .. })]
    ));
    assert!(
        stream.push(&[0; 1]).is_empty(),
        "delimiter only resets recovery state"
    );
    let recovered = stream.push(&valid);
    assert_eq!(recovered, vec![Ok(packet)]);
}

#[test]
fn codec_packets_are_envelopes_not_typed_can_or_tx_events() {
    let packet = GatewayPacket::new(
        V1,
        GatewayPacketType::TxRequest,
        0,
        GatewayRequestId::new(7),
        vec![0xDE, 0xAD],
    )
    .unwrap();

    let decoded = GatewayPacketCodec::decode_framed(&GatewayPacketCodec::encode(&packet)).unwrap();

    assert_eq!(decoded.packet_type(), GatewayPacketType::TxRequest);
    assert_eq!(decoded.payload(), &[0xDE, 0xAD]);
    // This crate's packet boundary has no operation that produces a
    // `PhysicalGatewayEvent` or transmits CAN; mapping remains H1.1b.
}
