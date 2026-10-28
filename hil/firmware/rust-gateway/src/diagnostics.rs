//! Platform cause context and passive host collection. Neither owns CAN/serial.
use crate::Fault;
use cansim_physical::gateway_restart_payload_v2::*;
use cansim_physical::{GatewayRequestId, gateway_fault_payload_v2::*, gateway_packet_v2::*};

#[derive(Debug, Clone, Copy)]
pub struct PlatformFailure {
    pub reason: FaultReason,
    pub stage: FaultStage,
    pub code: i32,
    pub alerts: Option<u32>,
}
impl PlatformFailure {
    pub fn sdk(stage: FaultStage, code: i32) -> Self {
        Self {
            reason: FaultReason::Sdk,
            stage,
            code,
            alerts: None,
        }
    }
    pub fn runtime(stage: FaultStage, fault: Fault) -> Self {
        Self {
            reason: if fault == Fault::Clock {
                FaultReason::Clock
            } else {
                FaultReason::Runtime
            },
            stage,
            code: -1100 - fault as i32,
            alerts: None,
        }
    }
    pub fn snapshot(
        self,
        device_time_us: Option<u64>,
        status: Result<CanStatus, i32>,
    ) -> FirstFault {
        FirstFault {
            reason: self.reason,
            stage: self.stage,
            error_code: self.code,
            alerts: self.alerts,
            device_time_us: if self.reason == FaultReason::Clock {
                None
            } else {
                device_time_us
            },
            status,
        }
    }
}

/// One request, one bounded correlated historical reply. Original raw bytes
/// belong in the existing I/O attachment, independently of this projection.
pub struct FaultCollector {
    id: GatewayRequestId,
    decoder: GatewayPacketV2StreamDecoder,
    report: Option<FaultReport>,
    bytes: usize,
    failed: bool,
    restart_mode: bool,
    restart: Option<RestartDiagnostics>,
}
impl FaultCollector {
    pub fn new(id: GatewayRequestId) -> Result<Self, &'static str> {
        fault_request(id)?;
        Ok(Self {
            id,
            decoder: GatewayPacketV2StreamDecoder::new(),
            report: None,
            bytes: 0,
            failed: false,
            restart_mode: false,
            restart: None,
        })
    }
    pub fn new_restart(id: GatewayRequestId) -> Result<Self, &'static str> {
        let mut result = Self::new(id)?;
        result.restart_mode = true;
        Ok(result)
    }
    pub fn request(&self) -> Vec<u8> {
        GatewayPacketV2Codec::encode(
            &(if self.restart_mode {
                restart_request(self.id)
            } else {
                fault_request(self.id)
            })
            .unwrap(),
        )
    }
    pub fn request_id(&self) -> GatewayRequestId {
        self.id
    }
    pub fn feed(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        if self.failed {
            return Err("diagnostic collector already failed");
        }
        let result = self.accept(bytes);
        if result.is_err() {
            self.failed = true;
        }
        result
    }
    fn accept(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        self.bytes = self.bytes.checked_add(bytes.len()).ok_or("byte limit")?;
        if self.bytes > 8192 {
            return Err("diagnostic byte limit");
        }
        // Byte-at-a-time keeps decoder output allocation bounded even for a
        // malicious caller supplying an oversized batch of delimiters.
        for byte in bytes {
            for p in self.decoder.push(&[*byte]) {
                let p = p.map_err(|_| "invalid diagnostic envelope")?;
                if p.packet_type() != GatewayPacketV2Type::FaultReport {
                    continue;
                }
                if p.request_id() != self.id {
                    return Err("uncorrelated fault report");
                }
                let (report, restart) = if self.restart_mode {
                    let r = RestartReport::decode(&p)?;
                    (r.fault, Some(r.restart))
                } else {
                    (FaultReport::decode(&p)?, None)
                };
                if self
                    .report
                    .is_some_and(|old| old != report || self.restart != restart)
                {
                    return Err("conflicting fault report");
                }
                self.report = Some(report);
                self.restart = restart;
            }
        }
        Ok(())
    }
    pub fn report(&self) -> Option<FaultReport> {
        if self.failed { None } else { self.report }
    }
    pub fn restart(&self) -> Option<RestartDiagnostics> {
        if self.failed { None } else { self.restart }
    }
    pub fn json(&self) -> Result<String, &'static str> {
        let base = report_json(self.report().ok_or("missing diagnostic report")?, self.id);
        let Some(r) = self.restart() else {
            return Ok(base);
        };
        let previous=r.previous.map_or("null".into(),|b|format!("{{\"boot\":\"{}\",\"sequence\":{},\"stage\":{},\"phase\":\"{:?}\",\"device_time_us\":{},\"error_code\":{},\"alerts\":{}}}",b.boot,b.sequence,b.stage,b.phase,b.device_time_us.map_or("null".into(),|t|format!("\"{t}\"")),b.error_code,b.alerts));
        Ok(format!(
            "{},\"restart\":{{\"reset_reason\":{},\"retention\":\"{:?}\",\"previous\":{},\"provenance\":\"current reset reason only; retained record may predate an uninstrumented cold or brownout reset\"}}}}\n",
            base.strip_suffix("}\n").unwrap(),
            r.reset_reason,
            r.disposition,
            previous
        ))
    }
}

/// Stable numeric/null JSON for humans and automation. u64 clocks/identities
/// use decimal strings to avoid JavaScript precision loss. No free-form input.
pub fn report_json(report: FaultReport, id: GatewayRequestId) -> String {
    let first = match report.first {
        None => "null".to_owned(),
        Some(f) => {
            let status = match f.status {
                Err(code) => format!("{{\"available\":false,\"sdk_code\":{code}}}"),
                Ok(s) => format!(
                    "{{\"available\":true,\"provenance\":\"post-detection SDK sample\",\"state\":{},\"tx_errors\":{},\"rx_errors\":{},\"rx_missed\":{},\"rx_overruns\":{},\"bus_errors\":{},\"arbitration_lost\":{},\"rx_queued\":{},\"tx_queued\":{}}}",
                    s.state,
                    s.tx_errors,
                    s.rx_errors,
                    s.rx_missed,
                    s.rx_overruns,
                    s.bus_errors,
                    s.arbitration_lost,
                    s.rx_queued,
                    s.tx_queued
                ),
            };
            let time = f
                .device_time_us
                .map_or("null".to_owned(), |n| format!("\"{n}\""));
            let alerts = f.alerts.map_or("null".to_owned(), |n| n.to_string());
            format!(
                "{{\"reason\":\"{:?}\",\"stage\":\"{:?}\",\"device_time_us\":{time},\"error_code\":{},\"alerts\":{alerts},\"can_status\":{status}}}",
                f.reason, f.stage, f.error_code
            )
        }
    };
    format!(
        "{{\"schema\":\"cansim-first-fault-v1\",\"request_id\":{},\"historical_only\":true,\"time_provenance\":\"first-fault handler device software clock; not wire/event time\",\"boot\":\"{}\",\"configuration\":\"{}\",\"capture_epoch\":\"{}\",\"first_fault\":{first}}}\n",
        id.value(),
        report.boot,
        report.configuration,
        report.capture_epoch
    )
}
