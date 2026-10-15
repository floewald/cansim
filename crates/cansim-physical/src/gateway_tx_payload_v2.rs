//! T1–T5 grammar: docs/architecture/gateway-tx-payload-v2.md.
//! No live admission, authority mutation, automatic retry or controller call.
use crate::GatewayRequestId;
use crate::gateway_evidence_payload_v2::{EvidenceMetadataV2, EvidencePayloadV2Error, Reader};
use crate::gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Type as Kind};
use crate::gateway_session_payload_v2::{CaptureIdentityV2, SessionTerminalV2};
use std::fmt;

/// Request scope, distinct from a result's evidence lane on rejection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TxScopeV2 {
    pub identity: CaptureIdentityV2,
    pub configuration: u64,
}
/// Fixed H2 operations, never a generic frame sender.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TxOperationV2 {
    Arm = 1,
    MoveTo = 2,
    Disarm = 3,
}
/// One enabled motor-target-v1 target, with no ID/DLC/raw payload controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxControlV2 {
    Arm,
    MoveTo {
        grant_id: [u8; 16],
        target_ticks: u16,
    },
    Disarm {
        grant_id: [u8; 16],
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TxRequestPayloadV2 {
    pub scope: TxScopeV2,
    pub control: TxControlV2,
}
/// Bounded refusal reasons; parsing does not enforce the represented policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TxRejectionReasonV2 {
    NotArmed = 1,
    GrantMismatch = 2,
    Expired = 3,
    AlreadyConsumed = 4,
    InvalidRequest = 5,
    ControllerQueueUnavailable = 6,
    ControllerFault = 7,
    StaleScope = 8,
    SessionFenced = 9,
    Capacity = 10,
}
/// Trustworthy parsed request context, even when the target body was invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TxRequestContextV2 {
    pub scope: TxScopeV2,
    pub operation: TxOperationV2,
}
/// Controller acceptance, known terminal and uncertainty remain separate facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxResultBodyV2 {
    Grant {
        grant_id: [u8; 16],
        expires_at_us: u64,
    },
    Accepted {
        tx_id: u64,
    },
    Terminal {
        tx_id: u64,
        outcome: SessionTerminalV2,
    },
    Disarmed {
        grant_id: [u8; 16],
    },
    Rejected {
        reason: TxRejectionReasonV2,
        request: Option<TxRequestContextV2>,
    },
    /// Does not retire work, imply cancellation or allow replacement/Arm.
    Unknown {
        tx_id: u64,
    },
}
/// Evidence scope must be validated separately from original rejected scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TxResultPayloadV2 {
    pub metadata: EvidenceMetadataV2,
    pub body: TxResultBodyV2,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxPayloadV2Error {
    UnsupportedOperation,
    InvalidRequestId,
    InvalidShape,
    InvalidIdentity,
    InvalidBody,
}
impl fmt::Display for TxPayloadV2Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid v2 TX payload: {self:?}")
    }
}
impl std::error::Error for TxPayloadV2Error {}
type Error = TxPayloadV2Error;
impl From<EvidencePayloadV2Error> for Error {
    fn from(error: EvidencePayloadV2Error) -> Self {
        match error {
            EvidencePayloadV2Error::InvalidIdentity => Self::InvalidIdentity,
            _ => Self::InvalidShape,
        }
    }
}
fn token(value: &[u8; 16]) -> Result<(), Error> {
    if value.iter().any(|b| *b != 0) {
        Ok(())
    } else {
        Err(Error::InvalidIdentity)
    }
}
impl TxScopeV2 {
    fn validate(&self) -> Result<(), Error> {
        token(&self.identity.nonce)?;
        if self.identity.capture_epoch == 0 {
            return Err(Error::InvalidIdentity);
        }
        Ok(())
    }
    fn write(&self, bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&self.identity.boot.to_le_bytes());
        bytes.extend_from_slice(&self.identity.capture_epoch.to_le_bytes());
        bytes.extend_from_slice(&self.identity.nonce);
        bytes.extend_from_slice(&self.configuration.to_le_bytes());
    }
    fn read(r: &mut Reader<'_>) -> Result<Self, Error> {
        let value = Self {
            identity: CaptureIdentityV2 {
                boot: r.u64()?,
                capture_epoch: r.u64()?,
                nonce: r.array()?,
            },
            configuration: r.u64()?,
        };
        value.validate()?;
        Ok(value)
    }
}
impl TxOperationV2 {
    fn parse(value: u8) -> Result<Self, Error> {
        match value {
            1 => Ok(Self::Arm),
            2 => Ok(Self::MoveTo),
            3 => Ok(Self::Disarm),
            _ => Err(Error::InvalidBody),
        }
    }
}
fn packet(kind: Kind, id: GatewayRequestId, bytes: Vec<u8>) -> Result<GatewayPacketV2, Error> {
    if id.value() == 0 {
        return Err(Error::InvalidRequestId);
    }
    GatewayPacketV2::new(kind, id, bytes).map_err(|_| Error::InvalidShape)
}
fn reader(packet: &GatewayPacketV2, kind: Kind) -> Result<Reader<'_>, Error> {
    if packet.packet_type() != kind {
        return Err(Error::UnsupportedOperation);
    }
    if packet.request_id().value() == 0 {
        return Err(Error::InvalidRequestId);
    }
    Ok(Reader::new(packet.payload()))
}
impl TxRequestPayloadV2 {
    fn validate(&self) -> Result<(), Error> {
        self.scope.validate()?;
        match &self.control {
            TxControlV2::Arm => {}
            TxControlV2::MoveTo {
                grant_id,
                target_ticks,
            } => {
                token(grant_id)?;
                if *target_ticks > 1000 {
                    return Err(Error::InvalidBody);
                }
            }
            TxControlV2::Disarm { grant_id } => token(grant_id)?,
        }
        Ok(())
    }
    /// Pure bytes only. No valid grant, admission, expiry check or send is implied.
    pub fn to_packet(&self, id: GatewayRequestId) -> Result<GatewayPacketV2, Error> {
        self.validate()?;
        let mut bytes = Vec::with_capacity(60);
        self.scope.write(&mut bytes);
        match self.control {
            TxControlV2::Arm => bytes.push(1),
            TxControlV2::MoveTo {
                grant_id,
                target_ticks,
            } => {
                bytes.push(2);
                bytes.extend_from_slice(&grant_id);
                bytes.extend_from_slice(&target_ticks.to_le_bytes());
                bytes.push(1);
            }
            TxControlV2::Disarm { grant_id } => {
                bytes.push(3);
                bytes.extend_from_slice(&grant_id);
            }
        }
        packet(Kind::TxRequest, id, bytes)
    }
    pub fn decode(packet: &GatewayPacketV2) -> Result<Self, Error> {
        let mut r = reader(packet, Kind::TxRequest)?;
        let scope = TxScopeV2::read(&mut r)?;
        let control = match TxOperationV2::parse(r.byte()?)? {
            TxOperationV2::Arm => TxControlV2::Arm,
            TxOperationV2::MoveTo => {
                let grant_id = r.array()?;
                let target_ticks = u16::from_le_bytes(r.array()?);
                if r.byte()? != 1 {
                    return Err(Error::InvalidBody);
                }
                TxControlV2::MoveTo {
                    grant_id,
                    target_ticks,
                }
            }
            TxOperationV2::Disarm => TxControlV2::Disarm {
                grant_id: r.array()?,
            },
        };
        r.finish()?;
        let value = Self { scope, control };
        value.validate()?;
        Ok(value)
    }
}
impl TxResultPayloadV2 {
    fn validate(&self) -> Result<(), Error> {
        self.metadata.validate()?;
        match &self.body {
            TxResultBodyV2::Grant {
                grant_id,
                expires_at_us,
            } => {
                token(grant_id)?;
                if *expires_at_us <= self.metadata.device_time_us {
                    return Err(Error::InvalidBody);
                }
            }
            TxResultBodyV2::Disarmed { grant_id } => token(grant_id)?,
            TxResultBodyV2::Accepted { tx_id }
            | TxResultBodyV2::Terminal { tx_id, .. }
            | TxResultBodyV2::Unknown { tx_id } => {
                if *tx_id == 0 {
                    return Err(Error::InvalidBody);
                }
            }
            TxResultBodyV2::Rejected { reason, request } => {
                if let Some(context) = request {
                    context.scope.validate()?;
                    let same = context.scope
                        == TxScopeV2 {
                            identity: self.metadata.identity,
                            configuration: self.metadata.configuration,
                        };
                    // Never relabel a foreign request as current evidence, or
                    // turn a current rejection into a fake stale-session fact.
                    if (*reason == TxRejectionReasonV2::StaleScope && same)
                        || (*reason != TxRejectionReasonV2::StaleScope
                            && *reason != TxRejectionReasonV2::InvalidRequest
                            && !same)
                    {
                        return Err(Error::InvalidBody);
                    }
                } else if *reason != TxRejectionReasonV2::InvalidRequest {
                    return Err(Error::InvalidBody);
                }
            }
        }
        Ok(())
    }
    pub fn to_packet(&self, id: GatewayRequestId) -> Result<GatewayPacketV2, Error> {
        self.validate()?;
        let mut bytes = Vec::with_capacity(101);
        self.metadata.write(&mut bytes);
        match self.body {
            TxResultBodyV2::Grant {
                grant_id,
                expires_at_us,
            } => {
                bytes.push(1);
                bytes.extend_from_slice(&grant_id);
                bytes.extend_from_slice(&expires_at_us.to_le_bytes());
            }
            TxResultBodyV2::Accepted { tx_id } => {
                bytes.push(2);
                bytes.extend_from_slice(&tx_id.to_le_bytes());
            }
            TxResultBodyV2::Terminal { tx_id, outcome } => {
                bytes.push(3);
                bytes.extend_from_slice(&tx_id.to_le_bytes());
                bytes.push(outcome as u8);
            }
            TxResultBodyV2::Disarmed { grant_id } => {
                bytes.push(4);
                bytes.extend_from_slice(&grant_id);
            }
            TxResultBodyV2::Rejected { reason, request } => {
                bytes.extend_from_slice(&[5, reason as u8, u8::from(request.is_some())]);
                if let Some(context) = request {
                    context.scope.write(&mut bytes);
                    bytes.push(context.operation as u8);
                }
            }
            TxResultBodyV2::Unknown { tx_id } => {
                bytes.push(6);
                bytes.extend_from_slice(&tx_id.to_le_bytes());
            }
        }
        packet(Kind::TxResult, id, bytes)
    }
    pub fn decode(packet: &GatewayPacketV2) -> Result<Self, Error> {
        let mut r = reader(packet, Kind::TxResult)?;
        let metadata = EvidenceMetadataV2::read(&mut r)?;
        let body = match r.byte()? {
            1 => TxResultBodyV2::Grant {
                grant_id: r.array()?,
                expires_at_us: r.u64()?,
            },
            2 => TxResultBodyV2::Accepted { tx_id: r.u64()? },
            3 => {
                let tx_id = r.u64()?;
                let outcome = match r.byte()? {
                    0 => SessionTerminalV2::ControllerSuccess,
                    1 => SessionTerminalV2::ArbitrationLost,
                    2 => SessionTerminalV2::NoAcknowledgement,
                    3 => SessionTerminalV2::BusOff,
                    4 => SessionTerminalV2::ControllerError,
                    _ => return Err(Error::InvalidBody),
                };
                TxResultBodyV2::Terminal { tx_id, outcome }
            }
            4 => TxResultBodyV2::Disarmed {
                grant_id: r.array()?,
            },
            5 => {
                let reason = match r.byte()? {
                    1 => TxRejectionReasonV2::NotArmed,
                    2 => TxRejectionReasonV2::GrantMismatch,
                    3 => TxRejectionReasonV2::Expired,
                    4 => TxRejectionReasonV2::AlreadyConsumed,
                    5 => TxRejectionReasonV2::InvalidRequest,
                    6 => TxRejectionReasonV2::ControllerQueueUnavailable,
                    7 => TxRejectionReasonV2::ControllerFault,
                    8 => TxRejectionReasonV2::StaleScope,
                    9 => TxRejectionReasonV2::SessionFenced,
                    10 => TxRejectionReasonV2::Capacity,
                    _ => return Err(Error::InvalidBody),
                };
                let request = match r.byte()? {
                    0 => None,
                    1 => Some(TxRequestContextV2 {
                        scope: TxScopeV2::read(&mut r)?,
                        operation: TxOperationV2::parse(r.byte()?)?,
                    }),
                    _ => return Err(Error::InvalidBody),
                };
                TxResultBodyV2::Rejected { reason, request }
            }
            6 => TxResultBodyV2::Unknown { tx_id: r.u64()? },
            _ => return Err(Error::InvalidBody),
        };
        r.finish()?;
        let value = Self { metadata, body };
        value.validate()?;
        Ok(value)
    }
}
