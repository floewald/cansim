//! Platform cause context and passive host collection. Neither owns CAN/serial.
use crate::{Fault, Guarded};
use cansim_physical::gateway_raw_restart_v3::{RawRestartReport, raw_restart_request};
use cansim_physical::gateway_restart_payload_v2::*;
use cansim_physical::{GatewayRequestId, gateway_fault_payload_v2::*, gateway_packet_v2::*};

/// Internal diagnostic disposition, not an ESP-IDF status-query error.
pub const STATUS_NOT_SAMPLED: i32 = -1402;

#[derive(Debug, Clone, Copy)]
pub struct PlatformFailure {
    pub reason: FaultReason,
    pub stage: FaultStage,
    pub code: i32,
    pub alerts: Option<u32>,
}
impl PlatformFailure {
    /// Preserve the first context without entering a possibly stuck CAN driver.
    pub fn record_without_status(self, runtime: &mut Guarded, time: Option<u64>) {
        runtime.record_first_fault(self.snapshot(time, Err(STATUS_NOT_SAMPLED)));
    }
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
    raw_mode: bool,
    raw: Option<(u8, u8)>,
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
            raw_mode: false,
            raw: None,
        })
    }
    pub fn new_restart(id: GatewayRequestId) -> Result<Self, &'static str> {
        let mut result = Self::new(id)?;
        result.restart_mode = true;
        Ok(result)
    }
    pub fn new_raw_restart(id: GatewayRequestId) -> Result<Self, &'static str> {
        let mut result = Self::new_restart(id)?;
        result.raw_mode = true;
        Ok(result)
    }
    pub fn request(&self) -> Vec<u8> {
        GatewayPacketV2Codec::encode(
            &(if self.raw_mode {
                raw_restart_request(self.id)
            } else if self.restart_mode {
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
                let (report, restart, raw) = if self.raw_mode {
                    let r = RawRestartReport::decode(&p)?;
                    (
                        r.restart.fault,
                        Some(r.restart.restart),
                        Some((r.cpu0_raw, r.cpu1_raw)),
                    )
                } else if self.restart_mode {
                    let r = RestartReport::decode(&p)?;
                    (r.fault, Some(r.restart), None)
                } else {
                    (FaultReport::decode(&p)?, None, None)
                };
                if self
                    .report
                    .is_some_and(|old| old != report || self.restart != restart || self.raw != raw)
                {
                    return Err("conflicting fault report");
                }
                self.report = Some(report);
                self.restart = restart;
                self.raw = raw;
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
        let json = format!(
            "{},\"restart\":{{\"reset_reason\":{},\"retention\":\"{:?}\",\"previous\":{},\"provenance\":\"current reset reason only; retained record may predate an uninstrumented cold or brownout reset\"}}}}\n",
            base.strip_suffix("}\n").unwrap(),
            r.reset_reason,
            r.disposition,
            previous
        );
        if let Some((cpu0, cpu1)) = self.raw {
            Ok(format!(
                "{},\"raw_reset\":{{\"cpu0\":{},\"cpu1\":{},\"unavailable_sentinel\":255}}}}\n",
                json.strip_suffix("}\n").unwrap(),
                cpu0,
                cpu1
            ))
        } else {
            Ok(json)
        }
    }
}

/// Stable numeric/null JSON for humans and automation. u64 clocks/identities
/// use decimal strings to avoid JavaScript precision loss. No free-form input.
pub fn report_json(report: FaultReport, id: GatewayRequestId) -> String {
    let first = match report.first {
        None => "null".to_owned(),
        Some(f) => {
            let status = match f.status {
                Err(STATUS_NOT_SAMPLED) => format!(
                    "{{\"available\":false,\"sdk_code\":{STATUS_NOT_SAMPLED},\"disposition\":\"not_sampled_or_sdk_error_check_image\"}}"
                ),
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
