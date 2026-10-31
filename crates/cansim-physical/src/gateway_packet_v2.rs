//! Strict wire 2.0 envelopes. See docs/architecture/gateway-packet-v2.md.
//! Payloads remain opaque: this module cannot establish readiness or authority.
use crate::gateway_packet::{GatewayFrameScanner, cobs_decode, cobs_encode, crc32c};
use crate::{
    GatewayPacketCodec, GatewayPacketDecodeError, GatewayPacketValidationError,
    GatewayProtocolVersion, GatewayRequestId,
};

/// Reserved v2 operation vocabulary; recognizing a type is not payload admission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GatewayPacketV2Type {
    /// Passive discovery request, never Start or Arm.
    Discover = 0x01,
    /// Read-only discovery response, not current-session readiness.
    DiscoveryReport = 0x02,
    /// Session-tagged receive grammar is validated by its separate payload codec.
    Evidence = 0x03,
    /// Scoped guarded control grammar; not generic CAN transmission or authority.
    TxRequest = 0x10,
    /// Correlated result grammar; current admission is separate.
    TxResult = 0x11,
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
    /// Optional read-only first-fault query; never capture or transmit authority.
    FaultQuery = 0x30,
    /// Correlated historical diagnostic snapshot, not canonical CAN evidence.
    FaultReport = 0x31,
}
impl GatewayPacketV2Type {
    fn from_value(value: u8) -> Option<Self> {
        Some(match value {
            0x01 => Self::Discover,
            0x02 => Self::DiscoveryReport,
            0x03 => Self::Evidence,
            0x10 => Self::TxRequest,
            0x11 => Self::TxResult,
            0x20 => Self::Start,
            0x21 => Self::Ready,
            0x22 => Self::Stop,
            0x23 => Self::Stopped,
            0x24 => Self::Refused,
            0x30 => Self::FaultQuery,
            0x31 => Self::FaultReport,
            _ => return None,
        })
    }
}

/// Immutable envelope with bounded opaque bytes, separate from legacy packets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayPacketV2 {
    packet_type: GatewayPacketV2Type,
    request_id: GatewayRequestId,
    payload: Vec<u8>,
}
impl GatewayPacketV2 {
    /// Constructs an envelope only. Correlation/session/body rules are not checked.
    pub fn new(
        packet_type: GatewayPacketV2Type,
        request_id: GatewayRequestId,
        payload: Vec<u8>,
    ) -> Result<Self, GatewayPacketValidationError> {
        if payload.len() > GatewayPacketV2Codec::MAX_PAYLOAD_BYTES {
            return Err(GatewayPacketValidationError::PayloadTooLarge {
                actual: payload.len(),
                max: GatewayPacketV2Codec::MAX_PAYLOAD_BYTES,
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
    pub const fn packet_type(&self) -> GatewayPacketV2Type {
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

/// Side-effect-free explicitly selected v2 codec. Legacy admission is unchanged.
pub struct GatewayPacketV2Codec;
impl GatewayPacketV2Codec {
    /// Payload bound after the shared 10-byte header and 4-byte checksum.
    pub const MAX_PAYLOAD_BYTES: usize = GatewayPacketCodec::MAX_DECODED_PACKET_BYTES - 14;
    /// Encodes one 2.0 header plus opaque payload, CRC and COBS delimiter.
    #[must_use]
    pub fn encode(packet: &GatewayPacketV2) -> Vec<u8> {
        let mut decoded = vec![2, 0, packet.packet_type as u8, 0];
        decoded.extend_from_slice(&packet.request_id.value().to_le_bytes());
        decoded.extend_from_slice(&(packet.payload.len() as u16).to_le_bytes());
        decoded.extend_from_slice(&packet.payload);
        decoded.extend_from_slice(&crc32c(&decoded).to_le_bytes());
        let mut framed = cobs_encode(&decoded);
        framed.push(0);
        framed
    }
    /// Decodes only v2. A v1 packet is an error, never a fallback negotiation.
    pub fn decode_framed(input: &[u8]) -> Result<GatewayPacketV2, GatewayPacketDecodeError> {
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
        if encoded.len() > GatewayPacketCodec::MAX_ENCODED_PACKET_BYTES {
            return Err(GatewayPacketDecodeError::EncodedPacketTooLarge {
                max: GatewayPacketCodec::MAX_ENCODED_PACKET_BYTES,
            });
        }
        Self::decode_encoded(encoded)
    }
    fn decode_encoded(encoded: &[u8]) -> Result<GatewayPacketV2, GatewayPacketDecodeError> {
        let decoded = cobs_decode(encoded)?;
        if decoded.len() > GatewayPacketCodec::MAX_DECODED_PACKET_BYTES {
            return Err(GatewayPacketDecodeError::DecodedPacketTooLarge {
                actual: decoded.len(),
                max: GatewayPacketCodec::MAX_DECODED_PACKET_BYTES,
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
        if version != GatewayProtocolVersion::new(2, 0) {
            return Err(GatewayPacketDecodeError::UnsupportedVersion { actual: version });
        }
        let packet_type = GatewayPacketV2Type::from_value(decoded[2])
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
        Ok(GatewayPacketV2 {
            packet_type,
            request_id: GatewayRequestId::new(u32::from_le_bytes(
                decoded[4..8].try_into().expect("ID width"),
            )),
            payload: decoded[10..crc_start].to_vec(),
        })
    }
}

/// Bounded arbitrary-chunk v2 decoder. It shares framing, not v1 acceptance.
#[derive(Debug, Default)]
pub struct GatewayPacketV2StreamDecoder {
    framing: GatewayFrameScanner,
}
impl GatewayPacketV2StreamDecoder {
    /// Creates a v2-only decoder; no endpoint or version discovery occurs.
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
    pub fn push(&mut self, input: &[u8]) -> Vec<Result<GatewayPacketV2, GatewayPacketDecodeError>> {
        self.framing
            .push(input)
            .into_iter()
            .map(|item| item.and_then(|encoded| GatewayPacketV2Codec::decode_encoded(&encoded)))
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
            let mut body = [2, 0, 0x20, 0, 1, 0, 0, 0, 0, 0];
            body[offset] = value;
            assert!(
                GatewayPacketV2Codec::decode_framed(&framed(&body)).is_err(),
                "offset {offset}"
            );
        }
    }
}
