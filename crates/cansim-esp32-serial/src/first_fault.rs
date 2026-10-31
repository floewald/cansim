//! Explicit Rust-profile diagnostics. No opener, control policy or Drop I/O.
use cansim_application::{RxSessionV2Receipt, RxSessionV2State};
use cansim_physical::{
    GatewayRequestId,
    gateway_fault_payload_v2::{FaultReport, fault_request},
    gateway_packet_v2::{GatewayPacketV2Codec, GatewayPacketV2StreamDecoder, GatewayPacketV2Type},
    gateway_restart_payload_v2::{RestartDiagnostics, RestartReport, restart_request},
    gateway_session_payload_v2::SessionPayloadV2,
};
use std::{
    io::{self, Read, Write},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
pub struct FirstFaultSnapshot {
    pub request_id: u32,
    pub status: &'static str,
    pub report: Option<FaultReport>,
    pub restart: Option<RestartDiagnostics>,
    pub error: Option<String>,
}
/// Small passive typed result; copying it neither drives serial nor grants TX.
#[derive(Clone, Debug)]
pub struct FirstFaultCapture(Arc<Mutex<FirstFaultSnapshot>>, bool);
impl FirstFaultCapture {
    pub fn new(id: GatewayRequestId) -> Result<Self, String> {
        if id.value() <= 100 {
            return Err("diagnostic ID must be >100".into());
        }
        Ok(Self(
            Arc::new(Mutex::new(FirstFaultSnapshot {
                request_id: id.value(),
                status: "notRequested",
                report: None,
                restart: None,
                error: None,
            })),
            false,
        ))
    }
    /// Explicit R5 schema selection, never inferred or downgraded to schema1.
    pub fn with_restart(mut self) -> Self {
        self.1 = true;
        self
    }
    pub fn snapshot(&self) -> FirstFaultSnapshot {
        self.0
            .lock()
            .map(|s| s.clone())
            .unwrap_or(FirstFaultSnapshot {
                request_id: 0,
                status: "unavailable",
                report: None,
                restart: None,
                error: Some("diagnostic result unavailable".into()),
            })
    }
    fn complete(&self, result: Result<(FaultReport, Option<RestartDiagnostics>), String>) {
        if let Ok(mut state) = self.0.lock() {
            match result {
                Ok((report, restart)) => {
                    state.status = "report";
                    state.report = Some(report);
                    state.restart = restart;
                }
                Err(e) => {
                    state.status = "unavailable";
                    state.error = Some(e.chars().take(256).collect())
                }
            }
        }
    }
}
pub(crate) struct FirstFaultProbe {
    result: FirstFaultCapture,
    decoder: GatewayPacketV2StreamDecoder,
    boot: Option<u64>,
    boundary: bool,
    inhibited: Option<String>,
}
impl FirstFaultProbe {
    pub(crate) fn new(result: FirstFaultCapture) -> Self {
        Self {
            result,
            decoder: GatewayPacketV2StreamDecoder::new(),
            boot: None,
            boundary: true,
            inhibited: None,
        }
    }
    pub(crate) fn inhibit(&mut self, why: &str) {
        self.inhibited
            .get_or_insert_with(|| why.chars().take(256).collect());
    }
    pub(crate) fn observe(&mut self, bytes: &[u8]) {
        if let Some(b) = bytes.last() {
            self.boundary = *b == 0
        }
        for p in self.decoder.push(bytes).into_iter().flatten() {
            let boot = match SessionPayloadV2::decode(&p) {
                Ok(SessionPayloadV2::DiscoveryReport(r)) => Some(r.boot),
                Ok(SessionPayloadV2::Ready(r)) => Some(r.proposal.boot),
                _ => None,
            };
            if let Some(boot) = boot {
                if self.boot.is_some_and(|old| old != boot) {
                    self.inhibit("conflicting original boot identity")
                } else {
                    self.boot = Some(boot)
                }
            }
        }
    }
    pub(crate) fn inspect(mut self, port: &mut (impl Read + Write), original: &RxSessionV2Receipt) {
        if original.state != RxSessionV2State::Failed && original.first_fault.is_none() {
            return;
        }
        if let Some(error) = self.inhibited.take() {
            self.result
                .complete(Err(format!("query inhibited: {error}")));
            return;
        }
        let result = self.exchange(port);
        self.result.complete(result);
    }
    fn exchange(
        &self,
        port: &mut (impl Read + Write),
    ) -> Result<(FaultReport, Option<RestartDiagnostics>), String> {
        let id = GatewayRequestId::new(self.result.snapshot().request_id);
        let request = GatewayPacketV2Codec::encode(
            &(if self.result.1 {
                restart_request(id)
            } else {
                fault_request(id)
            })
            .map_err(str::to_owned)?,
        );
        let n = port
            .write(&request)
            .map_err(|e| format!("uncertain diagnostic write: {e}"))?;
        if n != request.len() {
            return Err("partial diagnostic write; no retry".into());
        }
        port.flush()
            .map_err(|e| format!("uncertain diagnostic flush: {e}"))?;
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut decoder = GatewayPacketV2StreamDecoder::new();
        let mut tail = !self.boundary;
        let mut total = 0usize;
        for _ in 0..256 {
            if Instant::now() >= deadline {
                break;
            }
            let mut bytes = [0; 256];
            let n = match port.read(&mut bytes) {
                Ok(0) => return Err("diagnostic stream closed".into()),
                Ok(n) if n <= bytes.len() => n,
                Ok(_) => return Err("invalid diagnostic read length".into()),
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::TimedOut
                            | io::ErrorKind::WouldBlock
                            | io::ErrorKind::Interrupted
                    ) =>
                {
                    continue;
                }
                Err(e) => return Err(format!("diagnostic read: {e}")),
            };
            if Instant::now() >= deadline {
                return Err("late diagnostic reply".into());
            }
            total += n;
            if total > 8192 {
                return Err("diagnostic byte limit".into());
            }
            let mut start = 0;
            if tail {
                match bytes[..n].iter().position(|b| *b == 0) {
                    Some(i) => {
                        start = i + 1;
                        tail = false
                    }
                    None => continue,
                }
            }
            let mut found = None;
            for p in decoder.push(&bytes[start..n]) {
                let p = p.map_err(|_| "invalid diagnostic envelope")?;
                if p.packet_type() != GatewayPacketV2Type::FaultReport {
                    continue;
                }
                if p.request_id() != id {
                    return Err("uncorrelated fault report".into());
                }
                let (report, restart) = if self.result.1 {
                    let r = RestartReport::decode(&p).map_err(str::to_owned)?;
                    (r.fault, Some(r.restart))
                } else {
                    (FaultReport::decode(&p).map_err(str::to_owned)?, None)
                };
                if self.boot.is_some_and(|boot| boot != report.boot) {
                    return Err("diagnostic boot differs from original source".into());
                }
                if found.is_some_and(|old| old != (report, restart)) {
                    return Err("conflicting fault report".into());
                }
                found = Some((report, restart));
            }
            if let Some(report) = found {
                return Ok(report);
            }
        }
        Err("diagnostic reply budget exhausted; no retry".into())
    }
}
