//! Optional diagnostic tool: offline decode by default; one explicit hardware
//! query only with current bench permission. Never Start/Arm/Move/Stop/reset.
use cansim_esp32_serial::{CaptureLimits, DiagnosticCapture, DiagnosticSerial};
use cansim_physical::GatewayRequestId;
use cansim_rust_gateway_experiment::diagnostics::FaultCollector;
use std::{
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    path::Path,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const USAGE: &str = "fault-diagnostics --decode SERIAL_DIAG --id N --out NEW_JSON [--restart|--raw-restart]\n  or: --query ENDPOINT --isolated-bench --servo-power-off --out NEW_DIRECTORY [--restart|--raw-restart]\n--restart selects schema 2; --raw-restart selects schema 3; default schema 1. No retry, CAN command or reset.\nOpening USB serial can itself affect reset lines. Requires separately approved bench preflight. A missing report is NOT healthy.";
#[derive(Debug, PartialEq)]
enum Mode {
    Decode { path: String, id: u32, out: String },
    Query { port: String, out: String },
    Restart(Box<Mode>),
    RawRestart(Box<Mode>),
}
fn options(args: &[String]) -> Result<Mode, String> {
    if args.last().is_some_and(|a| a == "--raw-restart") {
        let inner = options(&args[..args.len() - 1])?;
        return if matches!(inner, Mode::Restart(_) | Mode::RawRestart(_)) {
            Err("duplicate schema selection".into())
        } else {
            Ok(Mode::RawRestart(Box::new(inner)))
        };
    }
    if args.last().is_some_and(|a| a == "--restart") {
        let inner = options(&args[..args.len() - 1])?;
        return if matches!(inner, Mode::Restart(_) | Mode::RawRestart(_)) {
            Err("duplicate restart selection".into())
        } else {
            Ok(Mode::Restart(Box::new(inner)))
        };
    }
    match args {
        [a, path, b, id, c, out] if a == "--decode" && b == "--id" && c == "--out" => {
            let id: u32 = id.parse().map_err(|_| "invalid request ID")?;
            if id == 0 {
                return Err("zero request ID".into());
            }
            Ok(Mode::Decode {
                path: path.clone(),
                id,
                out: out.clone(),
            })
        }
        [a, port, b, c, d, out]
            if a == "--query"
                && b == "--isolated-bench"
                && c == "--servo-power-off"
                && d == "--out" =>
        {
            if port.is_empty()
                || port.len() > 256
                || port.trim() != port
                || port.chars().any(char::is_control)
            {
                return Err("invalid explicit endpoint".into());
            }
            Ok(Mode::Query {
                port: port.clone(),
                out: out.clone(),
            })
        }
        _ => Err(USAGE.into()),
    }
}
fn new_file(path: &Path) -> io::Result<std::fs::File> {
    let mut o = OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(path)
}
fn save_json(path: &Path, collector: &FaultCollector) -> Result<(), String> {
    let json = collector.json()?;
    let mut f = new_file(path).map_err(|e| e.to_string())?;
    f.write_all(json.as_bytes())
        .and_then(|()| f.sync_all())
        .map_err(|e| e.to_string())
}
fn decode(path: &Path, id: u32, out: &Path) -> Result<(), String> {
    decode_selected(path, id, out, false)
}
fn decode_selected(path: &Path, id: u32, out: &Path, restart: bool) -> Result<(), String> {
    decode_schema(path, id, out, if restart { 2 } else { 1 })
}
fn decode_schema(path: &Path, id: u32, out: &Path, schema: u8) -> Result<(), String> {
    let mut text = String::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(131073)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if text.len() > 131072 || !text.starts_with("cansim-serial-diagnostic-v1\n") {
        return Err("invalid or oversized diagnostic file".into());
    }
    let mut collector = if schema == 3 {
        FaultCollector::new_raw_restart(GatewayRequestId::new(id))?
    } else if schema == 2 {
        FaultCollector::new_restart(GatewayRequestId::new(id))?
    } else {
        FaultCollector::new(GatewayRequestId::new(id))?
    };
    for line in text.lines().skip(4) {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.len() != 6 {
            return Err("invalid diagnostic row".into());
        }
        if fields[3] != "read" {
            continue;
        }
        let Some(n) = fields[4].strip_prefix("ok:") else {
            continue;
        };
        let n: usize = n.parse().map_err(|_| "invalid read count")?;
        if n == 0 {
            continue;
        }
        if n > 256 || fields[5].len() != n * 2 || !fields[5].is_ascii() {
            return Err("invalid bounded read bytes".into());
        }
        let bytes = (0..n)
            .map(|i| {
                u8::from_str_radix(&fields[5][i * 2..i * 2 + 2], 16).map_err(|_| "invalid hex")
            })
            .collect::<Result<Vec<_>, _>>()?;
        collector.feed(&bytes)?;
    }
    save_json(out, &collector)
}
fn exchange(port: &mut (impl Read + Write), collector: &mut FaultCollector) -> Result<(), String> {
    let bytes = collector.request();
    // Single local acceptance, not write_all: an uncertain/partial write ends
    // this attempt and cannot be replayed until a preferred result appears.
    let n = port.write(&bytes).map_err(|e| e.to_string())?;
    if n != bytes.len() {
        return Err("partial diagnostic query write; no retry".into());
    }
    port.flush().map_err(|e| e.to_string())?;
    let deadline = Instant::now() + Duration::from_secs(2);
    for _ in 0..256 {
        if Instant::now() >= deadline {
            break;
        }
        let mut bytes = [0; 256];
        match port.read(&mut bytes) {
            Ok(0) => return Err("diagnostic stream closed".into()),
            Ok(n) => collector.feed(&bytes[..n])?,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::TimedOut
                        | io::ErrorKind::WouldBlock
                        | io::ErrorKind::Interrupted
                ) => {}
            Err(e) => return Err(e.to_string()),
        }
        if collector.report().is_some() {
            return Ok(());
        }
    }
    Err("first-fault reply deadline; no retry; no health conclusion".into())
}
fn query(port: &str, out: &Path, schema: u8) -> Result<(), String> {
    // Preflight create-new files BEFORE opening the selected endpoint.
    fs::create_dir(out).map_err(|e| e.to_string())?;
    let mut raw = new_file(&out.join("serial.diag")).map_err(|e| e.to_string())?;
    let mut result_file = new_file(&out.join("query-result.json")).map_err(|e| e.to_string())?;
    let mut report_file = new_file(&out.join("first-fault.json")).map_err(|e| e.to_string())?;
    let id = (SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos() as u32)
        .max(1);
    let mut collector = if schema == 3 {
        FaultCollector::new_raw_restart(GatewayRequestId::new(id))?
    } else if schema == 2 {
        FaultCollector::new_restart(GatewayRequestId::new(id))?
    } else {
        FaultCollector::new(GatewayRequestId::new(id))?
    };
    let capture = DiagnosticCapture::new(CaptureLimits::new(1024, 16384, 5_000_000)?);
    let result = (|| {
        let port = serialport::new(port, 115200)
            .timeout(Duration::from_millis(50))
            .open()
            .map_err(|e| e.to_string())?;
        let mut observed = DiagnosticSerial::new(port, capture.clone());
        exchange(&mut observed, &mut collector)
        // Port drops here before exporting raw evidence or writing JSON.
    })();
    capture
        .snapshot()?
        .write_text(&mut raw)
        .and_then(|()| raw.sync_all())
        .map_err(|e| e.to_string())?;
    let result_json = serde_json::json!({"schema":"cansim-fault-query-v1","request_id":id,"ok":result.is_ok(),"error":result.as_ref().err(),"no_can_command":true});
    writeln!(result_file, "{result_json}")
        .and_then(|()| result_file.sync_all())
        .map_err(|e| e.to_string())?;
    result?;
    report_file
        .write_all(collector.json()?.as_bytes())
        .and_then(|()| report_file.sync_all())
        .map_err(|e| e.to_string())
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = options(&args).and_then(|mode| {
        let (mode, schema) = match mode {
            Mode::Restart(inner) => (*inner, 2),
            Mode::RawRestart(inner) => (*inner, 3),
            other => (other, 1),
        };
        match mode {
            Mode::Decode { path, id, out } if schema == 1 => {
                decode(Path::new(&path), id, Path::new(&out))
            }
            Mode::Decode { path, id, out } => {
                decode_schema(Path::new(&path), id, Path::new(&out), schema)
            }
            Mode::Query { port, out } => query(&port, Path::new(&out), schema),
            Mode::Restart(_) | Mode::RawRestart(_) => Err("nested schema selection".into()),
        }
    });
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use cansim_physical::{gateway_fault_payload_v2::*, gateway_packet_v2::*};
    use cansim_rust_gateway_experiment::Guarded;
    use std::collections::VecDeque;
    #[test]
    fn schema3_actual_firmware_to_collector_preserves_raw_reasons_and_rejects_downgrade() {
        use cansim_physical::gateway_restart_payload_v2::{
            RestartDiagnostics, RestartReport, RetentionDisposition,
        };
        let mut runtime = Guarded::new(8, 1);
        runtime.set_restart_diagnostics(RestartDiagnostics {
            reset_reason: 7,
            disposition: RetentionDisposition::Missing,
            previous: None,
        });
        runtime.set_raw_reset_reasons(16, 9);
        let mut stream = Peer {
            runtime,
            bytes: VecDeque::new(),
            writes: 0,
        };
        let mut collector = FaultCollector::new_raw_restart(GatewayRequestId::new(77)).unwrap();
        exchange(&mut stream, &mut collector).unwrap();
        let value: serde_json::Value = serde_json::from_str(&collector.json().unwrap()).unwrap();
        assert_eq!(value["raw_reset"]["cpu0"], 16);
        assert_eq!(value["raw_reset"]["cpu1"], 9);
        assert_eq!(value["restart"]["reset_reason"], 7);
        let old = RestartReport {
            fault: FaultReport {
                boot: 8,
                configuration: 1,
                capture_epoch: 0,
                first: None,
            },
            restart: RestartDiagnostics {
                reset_reason: 7,
                disposition: RetentionDisposition::Missing,
                previous: None,
            },
        };
        let mut strict = FaultCollector::new_raw_restart(GatewayRequestId::new(77)).unwrap();
        assert!(
            strict
                .feed(&GatewayPacketV2Codec::encode(
                    &old.to_packet(GatewayRequestId::new(77)).unwrap()
                ))
                .is_err()
        );
    }
    #[test]
    fn raw_restart_selection_is_explicit_and_conflicting_schemas_are_refused() {
        let args = [
            "--decode",
            "/tmp/raw",
            "--id",
            "77",
            "--out",
            "/tmp/report",
            "--raw-restart",
        ]
        .map(str::to_owned);
        assert!(matches!(options(&args), Ok(Mode::RawRestart(_))));
        let mut duplicate = args.to_vec();
        duplicate.push("--restart".into());
        assert!(options(&duplicate).is_err());
    }
    struct Peer {
        runtime: Guarded,
        bytes: VecDeque<u8>,
        writes: usize,
    }
    impl Write for Peer {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            let packet = GatewayPacketV2Codec::decode_framed(b).unwrap();
            assert!(
                decode_fault_request(&packet).is_ok()
                    || cansim_physical::gateway_restart_payload_v2::decode_restart_request(&packet)
                        .is_ok()
                    || cansim_physical::gateway_raw_restart_v3::decode_raw_restart_request(&packet)
                        .is_ok()
            );
            self.writes += 1;
            for byte in b {
                self.runtime.receive_byte(*byte, 20).unwrap();
            }
            let reply = self.runtime.output().unwrap();
            self.runtime.complete_write(reply.len()).unwrap();
            self.bytes.extend(reply);
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    impl Read for Peer {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            let n = b.len().min(3).min(self.bytes.len());
            for slot in &mut b[..n] {
                *slot = self.bytes.pop_front().unwrap();
            }
            Ok(n)
        }
    }
    #[test]
    fn real_peer_query_raw_attachment_offline_decode_and_json_reopen() {
        let mut runtime = Guarded::new(7, 1);
        runtime.record_first_fault(FirstFault {
            reason: FaultReason::CanAlert,
            stage: FaultStage::Alerts,
            device_time_us: Some(123),
            error_code: -1102,
            alerts: Some(512),
            status: Err(259),
        });
        runtime.source_failed(10);
        let capture = DiagnosticCapture::new(CaptureLimits::new(1024, 16384, 5_000_000).unwrap());
        let peer = Peer {
            runtime,
            bytes: VecDeque::new(),
            writes: 0,
        };
        let mut observed = DiagnosticSerial::new(peer, capture.clone());
        let mut collector = FaultCollector::new(GatewayRequestId::new(77)).unwrap();
        exchange(&mut observed, &mut collector).unwrap();
        let peer = observed.into_inner();
        assert_eq!(peer.writes, 1);
        assert_eq!(
            peer.runtime.failure(),
            Some(cansim_rust_gateway_experiment::Fault::Source)
        );
        let dir = std::env::temp_dir().join(format!("cansim-r4-cli-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let raw = dir.join("serial.diag");
        let json = dir.join("report.json");
        capture
            .snapshot()
            .unwrap()
            .write_text(new_file(&raw).unwrap())
            .unwrap();
        decode(&raw, 77, &json).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
        assert_eq!(saved["first_fault"]["reason"], "CanAlert");
        assert_eq!(saved["first_fault"]["alerts"], 512);
        assert_eq!(saved["first_fault"]["can_status"]["available"], false);
        assert!(decode(&raw, 77, &json).is_err()); // Existing evidence is never overwritten.
        fs::remove_file(raw).unwrap();
        fs::remove_file(json).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn restart_query_is_decoded_from_original_raw_bytes_without_schema_downgrade() {
        use cansim_physical::gateway_restart_payload_v2::*;
        let mut runtime = Guarded::new(8, 1);
        runtime.set_restart_diagnostics(RestartDiagnostics {
            reset_reason: 5,
            disposition: RetentionDisposition::Valid,
            previous: Some(Breadcrumb {
                boot: u64::MAX,
                sequence: 4,
                stage: 40,
                phase: ProgressPhase::Entered,
                device_time_us: Some(123),
                error_code: 0,
                alerts: 0,
            }),
        });
        runtime.source_failed(10);
        let capture = DiagnosticCapture::new(CaptureLimits::new(1024, 16384, 5_000_000).unwrap());
        let mut observed = DiagnosticSerial::new(
            Peer {
                runtime,
                bytes: VecDeque::new(),
                writes: 0,
            },
            capture.clone(),
        );
        let mut collector = FaultCollector::new_restart(GatewayRequestId::new(77)).unwrap();
        exchange(&mut observed, &mut collector).unwrap();
        assert_eq!(observed.into_inner().writes, 1);
        let dir = std::env::temp_dir().join(format!("cansim-r5-cli-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let raw = dir.join("serial.diag");
        let json = dir.join("report.json");
        capture
            .snapshot()
            .unwrap()
            .write_text(new_file(&raw).unwrap())
            .unwrap();
        assert!(decode(&raw, 77, &json).is_err());
        decode_selected(&raw, 77, &json, true).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
        assert_eq!(saved["restart"]["reset_reason"], 5);
        assert_eq!(saved["restart"]["previous"]["boot"], u64::MAX.to_string());
        assert_eq!(saved["restart"]["previous"]["phase"], "Entered");
        fs::remove_file(raw).unwrap();
        fs::remove_file(json).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn partial_query_write_is_not_retried() {
        struct Short(usize);
        impl Write for Short {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                self.0 += 1;
                Ok(1)
            }
            fn flush(&mut self) -> io::Result<()> {
                panic!("no flush after short write")
            }
        }
        impl Read for Short {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                panic!("no read after short write")
            }
        }
        let mut port = Short(0);
        let mut collector = FaultCollector::new(GatewayRequestId::new(77)).unwrap();
        assert!(exchange(&mut port, &mut collector).is_err());
        assert_eq!(port.0, 1);
    }
    #[test]
    fn hardware_requires_exact_explicit_flags_and_unknown_options_are_refused() {
        let args = |s: &str| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        assert!(options(&args("--query /dev/example --out /tmp/new")).is_err());
        assert!(
            options(&args(
                "--query /dev/example --isolated-bench --servo-power-off --out /tmp/new --retry"
            ))
            .is_err()
        );
        assert!(matches!(
            options(&args(
                "--query /dev/example --isolated-bench --servo-power-off --out /tmp/new"
            )),
            Ok(Mode::Query { .. })
        ));
        assert!(options(&args("--decode log --id 0 --out new")).is_err());
        assert!(matches!(
            options(&args("--decode log --id 77 --out new --restart")),
            Ok(Mode::Restart(_))
        ));
        assert!(options(&args("--decode log --id 77 --out new --restart --restart")).is_err());
    }
}
