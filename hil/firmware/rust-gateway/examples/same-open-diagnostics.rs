//! Explicit receive-only experimental harness; never run implicitly from UI.
#[path = "support/fault_observer.rs"]
mod fault_observer;
use cansim_application::{
    ConnectionReservationRegistry, RxSessionV2ArchiveOrigin, RxSessionV2ArchiveSource,
    save_rx_session_v2_archive,
};
use cansim_esp32_serial::{CaptureLimits, DiagnosticCapture, DiagnosticSerial};
use cansim_physical::GatewayRequestId;
use cansim_rust_gateway_experiment::diagnostics::report_json;
use fault_observer::{Diagnostic, Observation, observe};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const USAGE: &str = "same-open-diagnostics --port ENDPOINT --rust-r4 --isolated-bench --servo-power-off --seconds 1..10 --out NEW_DIRECTORY\nOne serial opening, receive capture only, same-open fault query on failure. No Arm/target/reset/retry/reopen. Fresh bench permission required. USB opening can affect reset lines. Not the normal desktop workflow.";
#[derive(Debug, PartialEq)]
struct Options {
    port: String,
    seconds: u64,
    out: String,
}
fn options(args: &[String]) -> Result<Options, String> {
    match args {
        [a, port, b, c, d, e, seconds, f, out]
            if a == "--port"
                && b == "--rust-r4"
                && c == "--isolated-bench"
                && d == "--servo-power-off"
                && e == "--seconds"
                && f == "--out" =>
        {
            let seconds = seconds.parse::<u64>().map_err(|_| USAGE)?;
            if !(1..=10).contains(&seconds)
                || port.is_empty()
                || port.len() > 256
                || port.trim() != port
                || port.chars().any(char::is_control)
                || !Path::new(out).is_absolute()
            {
                return Err(USAGE.into());
            }
            Ok(Options {
                port: port.clone(),
                seconds,
                out: out.clone(),
            })
        }
        _ => Err(USAGE.into()),
    }
}
fn new_file(path: &Path) -> Result<std::fs::File, String> {
    let mut o = OpenOptions::new();
    o.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(path).map_err(|e| e.to_string())
}
fn diagnostic_json(o: &Observation, id: GatewayRequestId) -> serde_json::Value {
    match &o.diagnostic {
        Diagnostic::NotNeeded => {
            serde_json::json!({"status":"not_requested","reason":"source stopped without a reported failure"})
        }
        Diagnostic::Unavailable(e) => serde_json::json!({"status":"unavailable","error":e}),
        Diagnostic::Report(r) => {
            serde_json::json!({"status":"report","report":serde_json::from_str::<serde_json::Value>(&report_json(*r,id)).expect("typed report JSON")})
        }
    }
}
fn summary_json(
    result: &Result<Observation, String>,
    id: GatewayRequestId,
    raw_error: &Option<String>,
    archive_error: &Option<String>,
) -> serde_json::Value {
    match result {
        Ok(r) => {
            serde_json::json!({"schema":"cansim-same-open-observation-v1","ok":r.passed() && raw_error.is_none() && archive_error.is_none(),"source_ok":r.passed(),"source_state":format!("{:?}",r.receipt.state),"source_first_fault":r.receipt.first_fault,"run_error":r.run_error,"stop_confirmed":r.receipt.stop_confirmed,"frames":r.receipt.frames.to_string(),"records":r.receipt.records.len(),"omitted_records":r.receipt.omitted_records,"omitted_bytes":r.receipt.omitted_bytes,"diagnostic_request_id":id.value(),"diagnostic":diagnostic_json(r,id),"raw_export_error":raw_error,"archive_export_error":archive_error,"no_motor_command":true,"no_reopen":true})
        }
        Err(e) => {
            serde_json::json!({"schema":"cansim-same-open-observation-v1","ok":false,"setup_error":e,"raw_export_error":raw_error,"no_motor_command":true,"no_reopen":true})
        }
    }
}
fn run(o: Options) -> Result<(), String> {
    let out = Path::new(&o.out);
    // Refuse storage/setup failure before the only opener. Artifacts are local
    // and create-new. No original failure is hidden by a later export failure.
    fs::create_dir(out).map_err(|e| e.to_string())?;
    let mut raw = new_file(&out.join("serial.diag"))?;
    let mut summary = new_file(&out.join("observation.json"))?;
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let nonce = seed.to_le_bytes();
    let id = GatewayRequestId::new((seed as u32).max(101));
    let capture = DiagnosticCapture::new(CaptureLimits::new(4096, 65536, 30_000_000)?);
    let registry = ConnectionReservationRegistry::new(1).map_err(|e| e.to_string())?;
    let origin = Instant::now();
    let result = observe(
        &registry,
        || {
            serialport::new(&o.port, 115200)
                .timeout(Duration::from_millis(50))
                .open()
                .map(|p| DiagnosticSerial::new(p, capture.clone()))
                .map_err(|e| e.to_string())
        },
        move || origin.elapsed().as_micros().min(u128::from(u64::MAX)) as u64,
        nonce,
        o.seconds,
        id,
    );
    // observe consumes/closes the real stream before any disk export.
    let raw_error = match capture.snapshot() {
        Ok(snapshot) => snapshot
            .write_text(&mut raw)
            .and_then(|()| raw.sync_all())
            .err()
            .map(|e| e.to_string()),
        Err(e) => Some(e.to_owned()),
    };
    let archive_error = result.as_ref().ok().and_then(|r| {
        save_rx_session_v2_archive(
            out.join("capture.rxv2"),
            RxSessionV2ArchiveSource {
                origin: RxSessionV2ArchiveOrigin::LiveEsp32Gateway,
                adapter: 1,
                channel: 0,
            },
            &r.receipt,
        )
        .err()
        .map(|e| e.to_string())
    });
    let value = summary_json(&result, id, &raw_error, &archive_error);
    writeln!(summary, "{value}")
        .and_then(|()| summary.sync_all())
        .map_err(|e| e.to_string())?;
    let r = result?;
    if !r.passed() {
        return Err(r
            .receipt
            .first_fault
            .or(r.run_error)
            .unwrap_or("unconfirmed capture boundary".into()));
    }
    if raw_error.is_some() || archive_error.is_some() {
        return Err("source stopped; evidence export failed (see observation.json)".into());
    }
    Ok(())
}
fn main() {
    let result = options(&std::env::args().skip(1).collect::<Vec<_>>()).and_then(run);
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_profile_bounds_and_power_declarations_are_required_before_any_open() {
        let good = [
            "--port",
            "/dev/cu.EXPLICIT",
            "--rust-r4",
            "--isolated-bench",
            "--servo-power-off",
            "--seconds",
            "1",
            "--out",
            "/tmp/create-new",
        ]
        .map(str::to_owned);
        assert!(options(&good).is_ok());
        for i in [2, 3, 4] {
            let mut bad = good.to_vec();
            bad.remove(i);
            assert!(options(&bad).is_err());
        }
        for seconds in ["0", "11", "-1", "1.5"] {
            let mut bad = good.clone();
            bad[6] = seconds.into();
            assert!(options(&bad).is_err());
        }
    }
    #[test]
    fn required_export_failure_cannot_report_overall_success() {
        let result = Ok(Observation {
            receipt: cansim_application::RxSessionV2Receipt {
                state: cansim_application::RxSessionV2State::Stopped,
                stop_confirmed: true,
                frames: 1,
                records: vec![],
                first_fault: None,
                omitted_records: 0,
                omitted_bytes: 0,
            },
            diagnostic: Diagnostic::NotNeeded,
            run_error: None,
        });
        let id = GatewayRequestId::new(1000);
        assert_eq!(summary_json(&result, id, &None, &None)["ok"], true);
        for (raw, archive) in [
            (Some("raw failed".into()), None),
            (None, Some("archive failed".into())),
        ] {
            let summary = summary_json(&result, id, &raw, &archive);
            assert_eq!(summary["ok"], false);
            assert_eq!(summary["source_ok"], true);
        }
    }
}
