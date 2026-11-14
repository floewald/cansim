//! R1–R4 receive grammar: docs/architecture/gateway-packet-v3.md.
//! Values are session-tagged wire evidence, not admitted current physical facts.
//! The later owner supplies the host clock/endpoint and validates Ready/order.
use crate::GatewayRequestId;
use crate::gateway_capabilities_v3::GatewayCapabilitiesV3;
use crate::gateway_packet_v3::{GatewayPacketV3, GatewayPacketV3Type};

use cansim_core::{
    CanCapturePoint, CanFdFlags, CanFrame, CanIdentifier, ClassicDlc, ErrorStateIndicator,
};
use std::fmt;

// Identity, clock provenance, health and loss retain their exact v2 semantics.
use crate::gateway_evidence_payload_v2::{
    EvidenceControllerV2, EvidenceHealthV2, EvidenceLossQuantityV2, EvidenceLossReasonV2,
    EvidenceMetadataV2, EvidencePayloadV2Error, Reader,
};
/// Receive bodies only. Local TX echo is not a controller result or ECU ACK.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceBodyV3 {
    Frame {
        capture_point: CanCapturePoint,
        frame: CanFrame,
    },
    Capabilities {
        nominal_bitrate_bps: u32,
        supports_classic_can: bool,
        supports_can_fd: bool,
        data_bitrate_bps: Option<u32>,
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
pub struct EvidencePayloadV3 {
    pub metadata: EvidenceMetadataV2,
    pub body: EvidenceBodyV3,
}
/// Grammar failure only; the session owner determines fault/retention policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidencePayloadV3Error {
    UnsupportedOperation,
    InvalidRequestId,
    InvalidShape,
    InvalidIdentity,
    InvalidProvenance,
    InvalidBody,
}
impl fmt::Display for EvidencePayloadV3Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid v3 evidence payload: {self:?}")
    }
}
impl std::error::Error for EvidencePayloadV3Error {}
type Error = EvidencePayloadV3Error;
impl From<EvidencePayloadV2Error> for Error {
    fn from(value: EvidencePayloadV2Error) -> Self {
        match value {
            EvidencePayloadV2Error::UnsupportedOperation => Self::UnsupportedOperation,
            EvidencePayloadV2Error::InvalidRequestId => Self::InvalidRequestId,
            EvidencePayloadV2Error::InvalidShape => Self::InvalidShape,
            EvidencePayloadV2Error::InvalidIdentity => Self::InvalidIdentity,
            EvidencePayloadV2Error::InvalidProvenance => Self::InvalidProvenance,
            EvidencePayloadV2Error::InvalidBody => Self::InvalidBody,
        }
    }
}

impl EvidencePayloadV3 {
    fn validate(&self) -> Result<(), Error> {
        self.metadata.validate()?;
        match &self.body {
            EvidenceBodyV3::Frame { capture_point, .. } => {
                if matches!(capture_point, CanCapturePoint::VirtualBusMonitor) {
                    return Err(Error::InvalidBody);
                }
            }
            EvidenceBodyV3::Capabilities {
                nominal_bitrate_bps,
                supports_classic_can,
                supports_can_fd,
                data_bitrate_bps,
            } => {
                GatewayCapabilitiesV3 {
                    nominal_bitrate_bps: *nominal_bitrate_bps,
                    supports_classic_can: *supports_classic_can,
                    supports_can_fd: *supports_can_fd,
                    data_bitrate_bps: *data_bitrate_bps,
                }
                .validate()
                .map_err(|_| Error::InvalidBody)?;
            }
            EvidenceBodyV3::Loss {
                quantity: EvidenceLossQuantityV2::Exact(0),
                ..
            } => return Err(Error::InvalidBody),
            _ => {}
        }
        Ok(())
    }
    /// Revalidates mutable fields. Encoding cannot increment a sequence or send.
    pub fn to_packet(&self) -> Result<GatewayPacketV3, Error> {
        self.validate()?;
        let mut bytes = Vec::with_capacity(129);
        self.metadata.write(&mut bytes);
        match &self.body {
            EvidenceBodyV3::Frame {
                capture_point,
                frame,
            } => {
                bytes.push(1);
                bytes.push(u8::from(
                    *capture_point == CanCapturePoint::AdapterLocalTxEcho,
                ));
                let fd = frame.fd_flags();
                bytes.push(
                    u8::from(frame.identifier().is_extended())
                        | (u8::from(frame.requested_dlc().is_some()) << 1)
                        | (u8::from(fd.is_some()) << 2)
                        | (u8::from(fd.is_some_and(|f| f.bit_rate_switch())) << 3)
                        | (u8::from(fd.is_some_and(|f| {
                            f.error_state_indicator() == ErrorStateIndicator::ErrorPassive
                        })) << 4),
                );
                bytes.extend_from_slice(&frame.identifier().raw().to_le_bytes());
                bytes.push(frame.data_length_code());
                // Remote DLC describes a request. Never synthesize its data bytes.
                if let Some(data) = frame.payload() {
                    bytes.extend_from_slice(data);
                }
            }
            EvidenceBodyV3::Capabilities {
                nominal_bitrate_bps,
                supports_classic_can,
                supports_can_fd,
                data_bitrate_bps,
            } => {
                bytes.push(2);
                bytes.extend_from_slice(
                    &GatewayCapabilitiesV3 {
                        nominal_bitrate_bps: *nominal_bitrate_bps,
                        supports_classic_can: *supports_classic_can,
                        supports_can_fd: *supports_can_fd,
                        data_bitrate_bps: *data_bitrate_bps,
                    }
                    .encode()
                    .map_err(|_| Error::InvalidBody)?,
                );
            }
            EvidenceBodyV3::Health(value) => bytes.extend_from_slice(&[3, *value as u8]),
            EvidenceBodyV3::Controller(value) => bytes.extend_from_slice(&[5, *value as u8]),
            EvidenceBodyV3::Loss { quantity, reason } => {
                let (tag, count) = match quantity {
                    EvidenceLossQuantityV2::Unknown => (0, 0),
                    EvidenceLossQuantityV2::Exact(value) => (1, *value),
                };
                bytes.extend_from_slice(&[6, tag]);
                bytes.extend_from_slice(&count.to_le_bytes());
                bytes.push(*reason as u8);
            }
        }
        GatewayPacketV3::new(
            GatewayPacketV3Type::Evidence,
            GatewayRequestId::new(0),
            bytes,
        )
        .map_err(|_| Error::InvalidShape)
    }
    /// Checks exact grammar only. Old/foreign identity remains data, not current.
    pub fn decode(packet: &GatewayPacketV3) -> Result<Self, Error> {
        if packet.packet_type() != GatewayPacketV3Type::Evidence {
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
                if flags & !31 != 0
                    || (flags & 4 != 0 && flags & 2 != 0)
                    || (flags & 4 == 0 && flags & 24 != 0)
                {
                    return Err(Error::InvalidBody);
                }
                let raw = r.u32()?;
                let id = if flags & 1 == 0 {
                    CanIdentifier::standard(raw)
                } else {
                    CanIdentifier::extended(raw)
                }
                .map_err(|_| Error::InvalidBody)?;
                let dlc = r.byte()?;
                let frame = if flags & 4 != 0 {
                    let lengths = [0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 20, 24, 32, 48, 64];
                    let len = *lengths.get(usize::from(dlc)).ok_or(Error::InvalidBody)?;
                    CanFrame::fd_data(
                        id,
                        r.take(len)?,
                        CanFdFlags::new(
                            flags & 8 != 0,
                            if flags & 16 != 0 {
                                ErrorStateIndicator::ErrorPassive
                            } else {
                                ErrorStateIndicator::ErrorActive
                            },
                        ),
                    )
                    .map_err(|_| Error::InvalidBody)?
                } else {
                    let dlc = ClassicDlc::new(dlc).map_err(|_| Error::InvalidBody)?;
                    if flags & 2 != 0 {
                        CanFrame::classic_remote(id, dlc)
                    } else {
                        CanFrame::classic_data(id, r.take(usize::from(dlc.value()))?)
                            .map_err(|_| Error::InvalidBody)?
                    }
                };
                EvidenceBodyV3::Frame {
                    capture_point,
                    frame,
                }
            }
            2 => {
                let value =
                    GatewayCapabilitiesV3::decode(r.take(9)?).map_err(|_| Error::InvalidBody)?;
                EvidenceBodyV3::Capabilities {
                    nominal_bitrate_bps: value.nominal_bitrate_bps,
                    supports_classic_can: value.supports_classic_can,
                    supports_can_fd: value.supports_can_fd,
                    data_bitrate_bps: value.data_bitrate_bps,
                }
            }
            3 => EvidenceBodyV3::Health(match r.byte()? {
                0 => EvidenceHealthV2::Ready,
                1 => EvidenceHealthV2::Degraded,
                2 => EvidenceHealthV2::Faulted,
                _ => return Err(Error::InvalidBody),
            }),
            5 => EvidenceBodyV3::Controller(match r.byte()? {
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
                EvidenceBodyV3::Loss { quantity, reason }
            }
            _ => return Err(Error::InvalidBody),
        };
        r.finish()?;
        let value = Self { metadata, body };
        value.validate()?;
        Ok(value)
    }
}
