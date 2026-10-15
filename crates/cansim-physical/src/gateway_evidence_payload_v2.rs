//! R1–R4 receive grammar: docs/architecture/gateway-evidence-payload-v2.md.
//! Values are session-tagged wire evidence, not admitted current physical facts.
//! The later owner supplies the host clock/endpoint and validates Ready/order.
use crate::GatewayRequestId;
use crate::gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Type};
use crate::gateway_session_payload_v2::CaptureIdentityV2;
use cansim_core::{CanCapturePoint, CanFrame, CanIdentifier, ClassicDlc};
use std::fmt;

/// Peer-owned identity and software observation clock in µs; no host labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvidenceMetadataV2 {
    pub identity: CaptureIdentityV2,
    pub configuration: u64,
    pub stream_sequence: u64,
    pub device_time_us: u64,
}
/// Reported health, never a capture/authority state transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EvidenceHealthV2 {
    Ready = 0,
    Degraded = 1,
    Faulted = 2,
}
/// Reported CAN controller state, not actuator output state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EvidenceControllerV2 {
    Stopped = 0,
    Running = 1,
    ErrorPassive = 2,
    BusOff = 3,
}
/// A source omission count; Unknown must never be treated as exact zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceLossQuantityV2 {
    Unknown,
    Exact(u32),
}
/// Boundary that actually dropped evidence, separate from host/UI/storage loss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EvidenceLossReasonV2 {
    ControllerReceiveOverflow = 0,
    GatewayEgressQueueOverflow = 1,
}
/// Receive bodies only. Local TX echo is not a controller result or ECU ACK.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceBodyV2 {
    Frame {
        capture_point: CanCapturePoint,
        frame: CanFrame,
    },
    Capabilities {
        nominal_bitrate_bps: u32,
    },
    Health(EvidenceHealthV2),
    Controller(EvidenceControllerV2),
    Loss {
        quantity: EvidenceLossQuantityV2,
        reason: EvidenceLossReasonV2,
    },
}
/// Complete unsolicited receive payload; no live admission or canonical mapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidencePayloadV2 {
    pub metadata: EvidenceMetadataV2,
    pub body: EvidenceBodyV2,
}
/// Grammar failure only; the session owner determines fault/retention policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidencePayloadV2Error {
    UnsupportedOperation,
    InvalidRequestId,
    InvalidShape,
    InvalidIdentity,
    InvalidProvenance,
    InvalidBody,
}
impl fmt::Display for EvidencePayloadV2Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid v2 evidence payload: {self:?}")
    }
}
impl std::error::Error for EvidencePayloadV2Error {}
type Error = EvidencePayloadV2Error;

impl EvidenceMetadataV2 {
    // Shared with the TX result codec: one R1 record, not divergent copies of
    // session identity, clock provenance or byte order at the two lanes.
    pub(crate) fn validate(&self) -> Result<(), Error> {
        if self.identity.capture_epoch == 0 || self.identity.nonce.iter().all(|byte| *byte == 0) {
            return Err(Error::InvalidIdentity);
        }
        Ok(())
    }
    pub(crate) fn write(&self, bytes: &mut Vec<u8>) {
        for value in [self.identity.boot, self.identity.capture_epoch] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(&self.identity.nonce);
        for value in [
            self.configuration,
            self.stream_sequence,
            self.device_time_us,
        ] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.push(0); // Software observation time only; not wire/hardware timing.
    }
    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, Error> {
        let value = Self {
            identity: CaptureIdentityV2 {
                boot: r.u64()?,
                capture_epoch: r.u64()?,
                nonce: r.array()?,
            },
            configuration: r.u64()?,
            stream_sequence: r.u64()?,
            device_time_us: r.u64()?,
        };
        if r.byte()? != 0 {
            return Err(Error::InvalidProvenance);
        }
        value.validate()?;
        Ok(value)
    }
}
impl EvidencePayloadV2 {
    fn validate(&self) -> Result<(), Error> {
        self.metadata.validate()?;
        match &self.body {
            EvidenceBodyV2::Frame {
                capture_point,
                frame,
            } => {
                if matches!(capture_point, CanCapturePoint::VirtualBusMonitor)
                    || matches!(frame, CanFrame::FdData(_))
                {
                    return Err(Error::InvalidBody);
                }
            }
            EvidenceBodyV2::Capabilities {
                nominal_bitrate_bps: 0,
            }
            | EvidenceBodyV2::Loss {
                quantity: EvidenceLossQuantityV2::Exact(0),
                ..
            } => return Err(Error::InvalidBody),
            _ => {}
        }
        Ok(())
    }
    /// Revalidates mutable fields. Encoding cannot increment a sequence or send.
    pub fn to_packet(&self) -> Result<GatewayPacketV2, Error> {
        self.validate()?;
        let mut bytes = Vec::with_capacity(73);
        self.metadata.write(&mut bytes);
        match &self.body {
            EvidenceBodyV2::Frame {
                capture_point,
                frame,
            } => {
                bytes.push(1);
                bytes.push(u8::from(
                    *capture_point == CanCapturePoint::AdapterLocalTxEcho,
                ));
                bytes.push(
                    u8::from(frame.identifier().is_extended())
                        | (u8::from(frame.requested_dlc().is_some()) << 1),
                );
                bytes.extend_from_slice(&frame.identifier().raw().to_le_bytes());
                bytes.push(frame.data_length_code());
                // Remote DLC describes a request. Never synthesize its data bytes.
                if let Some(data) = frame.payload() {
                    bytes.extend_from_slice(data);
                }
            }
            EvidenceBodyV2::Capabilities {
                nominal_bitrate_bps,
            } => {
                bytes.push(2);
                bytes.extend_from_slice(&nominal_bitrate_bps.to_le_bytes());
                bytes.push(1);
            }
            EvidenceBodyV2::Health(value) => bytes.extend_from_slice(&[3, *value as u8]),
            EvidenceBodyV2::Controller(value) => bytes.extend_from_slice(&[5, *value as u8]),
            EvidenceBodyV2::Loss { quantity, reason } => {
                let (tag, count) = match quantity {
                    EvidenceLossQuantityV2::Unknown => (0, 0),
                    EvidenceLossQuantityV2::Exact(value) => (1, *value),
                };
                bytes.extend_from_slice(&[6, tag]);
                bytes.extend_from_slice(&count.to_le_bytes());
                bytes.push(*reason as u8);
            }
        }
        GatewayPacketV2::new(
            GatewayPacketV2Type::Evidence,
            GatewayRequestId::new(0),
            bytes,
        )
        .map_err(|_| Error::InvalidShape)
    }
    /// Checks exact grammar only. Old/foreign identity remains data, not current.
    pub fn decode(packet: &GatewayPacketV2) -> Result<Self, Error> {
        if packet.packet_type() != GatewayPacketV2Type::Evidence {
            return Err(Error::UnsupportedOperation);
        }
        if packet.request_id().value() != 0 {
            return Err(Error::InvalidRequestId);
        }
        let mut r = Reader::new(packet.payload());
        let metadata = EvidenceMetadataV2::read(&mut r)?;
        let body = match r.byte()? {
            1 => {
                let capture_point = match r.byte()? {
                    0 => CanCapturePoint::AdapterBusCapture,
                    1 => CanCapturePoint::AdapterLocalTxEcho,
                    _ => return Err(Error::InvalidBody),
                };
                let flags = r.byte()?;
                if flags & !3 != 0 {
                    return Err(Error::InvalidBody);
                }
                let raw = r.u32()?;
                let id = if flags & 1 == 0 {
                    CanIdentifier::standard(raw)
                } else {
                    CanIdentifier::extended(raw)
                }
                .map_err(|_| Error::InvalidBody)?;
                let dlc = ClassicDlc::new(r.byte()?).map_err(|_| Error::InvalidBody)?;
                let frame = if flags & 2 != 0 {
                    CanFrame::classic_remote(id, dlc)
                } else {
                    CanFrame::classic_data(id, r.take(usize::from(dlc.value()))?)
                        .map_err(|_| Error::InvalidBody)?
                };
                EvidenceBodyV2::Frame {
                    capture_point,
                    frame,
                }
            }
            2 => {
                let nominal_bitrate_bps = r.u32()?;
                if r.byte()? != 1 {
                    return Err(Error::InvalidBody);
                }
                EvidenceBodyV2::Capabilities {
                    nominal_bitrate_bps,
                }
            }
            3 => EvidenceBodyV2::Health(match r.byte()? {
                0 => EvidenceHealthV2::Ready,
                1 => EvidenceHealthV2::Degraded,
                2 => EvidenceHealthV2::Faulted,
                _ => return Err(Error::InvalidBody),
            }),
            5 => EvidenceBodyV2::Controller(match r.byte()? {
                0 => EvidenceControllerV2::Stopped,
                1 => EvidenceControllerV2::Running,
                2 => EvidenceControllerV2::ErrorPassive,
                3 => EvidenceControllerV2::BusOff,
                _ => return Err(Error::InvalidBody),
            }),
            6 => {
                let tag = r.byte()?;
                let count = r.u32()?;
                let quantity = match (tag, count) {
                    (0, 0) => EvidenceLossQuantityV2::Unknown,
                    (1, 1..) => EvidenceLossQuantityV2::Exact(count),
                    _ => return Err(Error::InvalidBody),
                };
                let reason = match r.byte()? {
                    0 => EvidenceLossReasonV2::ControllerReceiveOverflow,
                    1 => EvidenceLossReasonV2::GatewayEgressQueueOverflow,
                    _ => return Err(Error::InvalidBody),
                };
                EvidenceBodyV2::Loss { quantity, reason }
            }
            _ => return Err(Error::InvalidBody),
        };
        if r.position != r.bytes.len() {
            return Err(Error::InvalidShape);
        }
        let value = Self { metadata, body };
        value.validate()?;
        Ok(value)
    }
}
// A bounded cursor keeps truncation from becoming unchecked indexing. All
// allocations remain limited by the envelope and the Classic DLC validation.
pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}
impl<'a> Reader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }
    pub(crate) fn finish(self) -> Result<(), Error> {
        if self.position == self.bytes.len() {
            Ok(())
        } else {
            Err(Error::InvalidShape)
        }
    }
    pub(crate) fn take(&mut self, length: usize) -> Result<&'a [u8], Error> {
        let end = self
            .position
            .checked_add(length)
            .ok_or(Error::InvalidShape)?;
        let value = self
            .bytes
            .get(self.position..end)
            .ok_or(Error::InvalidShape)?;
        self.position = end;
        Ok(value)
    }
    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        self.take(N)?.try_into().map_err(|_| Error::InvalidShape)
    }
    pub(crate) fn byte(&mut self) -> Result<u8, Error> {
        Ok(self.array::<1>()?[0])
    }
    pub(crate) fn u32(&mut self) -> Result<u32, Error> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    pub(crate) fn u64(&mut self) -> Result<u64, Error> {
        Ok(u64::from_le_bytes(self.array()?))
    }
}
