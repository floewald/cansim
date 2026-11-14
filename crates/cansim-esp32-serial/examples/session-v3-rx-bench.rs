//! Finite commissioning entry point for the shared wire3 owner, not a product provider.
use cansim_application::*;
use cansim_esp32_serial::open_session_v3_rx_explicit;
use cansim_physical::{
    gateway_capabilities_v3::GatewayCapabilitiesV3,
    gateway_capture_admission_v3::CaptureAdmissionKindV3,
    gateway_evidence_payload_v3::EvidenceBodyV3,
    session_v3_recording::{RxSessionV3ArchiveOrigin as Origin, RxSessionV3ArchiveSource},
};
use serde_json::json;
use std::{
    collections::{BTreeMap, VecDeque, hash_map::RandomState},
    hash::{BuildHasher, Hasher},
    io::{self, Write},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};
const HELP: &str = "session-v3-rx-bench --demo --archive NEW_FILE\n  or --port ENDPOINT --isolated-bench --no-actuator --archive NEW_FILE [--capture-ms 500..10000]\nFixed wire3 C5 capture, 500k/2M. No application CAN TX; normal ACK/error signaling.\nNo reset/retry/fallback. Requires separately approved current HIL preflight.\nOffline: --inspect FILE (historical JSON, first 256 admitted frames).\nFinite post-close archive only; source success and file success are distinct.";
enum Mode {
    Demo,
    Physical(String),
    Inspect,
}
struct Options {
    mode: Mode,
    archive: PathBuf,
    capture: Duration,
}
fn valid(s: &str, max: usize) -> bool {
    !s.is_empty() && s.len() <= max && s.trim() == s && !s.chars().any(char::is_control)
}
fn options(args: &[String]) -> Result<Options, String> {
    let mut values = BTreeMap::new();
    let mut it = args.iter();
    while let Some(k) = it.next() {
        if values.contains_key(k.as_str()) {
            return Err("duplicate option".into());
        }
        let v = match k.as_str() {
            "--demo" | "--isolated-bench" | "--no-actuator" => "",
            "--port" | "--archive" | "--capture-ms" | "--inspect" => {
                it.next().ok_or("missing option value")?.as_str()
            }
            _ => return Err("unknown option".into()),
        };
        values.insert(k.as_str(), v);
    }
    if let Some(path) = values.get("--inspect") {
        if values.len() != 1 || !valid(path, 4096) {
            return Err("inspect requires only one archive path".into());
        }
        return Ok(Options {
            mode: Mode::Inspect,
            archive: path.into(),
            capture: Duration::ZERO,
        });
    }
    let archive = *values.get("--archive").ok_or("new archive required")?;
    if !valid(archive, 4096) {
        return Err("invalid archive path".into());
    }
    if values.contains_key("--demo") {
        if values.len() != 2 {
            return Err("demo cannot mix hardware options".into());
        }
        return Ok(Options {
            mode: Mode::Demo,
            archive: archive.into(),
            capture: Duration::from_millis(5),
        });
    }
    let port = *values.get("--port").ok_or("explicit port required")?;
    if !valid(port, 256)
        || !values.contains_key("--isolated-bench")
        || !values.contains_key("--no-actuator")
    {
        return Err("explicit isolated/no-actuator target required".into());
    }
    let ms = values
        .get("--capture-ms")
        .unwrap_or(&"5000")
        .parse::<u64>()
        .map_err(|_| "invalid duration")?;
    if !(500..=10000).contains(&ms) {
        return Err("duration must be 500..10000 ms".into());
    }
    Ok(Options {
        mode: Mode::Physical(port.into()),
        archive: archive.into(),
        capture: Duration::from_millis(ms),
    })
}
fn config(nonce: [u8; 16]) -> Result<RxSessionV3Config, String> {
    make_config(nonce, 0)
}
fn make_config(nonce: [u8; 16], settle: u64) -> Result<RxSessionV3Config, String> {
    RxSessionV3Config::new(
        nonce,
        GatewayCapabilitiesV3 {
            nominal_bitrate_bps: 500000,
            supports_classic_can: true,
            supports_can_fd: true,
            data_bitrate_bps: Some(2000000),
        },
        settle,
        1_500_000,
        8192,
        262144,
    )
}
fn nonce() -> [u8; 16] {
    // Fresh correlation only, matching native nonce generation; not authentication.
    let mut bytes = [0; 16];
    for part in bytes.chunks_exact_mut(8) {
        let mut h = RandomState::new().build_hasher();
        h.write(b"wire3-commissioning");
        part.copy_from_slice(&h.finish().to_le_bytes());
    }
    if bytes == [0; 16] {
        bytes[0] = 1;
    }
    bytes
}
fn run_source<P: RxSessionV3Port + Send + 'static>(
    config: RxSessionV3Config,
    capture: Duration,
    path: &Path,
    origin: Origin,
    factory: impl FnOnce() -> Result<P, String> + Send + 'static,
    mut notify: impl FnMut(&RxSessionV3LiveSnapshot),
) -> Result<RxSessionV3Receipt, String> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => return Err("archive destination already exists; source not opened".into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let started = Instant::now();
    let lifetime = capture + Duration::from_secs(10);
    let mut owner =
        BackgroundRxSessionV3Owner::start(&registry, config, lifetime, factory, move || {
            u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX)
        })?;
    let handle = owner.handle();
    let mut ready = None;
    let mut stop_requested = false;
    loop {
        let state = handle.snapshot()?;
        if state.closed {
            notify(&state);
            break;
        }
        if state.phase == Some(RxSessionV3State::Capturing) && ready.is_none() {
            ready = Some(Instant::now());
            notify(&state);
        }
        if ready.is_some_and(|t| t.elapsed() >= capture) && !stop_requested {
            stop_requested = true;
            handle.request_stop();
        }
        if started.elapsed() > lifetime + Duration::from_secs(1) {
            handle.request_shutdown();
            return Err("source teardown still pending; no confirmed Stop or archive".into());
        }
        thread::sleep(Duration::from_millis(2));
    }
    let closed = loop {
        if let Some(c) = owner.collect()? {
            break c;
        }
        thread::yield_now();
    };
    let receipt = closed.receipt.ok_or_else(|| {
        closed
            .error
            .unwrap_or_else(|| "no closed source receipt".into())
    })?;
    let job = owner.export(
        path,
        RxSessionV3ArchiveSource {
            origin,
            adapter: 1,
            channel: 0,
        },
    )?;
    let export_started = Instant::now();
    loop {
        match job.status()? {
            RxSessionV3ExportStatus::Complete => return Ok((*receipt).clone()),
            RxSessionV3ExportStatus::Failed(e) => {
                return Err(format!(
                    "archive failed: {e}; source={:?}, stop={}, source_fault={:?}",
                    receipt.state, receipt.stop_confirmed, receipt.first_fault
                ));
            }
            RxSessionV3ExportStatus::Writing => {
                if export_started.elapsed() >= Duration::from_secs(5) {
                    return Err(
                        "archive still writing; destination may be partial, source already closed"
                            .into(),
                    );
                }
            }
        }
        thread::sleep(Duration::from_millis(2));
    }
}
struct Demo {
    bytes: VecDeque<u8>,
    writes: usize,
    failed: bool,
}
impl Demo {
    fn new(failed: bool) -> Self {
        Self {
            bytes: VecDeque::new(),
            writes: 0,
            failed,
        }
    }
}
fn fixture(name: &str) -> Vec<u8> {
    let hex = include_str!("../../../hil/fixtures/c5-wire3-sdk-receive.hex")
        .lines()
        .find_map(|l| {
            let (k, v) = l.split_once(' ')?;
            (k == name).then_some(v)
        })
        .expect("fixture name");
    hex.as_bytes()
        .chunks_exact(2)
        .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
        .collect()
}
impl RxSessionV3Port for Demo {
    fn write_frame(&mut self, _: &[u8]) -> Result<(), String> {
        self.writes += 1;
        let data = match self.writes {
            1 => fixture("sdk_report"),
            2 => fixture("sdk_ready"),
            3 => [
                fixture("sdk_frame0"),
                fixture("sdk_frame1"),
                fixture("sdk_stopped"),
            ]
            .concat(),
            _ => return Err("unexpected control retry".into()),
        };
        self.bytes.extend(data);
        Ok(())
    }
    fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        if self.failed {
            return Err("synthetic source failure".into());
        }
        let n = b.len().min(self.bytes.len());
        for v in &mut b[..n] {
            *v = self.bytes.pop_front().unwrap();
        }
        Ok(n)
    }
}
fn inspect(path: &Path) -> Result<serde_json::Value, String> {
    let archive = open_rx_session_v3_archive(path).map_err(|e| e.to_string())?;
    let receipt = archive.receipt;
    let mut frames = Vec::new();
    let mut admitted = 0usize;
    for (index, record) in receipt.records.iter().enumerate() {
        let RxSessionV3Record::Admission(record) = record else {
            continue;
        };
        let CaptureAdmissionKindV3::Evidence {
            value,
            concern: None,
        } = &record.classification
        else {
            continue;
        };
        let EvidenceBodyV3::Frame {
            capture_point,
            frame,
        } = &value.body
        else {
            continue;
        };
        admitted += 1;
        if frames.len() == 256 {
            continue;
        }
        let payload_hex: String = frame
            .payload()
            .unwrap_or_default()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        frames.push(json!({
            "record_index":index, "host_received_us":record.received_at.value().to_string(),
            "stream_sequence":value.metadata.stream_sequence.to_string(),
            "device_time_us":value.metadata.device_time_us.to_string(),
            "identifier":frame.identifier().raw(), "identifier_format":format!("{:?}",frame.identifier().format()),
            "form":format!("{:?}",frame.form()), "dlc":frame.data_length_code(),
            "brs":frame.fd_flags().map(|f|f.bit_rate_switch()),
            "esi":frame.fd_flags().map(|f|format!("{:?}",f.error_state_indicator())),
            "capture_point":format!("{capture_point:?}"), "payload_hex":payload_hex
        }));
    }
    Ok(json!({"schema":1,"event":"inspection","historical":true,
        "origin":format!("{:?}",archive.source.origin),"adapter":archive.source.adapter,"channel":archive.source.channel,
        "phase":format!("{:?}",receipt.state),"stop_confirmed":receipt.stop_confirmed,"first_fault":receipt.first_fault,
        "nominal_bitrate_bps":receipt.selected_profile.nominal_bitrate_bps,"data_bitrate_bps":receipt.selected_profile.data_bitrate_bps,
        "frame_count":receipt.frames.to_string(),"omitted_frames":admitted.saturating_sub(frames.len()),"frames":frames,
        "clock":"device software intake; independent host receipt clock",
        "evidence":"historical admitted frame projection; complete raw/classification records remain in archive; no live authority"}))
}
fn emit(v: serde_json::Value) {
    println!("{v}");
    let _ = io::stdout().flush();
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--help"] {
        println!("{HELP}");
        return;
    }
    let result: Result<bool, String> = (|| {
        let opts = options(&args)?;
        if matches!(opts.mode, Mode::Inspect) {
            emit(inspect(&opts.archive)?);
            return Ok(true);
        }
        let hardware = matches!(opts.mode, Mode::Physical(_));
        let notify = |s: &RxSessionV3LiveSnapshot| {
            emit(
                json!({"schema":1,"event":if s.closed{"source_closed"}else{"ready"},"mode":if hardware{"physical"}else{"synthetic"},"session":s.session.to_string(),"phase":s.phase.map(|phase|format!("{phase:?}")),"frames":s.frames.to_string(),"closed":s.closed,"first_fault":s.first_fault}),
            )
        };
        let receipt = if let Mode::Physical(port) = opts.mode {
            run_source(
                make_config(nonce(), 750_000)?,
                opts.capture,
                &opts.archive,
                Origin::LiveEsp32Gateway,
                move || open_session_v3_rx_explicit(&port),
                notify,
            )
        } else {
            run_source(
                config([0x11; 16])?,
                opts.capture,
                &opts.archive,
                Origin::SyntheticCFixture,
                || Ok(Demo::new(false)),
                notify,
            )
        }?;
        let passed = receipt.stop_confirmed && receipt.first_fault.is_none();
        emit(
            json!({"schema":1,"event":"terminal","passed":passed,"archive":"complete","path":opts.archive,"stop_confirmed":receipt.stop_confirmed,"frames":receipt.frames.to_string(),"first_fault":receipt.first_fault,"evidence":"source receipt and file finalization only; no complete-bus or application-TX claim"}),
        );
        Ok(passed)
    })();
    match result {
        Ok(true) => (),
        Ok(false) => std::process::exit(1),
        Err(e) => {
            emit(json!({"schema":1,"event":"failed","detail":e}));
            std::process::exit(1);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_owned).collect()
    }
    #[test]
    fn explicit_modes_and_bounds() {
        assert!(options(&args("--demo --archive new")).is_ok());
        assert!(options(&args("--inspect old")).is_ok());
        assert!(options(&args("--inspect old --port selected")).is_err());
        assert!(
            options(&args(
                "--port selected --isolated-bench --no-actuator --archive new --capture-ms 500"
            ))
            .is_ok()
        );
        for s in [
            "--demo --port selected --archive new",
            "--port selected --archive new",
            "--demo --archive new --archive other",
            "--port selected --isolated-bench --no-actuator --archive new --capture-ms 10001",
            "--demo",
            "--demo --archive new --capture-ms 500",
        ] {
            assert!(options(&args(s)).is_err(), "{s}");
        }
    }
    #[test]
    fn demo_and_failed_source_reopen_exact_receipts() {
        for failed in [false, true] {
            let path = std::env::temp_dir().join(format!(
                "cansim-wire3-bench-{}-{failed}",
                std::process::id()
            ));
            let receipt = run_source(
                config([0x11; 16]).unwrap(),
                Duration::from_millis(5),
                &path,
                Origin::SyntheticCFixture,
                move || Ok(Demo::new(failed)),
                |_| {},
            )
            .unwrap();
            assert_eq!(receipt.stop_confirmed, !failed);
            assert_eq!(receipt.frames, if failed { 0 } else { 2 });
            assert_eq!(open_rx_session_v3_archive(&path).unwrap().receipt, receipt);
            let view = inspect(&path).unwrap();
            assert_eq!(view["stop_confirmed"], !failed);
            if !failed {
                assert_eq!(
                    view["frames"][0]["payload_hex"].as_str().unwrap().len(),
                    128
                );
            }
            std::fs::remove_file(path).unwrap();
        }
    }
    #[test]
    fn existing_destination_never_opens() {
        let path = std::env::temp_dir().join(format!(
            "cansim-wire3-existing-bench-{}",
            std::process::id()
        ));
        std::fs::write(&path, b"preserve").unwrap();
        assert!(
            run_source(
                config([0x11; 16]).unwrap(),
                Duration::from_millis(5),
                &path,
                Origin::SyntheticCFixture,
                || -> Result<Demo, String> { panic!("must not open") },
                |_| {}
            )
            .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"preserve");
        std::fs::remove_file(path).unwrap();
    }
}

#[cfg(test)]
mod failure_tests {
    use super::*;
    struct FaultPort {
        inner: Demo,
        mode: u8,
        delivered: bool,
    }
    impl RxSessionV3Port for FaultPort {
        fn write_frame(&mut self, b: &[u8]) -> Result<(), String> {
            if (self.mode == 1 && self.inner.writes == 1)
                || (self.mode == 2 && self.inner.writes == 2)
            {
                self.inner.writes += 1;
                return Ok(());
            }
            self.inner.write_frame(b)
        }
        fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
            if self.mode == 3 && self.delivered {
                return Err("fault after Ready".into());
            }
            let n = self.inner.read(b)?;
            if self.inner.writes == 2 && n > 0 {
                self.delivered = true;
            }
            Ok(n)
        }
    }
    #[test]
    fn missing_ready_stop_and_later_fault_remain_failed_archives() {
        for mode in 1..=3 {
            let path = std::env::temp_dir()
                .join(format!("cansim-wire3-fault-{}-{mode}", std::process::id()));
            let receipt = run_source(
                config([0x11; 16]).unwrap(),
                Duration::from_millis(5),
                &path,
                Origin::SyntheticCFixture,
                move || {
                    Ok(FaultPort {
                        inner: Demo::new(false),
                        mode,
                        delivered: false,
                    })
                },
                |_| {},
            )
            .unwrap();
            assert!(!receipt.stop_confirmed && receipt.first_fault.is_some());
            let writes = receipt
                .records
                .iter()
                .filter(|r| matches!(r, RxSessionV3Record::Write { .. }))
                .count();
            assert_eq!(writes, if mode == 2 { 3 } else { 2 });
            assert_eq!(open_rx_session_v3_archive(&path).unwrap().receipt, receipt);
            std::fs::remove_file(path).unwrap();
        }
    }
    #[test]
    fn destination_race_and_write_failure_never_report_complete() {
        let path = std::env::temp_dir().join(format!("cansim-wire3-race-{}", std::process::id()));
        let race = path.clone();
        let error = run_source(
            config([0x11; 16]).unwrap(),
            Duration::from_millis(5),
            &path,
            Origin::SyntheticCFixture,
            || Ok(Demo::new(false)),
            move |s| {
                if !s.closed {
                    std::fs::write(&race, b"other writer").unwrap();
                }
            },
        )
        .unwrap_err();
        assert!(error.contains("archive failed"));
        assert_eq!(std::fs::read(&path).unwrap(), b"other writer");
        std::fs::remove_file(path).unwrap();
        let path = std::env::temp_dir()
            .join(format!(
                "cansim-wire3-missing-parent-{}",
                std::process::id()
            ))
            .join("archive");
        let error = run_source(
            config([0x11; 16]).unwrap(),
            Duration::from_millis(5),
            &path,
            Origin::SyntheticCFixture,
            || Ok(Demo::new(false)),
            |_| {},
        )
        .unwrap_err();
        assert!(error.contains("archive failed"));
    }
}
