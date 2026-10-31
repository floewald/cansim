//! Experimental host composition. Owns no opener/recovery/actuator policy.
use cansim_application::{
    ConnectionReservationRegistry, RxSessionV2Limits, RxSessionV2Owner, RxSessionV2Port,
    RxSessionV2Receipt, RxSessionV2Record, RxSessionV2State,
};
use cansim_physical::{
    GatewayRequestId, gateway_fault_payload_v2::FaultReport,
    gateway_packet_v2::GatewayPacketV2Codec, gateway_session_payload_v2::SessionPayloadV2,
};
use cansim_rust_gateway_experiment::diagnostics::FaultCollector;
use std::{
    io::{self, Read, Write},
    time::{Duration, Instant},
};

pub struct CapturePort<P> {
    stream: P,
    unavailable: Option<String>,
    boundary: bool,
}
impl<P> CapturePort<P> {
    pub fn new(stream: P) -> Self {
        Self {
            stream,
            unavailable: None,
            boundary: true,
        }
    }
}
impl<P: Read + Write> RxSessionV2Port for CapturePort<P> {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        if let Some(e) = &self.unavailable {
            return Err(e.clone());
        }
        let packet = GatewayPacketV2Codec::decode_framed(bytes)
            .map_err(|e| format!("invalid capture envelope: {e:?}"))?;
        if !matches!(
            SessionPayloadV2::decode(&packet),
            Ok(SessionPayloadV2::Discover | SessionPayloadV2::Start(_) | SessionPayloadV2::Stop(_))
        ) {
            return Err("diagnostic observer refuses non-capture control".into());
        }
        // A partial write/flush is uncertain. Never replay it or send a query
        // behind it, even if an earlier protocol error appears more interesting.
        let result = write_once(&mut self.stream, bytes);
        if let Err(e) = &result {
            self.unavailable = Some(e.clone());
        }
        result
    }
    fn read(&mut self, out: &mut [u8]) -> Result<usize, String> {
        let limit = out.len().min(256);
        let result = match self.stream.read(&mut out[..limit]) {
            Ok(0) => Err("source closed".to_owned()),
            Ok(n) if n <= limit => {
                self.boundary = out[n - 1] == 0;
                Ok(n)
            }
            Ok(_) => Err("invalid source read length".to_owned()),
            Err(e) if idle(&e) => Ok(0),
            Err(e) => Err(format!("source read: {e}")),
        };
        if let Err(e) = &result {
            self.unavailable = Some(e.clone());
        }
        result
    }
}
fn idle(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
    )
}
fn write_once(port: &mut impl Write, bytes: &[u8]) -> Result<(), String> {
    let n = port
        .write(bytes)
        .map_err(|e| format!("uncertain write: {e}"))?;
    if n != bytes.len() {
        return Err("partial write; no retry/query".into());
    }
    port.flush().map_err(|e| format!("uncertain flush: {e}"))
}

#[derive(Debug)]
pub enum Diagnostic {
    NotNeeded,
    Unavailable(String),
    Report(FaultReport),
    Restart(String),
}
pub struct Observation {
    pub receipt: RxSessionV2Receipt,
    pub diagnostic: Diagnostic,
    pub run_error: Option<String>,
}
impl Observation {
    pub fn passed(&self) -> bool {
        self.run_error.is_none()
            && self.receipt.stop_confirmed
            && self.receipt.first_fault.is_none()
    }
}
fn known_boot(receipt: &RxSessionV2Receipt) -> Option<u64> {
    // Discovery/Ready are original admitted or unadmitted packets. Labels and
    // a later diagnostic report cannot manufacture continuity with this boot.
    receipt.records.iter().find_map(|record| {
        let packet = match record {
            RxSessionV2Record::Unadmitted { packet, .. } => packet,
            RxSessionV2Record::Admission(a) => &a.packet,
            _ => return None,
        };
        match SessionPayloadV2::decode(packet).ok()? {
            SessionPayloadV2::DiscoveryReport(r) => Some(r.boot),
            SessionPayloadV2::Ready(r) => Some(r.proposal.boot),
            _ => None,
        }
    })
}
impl<P: Read + Write> CapturePort<P> {
    fn query(
        &mut self,
        id: GatewayRequestId,
        receipt: &RxSessionV2Receipt,
        schema: u8,
    ) -> Diagnostic {
        if let Some(e) = &self.unavailable {
            return Diagnostic::Unavailable(format!(
                "query inhibited after transport failure: {e}"
            ));
        }
        let mut collector = match if schema == 3 {
            FaultCollector::new_raw_restart(id)
        } else if schema == 2 {
            FaultCollector::new_restart(id)
        } else {
            FaultCollector::new(id)
        } {
            Ok(c) => c,
            Err(e) => return Diagnostic::Unavailable(e.into()),
        };
        let result = (|| {
            write_once(&mut self.stream, &collector.request())?;
            let deadline = Instant::now() + Duration::from_secs(2);
            let mut tail = !self.boundary;
            let mut total = 0usize;
            for _ in 0..256 {
                if Instant::now() >= deadline {
                    break;
                }
                let mut bytes = [0; 256];
                let n = match self.stream.read(&mut bytes) {
                    Ok(0) => return Err("diagnostic stream closed".into()),
                    Ok(n) if n <= bytes.len() => n,
                    Ok(_) => return Err("invalid diagnostic read length".into()),
                    Err(e) if idle(&e) => continue,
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
                    // Do not reset a partially consumed old frame into a new
                    // reply. Its remaining bytes stay in the raw attachment.
                    match bytes[..n].iter().position(|b| *b == 0) {
                        Some(i) => {
                            start = i + 1;
                            tail = false;
                        }
                        None => continue,
                    }
                }
                collector.feed(&bytes[start..n]).map_err(str::to_owned)?;
                if let Some(report) = collector.report() {
                    if known_boot(receipt).is_some_and(|boot| boot != report.boot) {
                        return Err(
                            "diagnostic boot differs from original source; continuity unavailable"
                                .into(),
                        );
                    }
                    return if schema >= 2 {
                        collector
                            .json()
                            .map(Diagnostic::Restart)
                            .map_err(str::to_owned)
                    } else {
                        Ok(Diagnostic::Report(report))
                    };
                }
            }
            Err("diagnostic reply budget exhausted; no retry".into())
        })();
        match result {
            Ok(r) => r,
            Err(e) => Diagnostic::Unavailable(e),
        }
    }
}

/// One reserve/open/capture/failure-query/drop. All protocol decisions remain
/// in the real receive owner. Only this experimental mode suppresses retries.
/// The opener must supply bounded reads (50 ms in the explicit CLI).
/// Explicit R5 selection never falls back to the older fault-report schema.
pub fn observe_selected<P: Read + Write, C: FnMut() -> u64 + Clone>(
    registry: &ConnectionReservationRegistry,
    open: impl FnOnce() -> Result<P, String>,
    mut clock: C,
    nonce: [u8; 16],
    seconds: u64,
    query_id: GatewayRequestId,
    schema: u8,
) -> Result<Observation, String> {
    if !(1..=10).contains(&seconds) || query_id.value() <= 100 || !(1..=3).contains(&schema) {
        return Err("observer requires1..10 seconds and diagnostic ID>100".into());
    }
    let mut owner = RxSessionV2Owner::open_guarded_observer(
        registry,
        nonce,
        500000,
        RxSessionV2Limits::default(),
        || open().map(CapturePort::new),
        clock.clone(),
    )?
    .single_attempt();
    let origin = clock();
    let mut ready_at = None;
    let mut run_error = None;
    for poll in 0..20000 {
        owner.poll();
        if matches!(
            owner.state(),
            RxSessionV2State::Stopped | RxSessionV2State::Failed
        ) {
            break;
        }
        let now = clock();
        let elapsed = now.checked_sub(origin);
        if elapsed.is_none_or(|t| t >= (seconds + 6) * 1_000_000) || poll == 19999 {
            run_error =
                Some("observer overall clock/poll budget exhausted; boundary unconfirmed".into());
            break;
        }
        if owner.state() == RxSessionV2State::Capturing {
            let ready = *ready_at.get_or_insert(now);
            if now.saturating_sub(ready) >= seconds * 1_000_000 {
                owner.request_stop();
            }
        }
    }
    let (receipt, diagnostic) = owner.close_with_diagnostics(|port, receipt| {
        if run_error.is_none() && receipt.stop_confirmed && receipt.first_fault.is_none() {
            Diagnostic::NotNeeded
        } else {
            port.query(query_id, receipt, schema)
        }
    });
    Ok(Observation {
        receipt,
        diagnostic,
        run_error,
    })
}
