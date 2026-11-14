//! Session-control wire grammar; see docs/architecture/gateway-session-payload-v3.md.
//! A parsed Ready is data, not an admitted live session. State/correlation and
//! controller/authority checks belong to the later owner/runtime layer.
use crate::GatewayRequestId;
use crate::gateway_packet_v3::{GatewayPacketV3, GatewayPacketV3Type as Kind};
use std::fmt;

use crate::gateway_capabilities_v3::GatewayCapabilitiesV3;
use crate::gateway_session_payload_v2::{
    CaptureIdentityV2, CaptureProposalV2, CaptureStateV2, RefusalContextV2, RefusalReasonV2,
};
/// Discovery is a reported configuration, not readiness or selected-profile proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscoveryReportV3 {
    pub boot: u64,
    pub configuration: u64,
    pub capture_epoch: u64,
    pub state: CaptureStateV2,
    pub capabilities: GatewayCapabilitiesV3,
}
/// Boundary fields carried by Ready; software clock µs, not wire timing.
/// The owner must cache an immutable retry reply; this value alone is not a cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadyV3 {
    pub proposal: CaptureProposalV2,
    pub capture_epoch: u64,
    pub configuration: u64,
    pub next_sequence: u64,
    pub device_time_us: u64,
    pub capabilities: GatewayCapabilitiesV3,
}
/// Seven control operations only. Canonical observations/TX remain separate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionPayloadV3 {
    Discover,
    DiscoveryReport(DiscoveryReportV3),
    Start(CaptureProposalV2),
    Ready(ReadyV3),
    Stop(CaptureIdentityV2),
    Stopped {
        identity: CaptureIdentityV2,
        next_sequence: u64,
        device_time_us: u64,
    },
    Refused {
        operation: Kind,
        reason: RefusalReasonV2,
        context: RefusalContextV2,
    },
}
/// Grammar rejection only, not a transport fault classification or state change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionPayloadV3Error {
    InvalidRequestId,
    UnsupportedOperation,
    InvalidShape,
    InvalidIdentity,
    InvalidEpoch,
    InvalidState,
    InvalidCapabilities,
    InvalidBoundary,
    InvalidDisposition,
    InvalidRefusal,
}
impl fmt::Display for SessionPayloadV3Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid v3 session payload: {self:?}")
    }
}
impl std::error::Error for SessionPayloadV3Error {}
type Error = SessionPayloadV3Error;

fn nonce(value: &[u8; 16]) -> Result<(), Error> {
    if value.iter().all(|byte| *byte == 0) {
        Err(Error::InvalidIdentity)
    } else {
        Ok(())
    }
}
fn identity(value: CaptureIdentityV2) -> Result<(), Error> {
    nonce(&value.nonce)?;
    if value.capture_epoch == 0 {
        Err(Error::InvalidEpoch)
    } else {
        Ok(())
    }
}
impl SessionPayloadV3 {
    // Both directions use these invariants. Public value fields do not let a
    // caller bypass the decode rules by constructing/mutating a message locally.
    fn validate(&self) -> Result<(), Error> {
        match *self {
            Self::Discover => {}
            Self::DiscoveryReport(report) => {
                report
                    .capabilities
                    .validate()
                    .map_err(|_| Error::InvalidCapabilities)?;
                match (report.state, report.capture_epoch) {
                    (CaptureStateV2::Idle, 0) | (CaptureStateV2::Failed, _) => {}
                    (CaptureStateV2::Idle, _) | (_, 0) => return Err(Error::InvalidState),
                    _ => {}
                }
            }
            Self::Start(proposal) => nonce(&proposal.nonce)?,
            Self::Ready(ready) => {
                nonce(&ready.proposal.nonce)?;
                // Never wrap MAX into a fresh epoch, and never accept a skipped one.
                if ready.proposal.predecessor_epoch.checked_add(1) != Some(ready.capture_epoch) {
                    return Err(Error::InvalidEpoch);
                }
                ready
                    .capabilities
                    .validate()
                    .map_err(|_| Error::InvalidCapabilities)?;
            }
            Self::Stop(value) => identity(value)?,
            Self::Stopped {
                identity: value, ..
            } => identity(value)?,
            Self::Refused {
                operation,
                reason,
                context,
            } => match (operation, context) {
                (Kind::Discover, RefusalContextV2::None) => {}
                (Kind::Start, RefusalContextV2::Proposal(proposal)) => nonce(&proposal.nonce)?,
                (Kind::Stop, RefusalContextV2::Identity(value)) => identity(value)?,
                (Kind::Start | Kind::Stop, RefusalContextV2::None)
                    if matches!(
                        reason,
                        RefusalReasonV2::Malformed | RefusalReasonV2::Unsupported
                    ) => {}
                _ => return Err(Error::InvalidRefusal),
            },
        }
        Ok(())
    }
    /// Revalidates caller-created/mutated values; encodes no authority or I/O.
    pub fn to_packet(&self, request_id: GatewayRequestId) -> Result<GatewayPacketV3, Error> {
        if request_id.value() == 0 {
            return Err(Error::InvalidRequestId);
        }
        self.validate()?;
        let mut bytes = Vec::new();
        let kind = match *self {
            Self::Discover => Kind::Discover,
            Self::DiscoveryReport(report) => {
                u64_bytes(&mut bytes, report.boot);
                u64_bytes(&mut bytes, report.configuration);
                u64_bytes(&mut bytes, report.capture_epoch);
                bytes.push(report.state as u8);
                bytes.extend_from_slice(
                    &report
                        .capabilities
                        .encode()
                        .map_err(|_| Error::InvalidCapabilities)?,
                );
                Kind::DiscoveryReport
            }
            Self::Start(proposal) => {
                proposal_bytes(&mut bytes, proposal);
                Kind::Start
            }
            Self::Ready(ready) => {
                proposal_bytes(&mut bytes, ready.proposal);
                u64_bytes(&mut bytes, ready.capture_epoch);
                u64_bytes(&mut bytes, ready.configuration);
                u64_bytes(&mut bytes, ready.next_sequence);
                boundary(&mut bytes, ready.device_time_us);
                bytes.extend_from_slice(
                    &ready
                        .capabilities
                        .encode()
                        .map_err(|_| Error::InvalidCapabilities)?,
                );
                Kind::Ready
            }
            Self::Stop(value) => {
                identity_bytes(&mut bytes, value);
                Kind::Stop
            }
            Self::Stopped {
                identity,
                next_sequence,
                device_time_us,
            } => {
                identity_bytes(&mut bytes, identity);
                u64_bytes(&mut bytes, next_sequence);
                boundary(&mut bytes, device_time_us);
                bytes.push(0); // No v3-session TX work to summarize, not physical quiescence.
                Kind::Stopped
            }
            Self::Refused {
                operation,
                reason,
                context,
            } => {
                bytes.extend_from_slice(&[operation as u8, reason as u8]);
                match context {
                    RefusalContextV2::None => bytes.push(0),
                    RefusalContextV2::Proposal(value) => {
                        bytes.push(1);
                        proposal_bytes(&mut bytes, value);
                    }
                    RefusalContextV2::Identity(value) => {
                        bytes.push(2);
                        identity_bytes(&mut bytes, value);
                    }
                }
                Kind::Refused
            }
        };
        GatewayPacketV3::new(kind, request_id, bytes).map_err(|_| Error::InvalidShape)
    }
    /// Checks exact grammar only; caller still checks request/session ownership.
    pub fn decode(packet: &GatewayPacketV3) -> Result<Self, Error> {
        if packet.request_id().value() == 0 {
            return Err(Error::InvalidRequestId);
        }
        let mut reader = Reader {
            bytes: packet.payload(),
            position: 0,
        };
        let message = match packet.packet_type() {
            Kind::Discover => Self::Discover,
            Kind::DiscoveryReport => Self::DiscoveryReport(DiscoveryReportV3 {
                boot: reader.u64()?,
                configuration: reader.u64()?,
                capture_epoch: reader.u64()?,
                state: match reader.byte()? {
                    0 => CaptureStateV2::Idle,
                    1 => CaptureStateV2::Starting,
                    2 => CaptureStateV2::Capturing,
                    3 => CaptureStateV2::Stopping,
                    4 => CaptureStateV2::Stopped,
                    5 => CaptureStateV2::Failed,
                    _ => return Err(Error::InvalidState),
                },
                capabilities: reader.capabilities()?,
            }),
            Kind::Start => Self::Start(reader.proposal()?),
            Kind::Ready => Self::Ready(ReadyV3 {
                proposal: reader.proposal()?,
                capture_epoch: reader.u64()?,
                configuration: reader.u64()?,
                next_sequence: reader.u64()?,
                device_time_us: reader.boundary()?,
                capabilities: reader.capabilities()?,
            }),
            Kind::Stop => Self::Stop(reader.identity()?),
            Kind::Stopped => {
                let identity = reader.identity()?;
                let next_sequence = reader.u64()?;
                let device_time_us = reader.boundary()?;
                if reader.byte()? != 0 {
                    return Err(Error::InvalidDisposition);
                }
                Self::Stopped {
                    identity,
                    next_sequence,
                    device_time_us,
                }
            }
            Kind::Refused => {
                let operation = match reader.byte()? {
                    1 => Kind::Discover,
                    0x20 => Kind::Start,
                    0x22 => Kind::Stop,
                    _ => return Err(Error::InvalidRefusal),
                };
                let reason = match reader.byte()? {
                    1 => RefusalReasonV2::Malformed,
                    2 => RefusalReasonV2::StaleIdentity,
                    3 => RefusalReasonV2::Busy,
                    4 => RefusalReasonV2::Capacity,
                    5 => RefusalReasonV2::Unsupported,
                    6 => RefusalReasonV2::Exhausted,
                    _ => return Err(Error::InvalidRefusal),
                };
                let context = match reader.byte()? {
                    0 => RefusalContextV2::None,
                    1 => RefusalContextV2::Proposal(reader.proposal()?),
                    2 => RefusalContextV2::Identity(reader.identity()?),
                    _ => return Err(Error::InvalidRefusal),
                };
                Self::Refused {
                    operation,
                    reason,
                    context,
                }
            }
            _ => return Err(Error::UnsupportedOperation),
        };
        if reader.position != reader.bytes.len() {
            return Err(Error::InvalidShape);
        }
        message.validate()?;
        Ok(message)
    }
}
fn u64_bytes(output: &mut Vec<u8>, value: u64) {
    output.extend_from_slice(&value.to_le_bytes());
}
fn proposal_bytes(output: &mut Vec<u8>, value: CaptureProposalV2) {
    u64_bytes(output, value.boot);
    u64_bytes(output, value.predecessor_epoch);
    output.extend_from_slice(&value.nonce);
}
fn identity_bytes(output: &mut Vec<u8>, value: CaptureIdentityV2) {
    u64_bytes(output, value.boot);
    u64_bytes(output, value.capture_epoch);
    output.extend_from_slice(&value.nonce);
}
fn boundary(output: &mut Vec<u8>, time: u64) {
    u64_bytes(output, time);
    output.push(0);
}
struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let end = self.position.checked_add(N).ok_or(Error::InvalidShape)?;
        let bytes = self
            .bytes
            .get(self.position..end)
            .ok_or(Error::InvalidShape)?;
        self.position = end;
        Ok(bytes.try_into().expect("checked width"))
    }
    fn byte(&mut self) -> Result<u8, Error> {
        Ok(self.take::<1>()?[0])
    }
    fn u64(&mut self) -> Result<u64, Error> {
        Ok(u64::from_le_bytes(self.take()?))
    }
    fn proposal(&mut self) -> Result<CaptureProposalV2, Error> {
        Ok(CaptureProposalV2 {
            boot: self.u64()?,
            predecessor_epoch: self.u64()?,
            nonce: self.take()?,
        })
    }
    fn identity(&mut self) -> Result<CaptureIdentityV2, Error> {
        Ok(CaptureIdentityV2 {
            boot: self.u64()?,
            capture_epoch: self.u64()?,
            nonce: self.take()?,
        })
    }
    fn capabilities(&mut self) -> Result<GatewayCapabilitiesV3, Error> {
        GatewayCapabilitiesV3::decode(&self.take::<9>()?).map_err(|_| Error::InvalidCapabilities)
    }
    fn boundary(&mut self) -> Result<u64, Error> {
        let time = self.u64()?;
        if self.byte()? != 0 {
            return Err(Error::InvalidBoundary);
        }
        Ok(time)
    }
}
