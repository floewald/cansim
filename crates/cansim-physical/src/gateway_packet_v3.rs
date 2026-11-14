//! Strict wire 3.0 envelopes. See docs/architecture/gateway-packet-v3.md.
//! Payloads remain opaque: this module cannot establish readiness or authority.
use crate::gateway_packet::{GatewayFrameScanner, cobs_decode, cobs_encode, crc32c};
use crate::{
    GatewayPacketDecodeError, GatewayPacketValidationError, GatewayProtocolVersion,
    GatewayRequestId,
};

/// Reserved v3 operation vocabulary; recognizing a type is not payload admission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GatewayPacketV3Type {
    /// Passive discovery request, never Start or Arm.
    Discover = 0x01,
    /// Read-only discovery response, not current-session readiness.
    DiscoveryReport = 0x02,
    /// Session-tagged receive grammar is validated by its separate payload codec.
    Evidence = 0x03,
    /// Fresh capture-session proposal, distinct from TX authority.
    Start = 0x20,
    /// Correlated capture boundary, not peer-liveness or Arm proof.
    Ready = 0x21,
    /// Explicit capture close request, not actuator stop.
    Stop = 0x22,
    /// Capture-close receipt, not recording finalization.
    Stopped = 0x23,
    /// Correlated operation refusal; body validation remains separate.
    Refused = 0x24,
}
impl GatewayPacketV3Type {
    fn from_value(value: u8) -> Option<Self> {
        Some(match value {
            0x01 => Self::Discover,
            0x02 => Self::DiscoveryReport,
            0x03 => Self::Evidence,
            0x20 => Self::Start,
            0x21 => Self::Ready,
            0x22 => Self::Stop,
            0x23 => Self::Stopped,
            0x24 => Self::Refused,
            _ => return None,
        })
    }
}

/// Immutable envelope with bounded opaque bytes, separate from legacy packets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayPacketV3 {
    packet_type: GatewayPacketV3Type,
    request_id: GatewayRequestId,
    payload: Vec<u8>,
}
impl GatewayPacketV3 {
    /// Constructs an envelope only. Correlation/session/body rules are not checked.
    pub fn new(
        packet_type: GatewayPacketV3Type,
        request_id: GatewayRequestId,
        payload: Vec<u8>,
    ) -> Result<Self, GatewayPacketValidationError> {
        if payload.len() > GatewayPacketV3Codec::MAX_PAYLOAD_BYTES {
            return Err(GatewayPacketValidationError::PayloadTooLarge {
                actual: payload.len(),
                max: GatewayPacketV3Codec::MAX_PAYLOAD_BYTES,
            });
        }
        Ok(Self {
            packet_type,
            request_id,
            payload,
        })
    }
    /// Returns only the reserved operation tag; body validation is separate.
    #[must_use]
    pub const fn packet_type(&self) -> GatewayPacketV3Type {
        self.packet_type
    }
    /// Returns the opaque wire correlation value, not an admitted operation.
    #[must_use]
    pub const fn request_id(&self) -> GatewayRequestId {
        self.request_id
    }
    /// Returns unchanged opaque bytes; no implicit v1/session interpretation.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
}

/// Side-effect-free explicitly selected v3 codec. Legacy admission is unchanged.
pub struct GatewayPacketV3Codec;
impl GatewayPacketV3Codec {
    /// Decoded envelope bound, independent of legacy limits.
    pub const MAX_DECODED_PACKET_BYTES: usize = 256;
    /// COBS bytes before the delimiter (includes a possible 254-byte run).
    pub const MAX_ENCODED_PACKET_BYTES: usize = 258;
    /// Maximum encoded envelope including delimiter.
    pub const MAX_FRAMED_PACKET_BYTES: usize = 259;
    /// Payload bound after the shared 10-byte header and 4-byte checksum.
    pub const MAX_PAYLOAD_BYTES: usize = Self::MAX_DECODED_PACKET_BYTES - 14;
    /// Encodes one 3.0 header plus opaque payload, CRC and COBS delimiter.
    #[must_use]
    pub fn encode(packet: &GatewayPacketV3) -> Vec<u8> {
        let mut decoded = vec![3, 0, packet.packet_type as u8, 0];
        decoded.extend_from_slice(&packet.request_id.value().to_le_bytes());
        decoded.extend_from_slice(&(packet.payload.len() as u16).to_le_bytes());
        decoded.extend_from_slice(&packet.payload);
        decoded.extend_from_slice(&crc32c(&decoded).to_le_bytes());
        let mut framed = cobs_encode(&decoded);
        framed.push(0);
        framed
    }
    /// Decodes only v3. A v1 packet is an error, never a fallback negotiation.
    pub fn decode_framed(input: &[u8]) -> Result<GatewayPacketV3, GatewayPacketDecodeError> {
        let Some((&delimiter, encoded)) = input.split_last() else {
            return Err(GatewayPacketDecodeError::EmptyPacket);
        };
        if delimiter != 0 {
            return Err(GatewayPacketDecodeError::MissingDelimiter);
        }
        if encoded.is_empty() {
            return Err(GatewayPacketDecodeError::EmptyPacket);
        }
        if encoded.contains(&0) {
            return Err(GatewayPacketDecodeError::CobsMalformed);
        }
        if encoded.len() > Self::MAX_ENCODED_PACKET_BYTES {
            return Err(GatewayPacketDecodeError::EncodedPacketTooLarge {
                max: Self::MAX_ENCODED_PACKET_BYTES,
            });
        }
        Self::decode_encoded(encoded)
    }
    fn decode_encoded(encoded: &[u8]) -> Result<GatewayPacketV3, GatewayPacketDecodeError> {
        let decoded = cobs_decode(encoded)?;
        if decoded.len() > Self::MAX_DECODED_PACKET_BYTES {
            return Err(GatewayPacketDecodeError::DecodedPacketTooLarge {
                actual: decoded.len(),
                max: Self::MAX_DECODED_PACKET_BYTES,
            });
        }
        if decoded.len() < 14 {
            return Err(GatewayPacketDecodeError::PacketTooShort {
                actual: decoded.len(),
                min: 14,
            });
        }
        let crc_start = decoded.len() - 4;
        let expected = u32::from_le_bytes(decoded[crc_start..].try_into().expect("CRC width"));
        let actual = crc32c(&decoded[..crc_start]);
        if expected != actual {
            return Err(GatewayPacketDecodeError::CrcMismatch { expected, actual });
        }
        let version = GatewayProtocolVersion::new(decoded[0], decoded[1]);
        if version != GatewayProtocolVersion::new(3, 0) {
            return Err(GatewayPacketDecodeError::UnsupportedVersion { actual: version });
        }
        let packet_type = GatewayPacketV3Type::from_value(decoded[2])
            .ok_or(GatewayPacketDecodeError::UnknownPacketType { value: decoded[2] })?;
        if decoded[3] != 0 {
            return Err(GatewayPacketDecodeError::UnsupportedFlags { flags: decoded[3] });
        }
        let declared = usize::from(u16::from_le_bytes(
            decoded[8..10].try_into().expect("length width"),
        ));
        let actual = crc_start - 10;
        if declared != actual {
            return Err(GatewayPacketDecodeError::LengthMismatch { declared, actual });
        }
        Ok(GatewayPacketV3 {
            packet_type,
            request_id: GatewayRequestId::new(u32::from_le_bytes(
                decoded[4..8].try_into().expect("ID width"),
            )),
            payload: decoded[10..crc_start].to_vec(),
        })
    }
}

/// Bounded arbitrary-chunk v3 decoder. It shares framing, not legacy acceptance.
#[derive(Debug, Default)]
pub struct GatewayPacketV3StreamDecoder {
    framing: GatewayFrameScanner<258>,
}
impl GatewayPacketV3StreamDecoder {
    /// Creates a v3-only decoder; no endpoint or version discovery occurs.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            framing: GatewayFrameScanner::new(),
        }
    }
    /// Explicit parser reset only; not a session/fault/authority reset.
    pub fn reset(&mut self) {
        self.framing.reset();
    }
    /// Returns all completed items in order. Batch size is caller-input bounded.
    #[must_use]
    pub fn push(&mut self, input: &[u8]) -> Vec<Result<GatewayPacketV3, GatewayPacketDecodeError>> {
        self.framing
            .push(input)
            .into_iter()
            .map(|item| item.and_then(|encoded| GatewayPacketV3Codec::decode_encoded(&encoded)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn framed(body: &[u8]) -> Vec<u8> {
        let mut body = body.to_vec();
        body.extend_from_slice(&crc32c(&body).to_le_bytes());
        let mut bytes = cobs_encode(&body);
        bytes.push(0);
        bytes
    }
    #[test]
    fn valid_crc_does_not_admit_invalid_header_or_declared_length() {
        for (offset, value) in [(0, 1), (1, 1), (2, 0x7f), (3, 1), (8, 1), (9, 1)] {
            let mut body = [3, 0, 0x20, 0, 1, 0, 0, 0, 0, 0];
            body[offset] = value;
            assert!(
                GatewayPacketV3Codec::decode_framed(&framed(&body)).is_err(),
                "offset {offset}"
            );
        }
    }
    #[test]
    fn cobs_long_run_and_crc_valid_reserved_tags_are_rejected() {
        let raw = vec![0x55; 256];
        let encoded = cobs_encode(&raw);
        assert_eq!(encoded.len(), 258);
        assert_eq!(encoded[0], 255);
        assert_eq!(cobs_decode(&encoded).unwrap(), raw);
        let mut framed_bytes = encoded;
        framed_bytes.push(0);
        assert!(GatewayPacketV3Codec::decode_framed(&framed_bytes).is_err());
        for tag in [0x10, 0x11, 0x30, 0x31, 0xff] {
            let body = [3, 0, tag, 0, 1, 0, 0, 0, 0, 0];
            assert!(matches!(
                GatewayPacketV3Codec::decode_framed(&framed(&body)),
                Err(GatewayPacketDecodeError::UnknownPacketType { .. })
            ));
        }
        for body in [vec![], vec![0; 13]] {
            assert!(GatewayPacketV3Codec::decode_framed(&framed(&body)).is_err());
        }
    }
}
