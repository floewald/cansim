//! Optional diagnostic grammar. See docs/architecture/gateway-first-fault-v2.md.
use crate::{
    GatewayRequestId,
    gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Type as Kind},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FaultReason {
    CanAlert = 1,
    Sdk = 2,
    InvalidFrame = 3,
    Runtime = 4,
    Clock = 5,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FaultStage {
    Alerts = 20,
    UartRead = 10,
    CanReceive = 30,
    UartWrite = 40,
    Dispatch = 70,
    Clock = 80,
}

/// Post-detection SDK sample, NOT counters sampled at the electrical event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanStatus {
    pub state: u8,
    pub tx_errors: u32,
    pub rx_errors: u32,
    pub rx_missed: u32,
    pub rx_overruns: u32,
    pub bus_errors: u32,
    pub arbitration_lost: u32,
    pub rx_queued: u32,
    pub tx_queued: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FirstFault {
    pub reason: FaultReason,
    pub stage: FaultStage,
    /// Same boot's first-fault handler software clock, not wire/event time.
    /// None if unavailable or Clock caused the failure, even after a later read.
    pub device_time_us: Option<u64>,
    /// SDK result only for Sdk; other reasons use documented runtime codes.
    pub error_code: i32,
    /// Exactly the consumed triggering snapshot; None for non-alert failures.
    pub alerts: Option<u32>,
    /// Err retains the status-query SDK result; it never fabricates zero counters.
    pub status: Result<CanStatus, i32>,
}
#[derive(Default)]
pub struct FirstFaultLatch(Option<FirstFault>);
impl FirstFaultLatch {
    pub fn record(&mut self, fault: FirstFault) {
        self.0.get_or_insert(fault);
    }
    pub fn get(&self) -> Option<FirstFault> {
        self.0
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultReport {
    pub boot: u64,
    pub configuration: u64,
    pub capture_epoch: u64,
    /// None means no fault has been retained, never a proof of readiness.
    pub first: Option<FirstFault>,
}
type Error = &'static str;
pub fn fault_request(id: GatewayRequestId) -> Result<GatewayPacketV2, Error> {
    packet(Kind::FaultQuery, id, vec![1])
}
pub fn decode_fault_request(p: &GatewayPacketV2) -> Result<(), Error> {
    if p.packet_type() != Kind::FaultQuery || p.request_id().value() == 0 || p.payload() != [1] {
        return Err("invalid first-fault query");
    }
    Ok(())
}
fn packet(kind: Kind, id: GatewayRequestId, bytes: Vec<u8>) -> Result<GatewayPacketV2, Error> {
    if id.value() == 0 {
        return Err("zero diagnostic request ID");
    }
    GatewayPacketV2::new(kind, id, bytes).map_err(|_| "diagnostic payload too large")
}
impl FaultReport {
    pub fn to_packet(&self, id: GatewayRequestId) -> Result<GatewayPacketV2, Error> {
        let mut b = vec![1];
        for n in [self.boot, self.configuration, self.capture_epoch] {
            b.extend(n.to_le_bytes());
        }
        b.push(u8::from(self.first.is_some()));
        if let Some(f) = self.first {
            b.extend([f.reason as u8, f.stage as u8]);
            b.push(u8::from(f.device_time_us.is_some()));
            if let Some(n) = f.device_time_us {
                b.extend(n.to_le_bytes());
            }
            b.extend(f.error_code.to_le_bytes());
            b.push(u8::from(f.alerts.is_some()));
            if let Some(n) = f.alerts {
                b.extend(n.to_le_bytes());
            }
            match f.status {
                Ok(s) => {
                    if s.state > 3 {
                        return Err("invalid CAN controller state");
                    }
                    b.extend([1, s.state]);
                    for n in [
                        s.tx_errors,
                        s.rx_errors,
                        s.rx_missed,
                        s.rx_overruns,
                        s.bus_errors,
                        s.arbitration_lost,
                        s.rx_queued,
                        s.tx_queued,
                    ] {
                        b.extend(n.to_le_bytes());
                    }
                }
                Err(code) => {
                    if code == 0 {
                        return Err("zero status-query error");
                    }
                    b.push(0);
                    b.extend(code.to_le_bytes());
                }
            }
        }
        packet(Kind::FaultReport, id, b)
    }
    pub fn decode(p: &GatewayPacketV2) -> Result<Self, Error> {
        if p.packet_type() != Kind::FaultReport || p.request_id().value() == 0 {
            return Err("not a fault report");
        }
        let mut r = Reader(p.payload());
        if r.byte()? != 1 {
            return Err("unsupported fault schema");
        }
        let (boot, configuration, capture_epoch) = (r.u64()?, r.u64()?, r.u64()?);
        let first = if r.flag()? {
            let reason = match r.byte()? {
                1 => FaultReason::CanAlert,
                2 => FaultReason::Sdk,
                3 => FaultReason::InvalidFrame,
                4 => FaultReason::Runtime,
                5 => FaultReason::Clock,
                _ => return Err("unknown fault reason"),
            };
            let stage = match r.byte()? {
                10 => FaultStage::UartRead,
                20 => FaultStage::Alerts,
                30 => FaultStage::CanReceive,
                40 => FaultStage::UartWrite,
                70 => FaultStage::Dispatch,
                80 => FaultStage::Clock,
                _ => return Err("unknown fault stage"),
            };
            let device_time_us = if r.flag()? { Some(r.u64()?) } else { None };
            let error_code = r.i32()?;
            let alerts = if r.flag()? { Some(r.u32()?) } else { None };
            let status = if r.flag()? {
                let state = r.byte()?;
                if state > 3 {
                    return Err("invalid CAN controller state");
                }
                Ok(CanStatus {
                    state,
                    tx_errors: r.u32()?,
                    rx_errors: r.u32()?,
                    rx_missed: r.u32()?,
                    rx_overruns: r.u32()?,
                    bus_errors: r.u32()?,
                    arbitration_lost: r.u32()?,
                    rx_queued: r.u32()?,
                    tx_queued: r.u32()?,
                })
            } else {
                let code = r.i32()?;
                if code == 0 {
                    return Err("zero status-query error");
                }
                Err(code)
            };
            Some(FirstFault {
                reason,
                stage,
                device_time_us,
                error_code,
                alerts,
                status,
            })
        } else {
            None
        };
        if !r.0.is_empty() {
            return Err("trailing diagnostic bytes");
        }
        Ok(Self {
            boot,
            configuration,
            capture_epoch,
            first,
        })
    }
}
struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let v = self
            .0
            .get(..N)
            .ok_or("short fault report")?
            .try_into()
            .unwrap();
        self.0 = &self.0[N..];
        Ok(v)
    }
    fn byte(&mut self) -> Result<u8, Error> {
        Ok(self.take::<1>()?[0])
    }
    fn flag(&mut self) -> Result<bool, Error> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("invalid optional-value tag"),
        }
    }
    fn u32(&mut self) -> Result<u32, Error> {
        Ok(u32::from_le_bytes(self.take()?))
    }
    fn i32(&mut self) -> Result<i32, Error> {
        Ok(i32::from_le_bytes(self.take()?))
    }
    fn u64(&mut self) -> Result<u64, Error> {
        Ok(u64::from_le_bytes(self.take()?))
    }
}
