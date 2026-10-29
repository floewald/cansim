//! R5 extension of the optional first-fault report; schema1 is unchanged.
use crate::{
    GatewayRequestId,
    gateway_fault_payload_v2::FaultReport,
    gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Type as Kind},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ProgressPhase {
    Entered = 1,
    Completed = 2,
    Failed = 3,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Breadcrumb {
    pub boot: u64,
    pub sequence: u32,
    pub stage: u8,
    pub phase: ProgressPhase,
    /// Same instrumented boot's software clock. None is encoded as u64::MAX;
    /// real SDK microseconds are nonnegative i64, so that sentinel is disjoint.
    pub device_time_us: Option<u64>,
    pub error_code: i32,
    pub alerts: u32,
}
impl Breadcrumb {
    pub fn validate(self) -> Result<(), &'static str> {
        if self.sequence == 0
            || !matches!(
                self.stage,
                1 | 2 | 3 | 10 | 11 | 12 | 20 | 30 | 40 | 50 | 60 | 70 | 80
            )
            || self.device_time_us.is_some_and(|t| t > i64::MAX as u64)
            || (self.phase != ProgressPhase::Failed && (self.error_code != 0 || self.alerts != 0))
        {
            return Err("invalid retained breadcrumb");
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RetentionDisposition {
    Excluded = 0,
    Missing = 1,
    Invalid = 2,
    Valid = 3,
}
/// Conservative allow-list for the pinned ESP-IDF reset reason enumeration.
/// Hardware must still establish whether RTC actually survives each case.
pub fn retention_eligible(reset_reason: u8) -> bool {
    matches!(reset_reason, 3 | 4 | 5 | 6 | 7 | 8 | 10 | 12 | 15)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestartDiagnostics {
    /// esp_reset_reason() for CURRENT boot, not the previous breadcrumb's cause.
    pub reset_reason: u8,
    pub disposition: RetentionDisposition,
    /// Last committed instrumented boot; not necessarily the immediate reset
    /// predecessor if a boot failed before the instrumentation's first store.
    pub previous: Option<Breadcrumb>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestartReport {
    pub fault: FaultReport,
    pub restart: RestartDiagnostics,
}

pub fn restart_request(id: GatewayRequestId) -> Result<GatewayPacketV2, &'static str> {
    if id.value() == 0 {
        return Err("zero diagnostic request ID");
    }
    GatewayPacketV2::new(Kind::FaultQuery, id, vec![2]).map_err(|_| "invalid restart request")
}
pub fn decode_restart_request(p: &GatewayPacketV2) -> Result<(), &'static str> {
    if p.packet_type() != Kind::FaultQuery || p.request_id().value() == 0 || p.payload() != [2] {
        return Err("invalid restart query");
    }
    Ok(())
}
impl RestartReport {
    pub fn to_packet(self, id: GatewayRequestId) -> Result<GatewayPacketV2, &'static str> {
        let mut bytes = self.fault.to_packet(id)?.payload().to_vec();
        bytes[0] = 2;
        let r = self.restart;
        if r.reset_reason > 15
            || (r.disposition == RetentionDisposition::Valid) != r.previous.is_some()
            || (r.disposition == RetentionDisposition::Valid && !retention_eligible(r.reset_reason))
        {
            return Err("invalid reset diagnostics");
        }
        bytes.extend([r.reset_reason, r.disposition as u8]);
        if let Some(b) = r.previous {
            b.validate()?;
            if matches!(b.stage, 11 | 12) {
                return Err("UART substage requires schema3");
            }
            bytes.extend([b.stage, b.phase as u8]);
            bytes.extend(b.sequence.to_le_bytes());
            bytes.extend(b.boot.to_le_bytes());
            bytes.extend(b.device_time_us.unwrap_or(u64::MAX).to_le_bytes());
            bytes.extend(b.error_code.to_le_bytes());
            bytes.extend(b.alerts.to_le_bytes());
        } else {
            bytes.extend([0; 30]);
        }
        GatewayPacketV2::new(Kind::FaultReport, id, bytes).map_err(|_| "restart report too large")
    }
    pub fn decode(p: &GatewayPacketV2) -> Result<Self, &'static str> {
        if p.packet_type() != Kind::FaultReport
            || p.request_id().value() == 0
            || p.payload().first() != Some(&2)
            || p.payload().len() < 58
        {
            return Err("not a schema2 fault report");
        }
        let split = p.payload().len() - 32;
        let mut legacy = p.payload()[..split].to_vec();
        legacy[0] = 1;
        let fault = FaultReport::decode(
            &GatewayPacketV2::new(Kind::FaultReport, p.request_id(), legacy)
                .map_err(|_| "invalid base report")?,
        )?;
        let t = &p.payload()[split..];
        let disposition = match t[1] {
            0 => RetentionDisposition::Excluded,
            1 => RetentionDisposition::Missing,
            2 => RetentionDisposition::Invalid,
            3 => RetentionDisposition::Valid,
            _ => return Err("unknown retention disposition"),
        };
        let previous = if disposition == RetentionDisposition::Valid {
            let phase = match t[3] {
                1 => ProgressPhase::Entered,
                2 => ProgressPhase::Completed,
                3 => ProgressPhase::Failed,
                _ => return Err("unknown progress phase"),
            };
            let time = u64::from_le_bytes(t[16..24].try_into().unwrap());
            Some(Breadcrumb {
                stage: t[2],
                phase,
                sequence: u32::from_le_bytes(t[4..8].try_into().unwrap()),
                boot: u64::from_le_bytes(t[8..16].try_into().unwrap()),
                device_time_us: (time != u64::MAX).then_some(time),
                error_code: i32::from_le_bytes(t[24..28].try_into().unwrap()),
                alerts: u32::from_le_bytes(t[28..32].try_into().unwrap()),
            })
        } else {
            if t[2..].iter().any(|b| *b != 0) {
                return Err("noncanonical absent breadcrumb");
            }
            None
        };
        let result = Self {
            fault,
            restart: RestartDiagnostics {
                reset_reason: t[0],
                disposition,
                previous,
            },
        };
        // Keep encoder and decoder validation identical, including unknown
        // reset codes, time sentinels and canonical absence. Never downgrade.
        result.to_packet(p.request_id())?;
        Ok(result)
    }
}
