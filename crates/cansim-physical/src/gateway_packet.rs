//! Bounded binary envelope for the private ESP32 gateway serial stream.
//!
//! This module deliberately stops at packet integrity and envelope validation.
//! It has no serial I/O, CAN controller, typed physical event mapping, or
//! transmit authority. Therefore successfully decoding a packet cannot itself
//! observe or transmit a CAN frame.

use std::fmt;

/// The one supported v1 wire version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GatewayProtocolVersion {
    major: u8,
    minor: u8,
}

impl GatewayProtocolVersion {
    /// Initial gateway protocol version.
    pub const V1: Self = Self { major: 1, minor: 0 };

    /// Creates a wire version value. Support is checked by [`GatewayPacket`].
    #[must_use]
    pub const fn new(major: u8, minor: u8) -> Self {
        Self { major, minor }
    }

    /// Returns the wire major version.
    #[must_use]
    pub const fn major(self) -> u8 {
        self.major
    }

    /// Returns the wire minor version.
    #[must_use]
    pub const fn minor(self) -> u8 {
        self.minor
    }
}

/// The small v1 envelope vocabulary. Payload meaning remains a future adapter
/// mapping concern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum GatewayPacketType {
    /// Host requests one capability report.
    CapabilityRequest = 0x01,
    /// Gateway reports its capabilities.
    Capabilities = 0x02,
    /// Gateway reports one typed lifecycle, observation, loss, or health item.
    GatewayEvent = 0x03,
    /// Host requests narrowly policy-checked transmit processing.
    TxRequest = 0x10,
    /// Gateway reports a correlated transmit result.
    TxResult = 0x11,
}

impl GatewayPacketType {
    /// Returns the stable v1 wire value.
    #[must_use]
    pub const fn value(self) -> u8 {
        self as u8
    }

    fn from_value(value: u8) -> Option<Self> {
        match value {
            0x01 => Some(Self::CapabilityRequest),
            0x02 => Some(Self::Capabilities),
            0x03 => Some(Self::GatewayEvent),
            0x10 => Some(Self::TxRequest),
            0x11 => Some(Self::TxResult),
            _ => None,
        }
    }
}

/// Correlates a request with gateway acceptance and terminal results.
///
/// A zero value is reserved for unsolicited gateway events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GatewayRequestId(u32);

impl GatewayRequestId {
    /// Creates one wire request identifier.
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the wire request identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// A validated v1 gateway envelope. It is not a typed CAN or TX event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayPacket {
    version: GatewayProtocolVersion,
    packet_type: GatewayPacketType,
    flags: u8,
    request_id: GatewayRequestId,
    payload: Vec<u8>,
}

impl GatewayPacket {
    /// Creates a bounded, supported v1 packet envelope.
    pub fn new(
        version: GatewayProtocolVersion,
        packet_type: GatewayPacketType,
        flags: u8,
        request_id: GatewayRequestId,
        payload: Vec<u8>,
    ) -> Result<Self, GatewayPacketValidationError> {
        validate_header(version, flags, payload.len())?;
        Ok(Self {
            version,
            packet_type,
            flags,
            request_id,
            payload,
        })
    }

    /// Returns the packet version.
    #[must_use]
    pub const fn version(&self) -> GatewayProtocolVersion {
        self.version
    }

    /// Returns the envelope packet type, not a decoded CAN meaning.
    #[must_use]
    pub const fn packet_type(&self) -> GatewayPacketType {
        self.packet_type
    }

    /// Returns v1 flags. They are always zero in this initial protocol.
    #[must_use]
    pub const fn flags(&self) -> u8 {
        self.flags
    }

    /// Returns the request correlation identifier.
    #[must_use]
    pub const fn request_id(&self) -> GatewayRequestId {
        self.request_id
    }

    /// Returns the opaque packet payload.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
}

/// Packet construction rejected an unsupported wire invariant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayPacketValidationError {
    /// The version has no v1 decoder/encoder behavior.
    UnsupportedVersion { actual: GatewayProtocolVersion },
    /// Flags are reserved until a version explicitly defines them.
    UnsupportedFlags { flags: u8 },
    /// The payload cannot fit in the bounded decoded v1 packet.
    PayloadTooLarge { actual: usize, max: usize },
}

impl fmt::Display for GatewayPacketValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedVersion { actual } => write!(
                formatter,
                "unsupported gateway packet version {}.{}",
                actual.major(),
                actual.minor()
            ),
            Self::UnsupportedFlags { flags } => {
                write!(formatter, "unsupported gateway packet flags {flags:#04x}")
            }
            Self::PayloadTooLarge { actual, max } => write!(
                formatter,
                "gateway packet payload is {actual} bytes but the maximum is {max}"
            ),
        }
    }
}

impl std::error::Error for GatewayPacketValidationError {}

/// One malformed or unsupported item at the serial packet boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayPacketDecodeError {
    /// A caller attempted to decode an empty delimiter-only frame directly.
    EmptyPacket,
    /// A framed packet had no final COBS delimiter.
    MissingDelimiter,
    /// An unexpected delimiter appeared inside one framed packet.
    CobsMalformed,
    /// The COBS-decoded bytes exceed the v1 bounded packet size.
    DecodedPacketTooLarge { actual: usize, max: usize },
    /// The streaming encoded buffer exceeded its bounded v1 size.
    EncodedPacketTooLarge { max: usize },
    /// The decoded bytes cannot hold the required header and CRC.
    PacketTooShort { actual: usize, min: usize },
    /// The CRC-32C did not match the bytes before it.
    CrcMismatch { expected: u32, actual: u32 },
    /// The packet version has no v1 decoder behavior.
    UnsupportedVersion { actual: GatewayProtocolVersion },
    /// The wire type has no v1 envelope meaning.
    UnknownPacketType { value: u8 },
    /// Reserved v1 flags were nonzero.
    UnsupportedFlags { flags: u8 },
    /// The header payload length disagreed with the received bytes.
    LengthMismatch { declared: usize, actual: usize },
}

impl fmt::Display for GatewayPacketDecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPacket => write!(formatter, "empty gateway packet"),
            Self::MissingDelimiter => write!(formatter, "gateway packet is missing its delimiter"),
            Self::CobsMalformed => write!(formatter, "malformed COBS gateway packet"),
            Self::DecodedPacketTooLarge { actual, max } => write!(
                formatter,
                "decoded gateway packet is {actual} bytes but the maximum is {max}"
            ),
            Self::EncodedPacketTooLarge { max } => write!(
                formatter,
                "encoded gateway packet exceeded the {max}-byte maximum"
            ),
            Self::PacketTooShort { actual, min } => write!(
                formatter,
                "gateway packet is {actual} bytes but needs at least {min}"
            ),
            Self::CrcMismatch { expected, actual } => write!(
                formatter,
                "gateway CRC-32C mismatch: expected {expected:#010x}, got {actual:#010x}"
            ),
            Self::UnsupportedVersion { actual } => write!(
                formatter,
                "unsupported gateway packet version {}.{}",
                actual.major(),
                actual.minor()
            ),
            Self::UnknownPacketType { value } => {
                write!(formatter, "unknown gateway packet type {value:#04x}")
            }
            Self::UnsupportedFlags { flags } => {
                write!(formatter, "unsupported gateway packet flags {flags:#04x}")
            }
            Self::LengthMismatch { declared, actual } => write!(
                formatter,
                "gateway payload length is {declared} in the header but {actual} in the packet"
            ),
        }
    }
}

impl std::error::Error for GatewayPacketDecodeError {}

/// Stateless codec for one bounded COBS-delimited v1 packet.
pub struct GatewayPacketCodec;

impl GatewayPacketCodec {
    /// Maximum decoded v1 packet length, including header and CRC-32C.
    pub const MAX_DECODED_PACKET_BYTES: usize = 128;
    /// Maximum COBS-encoded v1 packet length, excluding its `0x00` delimiter.
    pub const MAX_ENCODED_PACKET_BYTES: usize = 129;
    const HEADER_BYTES: usize = 10;
    const CRC_BYTES: usize = 4;
    const MIN_PACKET_BYTES: usize = Self::HEADER_BYTES + Self::CRC_BYTES;
    const MAX_PAYLOAD_BYTES: usize = Self::MAX_DECODED_PACKET_BYTES - Self::MIN_PACKET_BYTES;

    /// Serializes one validated envelope with CRC-32C, COBS framing, and a
    /// trailing zero delimiter.
    #[must_use]
    pub fn encode(packet: &GatewayPacket) -> Vec<u8> {
        let mut decoded = Vec::with_capacity(Self::MIN_PACKET_BYTES + packet.payload.len());
        decoded.push(packet.version.major());
        decoded.push(packet.version.minor());
        decoded.push(packet.packet_type.value());
        decoded.push(packet.flags);
        decoded.extend_from_slice(&packet.request_id.value().to_le_bytes());
        decoded.extend_from_slice(&(packet.payload.len() as u16).to_le_bytes());
        decoded.extend_from_slice(&packet.payload);
        decoded.extend_from_slice(&crc32c(&decoded).to_le_bytes());

        let mut encoded = cobs_encode(&decoded);
        encoded.push(0);
        encoded
    }

    /// Decodes exactly one COBS-framed packet, including its final delimiter.
    /// It returns only a validated envelope; it cannot create a typed physical
    /// event or invoke CAN transmission.
    pub fn decode_framed(input: &[u8]) -> Result<GatewayPacket, GatewayPacketDecodeError> {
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

    fn decode_encoded(encoded: &[u8]) -> Result<GatewayPacket, GatewayPacketDecodeError> {
        let decoded = cobs_decode(encoded)?;
        if decoded.len() > Self::MAX_DECODED_PACKET_BYTES {
            return Err(GatewayPacketDecodeError::DecodedPacketTooLarge {
                actual: decoded.len(),
                max: Self::MAX_DECODED_PACKET_BYTES,
            });
        }
        if decoded.len() < Self::MIN_PACKET_BYTES {
            return Err(GatewayPacketDecodeError::PacketTooShort {
                actual: decoded.len(),
                min: Self::MIN_PACKET_BYTES,
            });
        }

        let crc_start = decoded.len() - Self::CRC_BYTES;
        let expected = u32::from_le_bytes(decoded[crc_start..].try_into().expect("CRC width"));
        let actual = crc32c(&decoded[..crc_start]);
        if expected != actual {
            return Err(GatewayPacketDecodeError::CrcMismatch { expected, actual });
        }

        let version = GatewayProtocolVersion::new(decoded[0], decoded[1]);
        if version != GatewayProtocolVersion::V1 {
            return Err(GatewayPacketDecodeError::UnsupportedVersion { actual: version });
        }
        let packet_type = GatewayPacketType::from_value(decoded[2])
            .ok_or(GatewayPacketDecodeError::UnknownPacketType { value: decoded[2] })?;
        let flags = decoded[3];
        if flags != 0 {
            return Err(GatewayPacketDecodeError::UnsupportedFlags { flags });
        }
        let request_id = GatewayRequestId::new(u32::from_le_bytes(
            decoded[4..8].try_into().expect("request ID width"),
        ));
        let declared_length = usize::from(u16::from_le_bytes(
            decoded[8..10].try_into().expect("payload length width"),
        ));
        let actual_length = crc_start - Self::HEADER_BYTES;
        if declared_length != actual_length {
            return Err(GatewayPacketDecodeError::LengthMismatch {
                declared: declared_length,
                actual: actual_length,
            });
        }

        Ok(GatewayPacket {
            version,
            packet_type,
            flags,
            request_id,
            payload: decoded[Self::HEADER_BYTES..crc_start].to_vec(),
        })
    }
}

/// Stateful delimiter scanner for arbitrary serial chunks.
///
/// It accepts fragmentation and concatenation. After a malformed or oversized
/// packet it discards only until the next delimiter, then resumes scanning.
#[derive(Debug, Default)]
pub struct GatewayPacketStreamDecoder {
    framing: GatewayFrameScanner,
}

impl GatewayPacketStreamDecoder {
    /// Creates an empty legacy-v1 stream decoder. It never accepts v2.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            framing: GatewayFrameScanner::new(),
        }
    }

    /// Drops partial bytes at an explicitly owned transport boundary.
    pub fn reset(&mut self) {
        self.framing.reset();
    }

    /// Returns ordered legacy envelopes or errors; no version fallback.
    #[must_use]
    pub fn push(&mut self, input: &[u8]) -> Vec<Result<GatewayPacket, GatewayPacketDecodeError>> {
        self.framing
            .push(input)
            .into_iter()
            .map(|item| item.and_then(|encoded| GatewayPacketCodec::decode_encoded(&encoded)))
            .collect()
    }
}

// Sharing byte collection does not share version admission: each public
// decoder applies its own strict validator after the same bounded framing.
#[derive(Debug, Default)]
pub(crate) struct GatewayFrameScanner {
    encoded: Vec<u8>,
    discarding_until_delimiter: bool,
}

impl GatewayFrameScanner {
    /// Creates an empty bounded encoded-frame collector.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            encoded: Vec::new(),
            discarding_until_delimiter: false,
        }
    }

    /// Drops any partial packet and oversize-recovery state at a confirmed
    /// transport lifecycle boundary. A later reconnect must begin parsing at
    /// its first byte rather than inheriting bytes from an old connection.
    pub fn reset(&mut self) {
        self.encoded.clear();
        self.discarding_until_delimiter = false;
    }

    /// Collects completed encoded frames or size errors in input order.
    /// Empty delimiters are ignored; version/integrity admission happens later.
    #[must_use]
    pub fn push(&mut self, input: &[u8]) -> Vec<Result<Vec<u8>, GatewayPacketDecodeError>> {
        let mut completed = Vec::new();
        for &byte in input {
            if self.discarding_until_delimiter {
                if byte == 0 {
                    self.discarding_until_delimiter = false;
                }
                continue;
            }

            if byte == 0 {
                if !self.encoded.is_empty() {
                    completed.push(Ok(std::mem::take(&mut self.encoded)));
                }
                continue;
            }

            if self.encoded.len() == GatewayPacketCodec::MAX_ENCODED_PACKET_BYTES {
                self.encoded.clear();
                self.discarding_until_delimiter = true;
                completed.push(Err(GatewayPacketDecodeError::EncodedPacketTooLarge {
                    max: GatewayPacketCodec::MAX_ENCODED_PACKET_BYTES,
                }));
                continue;
            }
            self.encoded.push(byte);
        }
        completed
    }
}

fn validate_header(
    version: GatewayProtocolVersion,
    flags: u8,
    payload_length: usize,
) -> Result<(), GatewayPacketValidationError> {
    if version != GatewayProtocolVersion::V1 {
        return Err(GatewayPacketValidationError::UnsupportedVersion { actual: version });
    }
    if flags != 0 {
        return Err(GatewayPacketValidationError::UnsupportedFlags { flags });
    }
    if payload_length > GatewayPacketCodec::MAX_PAYLOAD_BYTES {
        return Err(GatewayPacketValidationError::PayloadTooLarge {
            actual: payload_length,
            max: GatewayPacketCodec::MAX_PAYLOAD_BYTES,
        });
    }
    Ok(())
}

pub(crate) fn cobs_encode(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(input.len() + (input.len() / 254) + 1);
    let mut code_index = 0;
    let mut code = 1_u8;
    output.push(0);

    for &byte in input {
        if byte == 0 {
            output[code_index] = code;
            code_index = output.len();
            output.push(0);
            code = 1;
        } else {
            output.push(byte);
            code = code.wrapping_add(1);
            if code == 0xFF {
                output[code_index] = code;
                code_index = output.len();
                output.push(0);
                code = 1;
            }
        }
    }
    output[code_index] = code;
    output
}

pub(crate) fn cobs_decode(input: &[u8]) -> Result<Vec<u8>, GatewayPacketDecodeError> {
    if input.is_empty() {
        return Err(GatewayPacketDecodeError::CobsMalformed);
    }
    let mut output = Vec::with_capacity(input.len());
    let mut index = 0;
    while index < input.len() {
        let code = input[index];
        if code == 0 {
            return Err(GatewayPacketDecodeError::CobsMalformed);
        }
        index += 1;
        let copied = usize::from(code - 1);
        if index + copied > input.len() {
            return Err(GatewayPacketDecodeError::CobsMalformed);
        }
        output.extend_from_slice(&input[index..index + copied]);
        index += copied;
        if code != 0xFF && index < input.len() {
            output.push(0);
        }
    }
    Ok(output)
}

pub(crate) fn crc32c(input: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for &byte in input {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0x82F6_3B78
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_decoded_for_test(decoded_without_crc: &[u8]) -> Vec<u8> {
        let mut decoded = decoded_without_crc.to_vec();
        decoded.extend_from_slice(&crc32c(&decoded).to_le_bytes());
        let mut encoded = cobs_encode(&decoded);
        encoded.push(0);
        encoded
    }

    #[test]
    fn rejects_supported_crc_with_unsupported_version_before_envelope_creation() {
        let encoded = encode_decoded_for_test(&[2, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
        assert!(matches!(
            GatewayPacketCodec::decode_framed(&encoded),
            Err(GatewayPacketDecodeError::UnsupportedVersion { .. })
        ));
    }

    #[test]
    fn rejects_supported_crc_with_inconsistent_payload_length_before_envelope_creation() {
        let encoded = encode_decoded_for_test(&[1, 0, 1, 0, 9, 0, 0, 0, 2, 0, 0x22]);
        assert!(matches!(
            GatewayPacketCodec::decode_framed(&encoded),
            Err(GatewayPacketDecodeError::LengthMismatch {
                declared: 2,
                actual: 1
            })
        ));
    }

    #[test]
    fn rejects_supported_crc_with_unknown_type_or_nonzero_v1_flags() {
        let unknown_type = encode_decoded_for_test(&[1, 0, 0x7F, 0, 0, 0, 0, 0, 0, 0]);
        assert!(matches!(
            GatewayPacketCodec::decode_framed(&unknown_type),
            Err(GatewayPacketDecodeError::UnknownPacketType { value: 0x7F })
        ));

        let flags = encode_decoded_for_test(&[1, 0, 1, 0x80, 0, 0, 0, 0, 0, 0]);
        assert!(matches!(
            GatewayPacketCodec::decode_framed(&flags),
            Err(GatewayPacketDecodeError::UnsupportedFlags { flags: 0x80 })
        ));
    }

    #[test]
    fn construction_rejects_an_oversize_payload_before_encoding() {
        assert!(matches!(
            GatewayPacket::new(
                GatewayProtocolVersion::V1,
                GatewayPacketType::GatewayEvent,
                0,
                GatewayRequestId::new(0),
                vec![0; GatewayPacketCodec::MAX_DECODED_PACKET_BYTES],
            ),
            Err(GatewayPacketValidationError::PayloadTooLarge { .. })
        ));
    }

    #[test]
    fn crc32c_matches_the_standard_check_value() {
        assert_eq!(crc32c(b"123456789"), 0xE306_9283);
    }
}
