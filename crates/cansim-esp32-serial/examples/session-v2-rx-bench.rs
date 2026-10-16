//! Finite RX-only tracer. Demo and hardware use the same application owner.
use cansim_application::*;
use cansim_esp32_serial::{CaptureLimits, DiagnosticCapture, open_session_v2_rx_explicit};
use cansim_physical::gateway_packet_v2::GatewayPacketV2Codec;
use cansim_physical::gateway_session_payload_v2::SessionPayloadV2;
use std::{
    collections::{BTreeMap, VecDeque},
    fs::OpenOptions,
    hash::{BuildHasher, Hasher},
    io::Write,
    thread,
    time::{Duration, Instant},
};
const USAGE: &str = "session-v2-rx-bench --demo [--archive NEW_FILE | --record NEW_FILE]\n  or: --inspect FILE [--from-record N --limit-records 1..256] (offline archive/stream)\n  or: --port ENDPOINT --isolated-bench --servo-disconnected --diagnostics NEW_FILE [--seconds 1..30] [--record NEW_FILE]\nExplicit session-v2 only, Classic CAN 500000 bit/s; no Arm or CAN command.\nRequires matching v2 RX gateway firmware. Existing v1 images will not work.\nDiagnostics are a bounded original-I/O prefix, NOT the recording.\n--archive exports the synthetic demo after close; --record uses independent bounded storage and explicit finish after source close. All capture/storage remains finite; hardware acceptance requires a separately approved run.";
#[derive(Debug, PartialEq, Eq)]
struct Options {
    demo: bool,
    port: Option<String>,
    diagnostics: Option<String>,
    seconds: u64,
    archive: Option<String>,
    record: Option<String>,
    inspect: Option<String>,
    from_record: Option<usize>,
    limit_records: Option<usize>,
}
fn options(args: &[String]) -> Result<Options, String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut args = args.iter();
    let mut settings = Options {
        demo: false,
        port: None,
        diagnostics: None,
        seconds: 5,
        archive: None,
        record: None,
        inspect: None,
        from_record: None,
        limit_records: None,
    };
    while let Some(arg) = args.next() {
        if !seen.insert(arg.as_str()) {
            return Err("duplicate option".into());
        }
        match arg.as_str() {
            "--demo" => settings.demo = true,
            "--archive" => {
                settings.archive = Some(args.next().ok_or("missing archive path")?.clone())
            }
            "--record" => {
                settings.record = Some(args.next().ok_or("missing recording path")?.clone())
            }
            "--inspect" => {
                settings.inspect = Some(args.next().ok_or("missing inspection path")?.clone())
            }
            "--from-record" => {
                settings.from_record = Some(
                    args.next()
                        .ok_or("missing record offset")?
                        .parse()
                        .map_err(|_| "invalid record offset")?,
                )
            }
            "--limit-records" => {
                settings.limit_records = Some(
                    args.next()
                        .ok_or("missing record limit")?
                        .parse()
                        .map_err(|_| "invalid record limit")?,
                )
            }
            "--port" => settings.port = Some(args.next().ok_or("missing endpoint")?.clone()),
            "--diagnostics" => {
                settings.diagnostics = Some(args.next().ok_or("missing output path")?.clone())
            }
            "--seconds" => {
                settings.seconds = args
                    .next()
                    .ok_or("missing duration")?
                    .parse()
                    .map_err(|_| "invalid duration")?
            }
            "--isolated-bench" | "--servo-disconnected" => (),
            _ => return Err("unknown option".into()),
        }
    }
    let valid = |s: &str| max_string(s, 4096);
    if let Some(path) = &settings.inspect {
        if seen
            .iter()
            .any(|s| !matches!(*s, "--inspect" | "--from-record" | "--limit-records"))
            || !valid(path)
            || !matches!(
                (settings.from_record, settings.limit_records),
                (None, None) | (Some(_), Some(1..=256))
            )
        {
            return Err("--inspect accepts only a bounded path and an optional --from-record N --limit-records 1..256 pair".into());
        }
    } else if settings.demo {
        if seen
            .iter()
            .any(|s| !matches!(*s, "--demo" | "--archive" | "--record"))
            || settings.archive.as_deref().is_some_and(|s| !valid(s))
            || settings.record.as_deref().is_some_and(|s| !valid(s))
            || (settings.archive.is_some() && settings.record.is_some())
        {
            return Err("--demo cannot be combined with hardware options".into());
        }
    } else if settings.archive.is_some()
        || settings.from_record.is_some()
        || settings.limit_records.is_some()
        || settings.record.as_deref().is_some_and(|p| !valid(p))
        || !seen.contains("--isolated-bench")
        || !seen.contains("--servo-disconnected")
        || settings.port.as_deref().is_none_or(|p| !max_string(p, 256))
        || settings.diagnostics.as_deref().is_none_or(|p| !valid(p))
        || !(1..=30).contains(&settings.seconds)
    {
        return Err("explicit port, isolated/servo-disconnected preflight, new diagnostics file and bounded duration required".into());
    }
    Ok(settings)
}
fn max_string(s: &str, limit: usize) -> bool {
    !s.is_empty() && s.len() <= limit && s.trim() == s && !s.chars().any(char::is_control)
}
fn show(records: &[RxSessionV2Record], from: &mut usize) {
    for record in &records[*from..] {
        match record {
            RxSessionV2Record::Write { bytes, outcome, .. } => {
                if let Ok(p) = GatewayPacketV2Codec::decode_framed(bytes) {
                    println!(
                        "-> {:?} request={} {outcome:?}",
                        p.packet_type(),
                        p.request_id().value()
                    );
                } else {
                    println!(
                        "-> opaque attempted write: {} bytes, {outcome:?}",
                        bytes.len()
                    );
                }
            }
            RxSessionV2Record::Unadmitted { packet, .. } => {
                if let Ok(SessionPayloadV2::DiscoveryReport(v)) = SessionPayloadV2::decode(packet) {
                    println!(
                        "<- Report boot={} epoch={} {:?} bitrate={}",
                        v.boot, v.capture_epoch, v.state, v.nominal_bitrate_bps
                    );
                } else {
                    println!("<- bootstrap {:?} (not current)", packet.packet_type());
                }
            }
            RxSessionV2Record::Admission(v) => println!("<- {:?}", v.classification),
            RxSessionV2Record::Framing {
                error, bootstrap, ..
            } => println!("<- framing {error:?}, bootstrap={bootstrap}"),
            RxSessionV2Record::Read { .. } => (),
        }
    }
    *from = records.len();
}
fn valid_receipt(receipt: &RxSessionV2Receipt) -> Result<(), String> {
    println!(
        "Result: state={:?}, frames={}, Stop confirmed={}, fault={:?}, omitted records/bytes={}/{}",
        receipt.state,
        receipt.frames,
        receipt.stop_confirmed,
        receipt.first_fault,
        receipt.omitted_records,
        receipt.omitted_bytes
    );
    if receipt.stop_confirmed && receipt.frames > 0 {
        Ok(())
    } else {
        Err("receive acceptance failed or Stop unconfirmed; inspect retained diagnostics".into())
    }
}
fn fixture() -> BTreeMap<String, Vec<u8>> {
    include_str!("../../../hil/fixtures/session-v2-rx-cli.hex")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .map(|line| {
            let (key, hex) = line.split_once(' ').unwrap();
            (
                key.to_owned(),
                hex.as_bytes()
                    .chunks_exact(2)
                    .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
                    .collect(),
            )
        })
        .collect()
}
struct FixturePort {
    script: VecDeque<(Vec<u8>, Vec<u8>)>,
    ready: VecDeque<u8>,
}
impl RxSessionV2Port for FixturePort {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        let (expected, reply) = self
            .script
            .pop_front()
            .ok_or("unexpected fixture request")?;
        if bytes != expected {
            return Err("host bytes differ from actual C runtime request fixture".into());
        }
        self.ready.extend(reply);
        Ok(())
    }
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, String> {
        let n = buffer.len().min(7).min(self.ready.len());
        for b in &mut buffer[..n] {
            *b = self.ready.pop_front().unwrap();
        }
        Ok(n)
    }
}
fn fixture_port() -> FixturePort {
    let f = fixture();
    FixturePort {
        script: VecDeque::from([
            (f["write.0"].clone(), f["read.0"].clone()),
            (
                f["write.1"].clone(),
                [f["read.1"].clone(), f["read.2"].clone()].concat(),
            ),
            (f["write.2"].clone(), f["read.3"].clone()),
        ]),
        ready: VecDeque::new(),
    }
}
fn demo(archive: Option<&str>, record: Option<&str>) -> Result<(), String> {
    println!("SYNTHETIC DEMO — actual C runtime request/reply fixture; no device opened");
    if let Some(path) = record {
        let mut time = 0;
        let receipt = recorded(
            path,
            RxSessionV2ArchiveOrigin::SyntheticCFixture,
            [0x11; 16],
            || Ok(fixture_port()),
            move || {
                time += 1000;
                time
            },
            None,
            |_| Ok(()),
        )?;
        return valid_receipt(&receipt);
    }
    let port = fixture_port();
    let registry = ConnectionReservationRegistry::new(1).map_err(|e| e.to_string())?;
    let mut time = 0;
    let mut owner = RxSessionV2Owner::open(
        &registry,
        [0x11; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(port),
        move || {
            time += 1000;
            time
        },
    )?;
    let mut shown = 0;
    for _ in 0..100 {
        owner.poll();
        show(owner.records(), &mut shown);
        if owner.state() == RxSessionV2State::Capturing && owner.frames() > 0 {
            owner.request_stop();
        }
        if matches!(
            owner.state(),
            RxSessionV2State::Stopped | RxSessionV2State::Failed
        ) {
            break;
        }
    }
    let receipt = owner.close();
    if let Some(path) = archive {
        save_rx_session_v2_archive(
            path,
            RxSessionV2ArchiveSource {
                origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
                adapter: 1,
                channel: 0,
            },
            &receipt,
        )
        .map_err(|e| e.to_string())?;
        println!("Finite synthetic RX archive saved: {path} (not live/crash-durable capture)");
    }
    valid_receipt(&receipt)
}
/// Same single owner for fixture and explicit hardware; no disk work is driven
/// by these passive status reads. Whole-attempt recording, never generic TX.
fn recorded<P, C>(
    path: &str,
    origin: RxSessionV2ArchiveOrigin,
    nonce: [u8; 16],
    factory: impl FnOnce() -> Result<P, String> + Send + 'static,
    clock: C,
    duration: Option<Duration>,
    source_closed: impl FnOnce(&RxSessionV2Receipt) -> Result<(), String>,
) -> Result<RxSessionV2Receipt, String>
where
    P: RxSessionV2Port + Send + 'static,
    C: FnMut() -> u64 + Send + 'static,
{
    println!("Recording destination: {path} (create-new finite RX-v2 stream)");
    let result: Result<RxSessionV2Receipt, String> = (|| {
        let sink = RxSessionV2Recording::create(
            path,
            RxSessionV2ArchiveSource {
                origin,
                adapter: 1,
                channel: 0,
            },
        )
        .map_err(|e| e.to_string())?;
        let recorder = RxSessionV2RecorderWorker::start(256, sink)?;
        let registry = ConnectionReservationRegistry::new(1).map_err(|e| e.to_string())?;
        let mut owner = BackgroundRxSessionV2Owner::start_recorded(
            &registry,
            ConnectionReservationTarget::ExclusiveFallback,
            BackgroundRxSessionV2Settings {
                nonce,
                nominal_bitrate_bps: 500000,
                limits: RxSessionV2Limits::default(),
                display_capacity: 64,
            },
            recorder,
            factory,
            clock,
        )?;
        let handle = owner.handle();
        let started = Instant::now();
        let mut ready_at = None;
        let mut stop_requested = false;
        let mut progress_expired = false;
        loop {
            let s = handle.snapshot()?;
            if s.closed {
                break;
            }
            if s.phase == Some(RxSessionV2State::Capturing) {
                let ready = ready_at.get_or_insert_with(Instant::now);
                if !stop_requested && duration.map_or(s.frames > 0, |d| ready.elapsed() >= d) {
                    owner.request_capture_stop();
                    stop_requested = true;
                }
            }
            if started.elapsed() > duration.unwrap_or_default() + Duration::from_secs(5) {
                // Resource close is NOT a fabricated Stop or recording finish.
                progress_expired = true;
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        owner.close()?; // Source close/join before any storage join or file seal.
        let receipt = owner
            .receipt()
            .ok_or("closed source receipt unavailable")?
            .clone();
        // Retain source truth even if subsequent storage finish fails. This
        // callback runs only after source join, never under an intake lock.
        source_closed(&receipt)?;
        if progress_expired {
            return Err("recorded session progress deadline; source boundary unconfirmed".into());
        }
        let status = owner.finish_recording()?;
        println!(
            "Background recording: submitted={} acknowledged={} finalized={} (finite; not source completeness)",
            status.submitted, status.acknowledged, status.finished
        );
        show(&receipt.records, &mut 0);
        Ok(receipt)
    })();
    result.map_err(|e| format!("{e}; recording destination: {path} (may be incomplete)"))
}
fn inspect(path: &str) -> Result<(), String> {
    let history = open_rx_session_v2_archive(path).map_err(|e| e.to_string())?;
    println!(
        "OFFLINE RX-v2 archive — {:?}, {:?}, {} records",
        history.source,
        history.recovery,
        history.records.len()
    );
    println!(
        "Capture receipt: {:?} (historical; no live authority)",
        history.summary
    );
    let mut from = 0;
    show(&history.records, &mut from);
    if history.recovery != RxSessionV2ArchiveRecovery::Finalized {
        return Err("unfinalized/damaged archive: verified prefix only".into());
    }
    Ok(())
}

fn inspect_page(
    path: &str,
    start: usize,
    limit: usize,
    output: &mut impl Write,
) -> Result<(), String> {
    let page = open_rx_session_v2_archive_page(path, start, limit).map_err(|e| e.to_string())?;
    writeln!(output, "OFFLINE RX-v2 page — {:?}, {:?}; selected={} from record={}, verified records={}, next={:?}", page.source, page.recovery, page.records.len(), page.start_record, page.verified_records, page.next_record).map_err(|e| e.to_string())?;
    writeln!(output, "Capture receipt: {:?} (historical; no live authority). Record offsets are not CAN-frame numbers. Sequential whole-file verification; not an indexed time query.", page.summary).map_err(|e| e.to_string())?;
    for (i, record) in page.records.iter().enumerate() {
        writeln!(output, "Record #{}: {record:?}", page.start_record + i)
            .map_err(|e| e.to_string())?;
    }
    if page.recovery != RxSessionV2ArchiveRecovery::Finalized {
        return Err("unfinalized/damaged archive: verified prefix only".into());
    }
    Ok(())
}
fn nonce() -> [u8; 16] {
    // Two independently seeded standard-library hashers supply correlation,
    // not authentication. This is never a persisted/reused attempt token.
    let mut bytes = [0; 16];
    for half in bytes.chunks_exact_mut(8) {
        let mut hash = std::collections::hash_map::RandomState::new().build_hasher();
        hash.write(b"cansim-session-v2-attempt");
        half.copy_from_slice(&hash.finish().to_le_bytes());
    }
    if bytes == [0; 16] {
        bytes[0] = 1;
    }
    bytes
}
fn hardware(settings: Options) -> Result<(), String> {
    let mut create = OpenOptions::new();
    create.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        create.mode(0o600);
    }
    let path = settings.diagnostics.as_ref().unwrap();
    let mut output = create
        .open(path)
        .map_err(|e| format!("diagnostic preflight: {e}"))?;
    writeln!(output,"cansim-session-v2-rx-diagnostic-v1\nprotocol=session-v2 recording={:?} export=pending no-crash-durability\nselected-port={:?} adapter=1 channel=0 classic-bitrate=500000",settings.record,settings.port).and_then(|()|output.flush()).map_err(|e|e.to_string())?;
    let capture = DiagnosticCapture::new(CaptureLimits::new(8192, 262144, 45_000_000).unwrap());
    let registry = ConnectionReservationRegistry::new(1).map_err(|e| e.to_string())?;
    let start = Instant::now();
    let port = settings.port.as_ref().unwrap();
    println!("Selected {port}: SESSION V2 / RECEIVE ONLY / Classic 500000 bit/s / no CAN commands");
    let receipt_result = if let Some(path) = settings.record.as_deref() {
        let endpoint = port.clone();
        let capture = capture.clone();
        recorded(
            path,
            RxSessionV2ArchiveOrigin::LiveEsp32Gateway,
            nonce(),
            move || open_session_v2_rx_explicit(&endpoint).map(|p| p.with_diagnostics(capture)),
            move || u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX),
            Some(Duration::from_secs(settings.seconds)),
            |receipt| write_receipt(&mut output, receipt),
        )
    } else {
        let opened = RxSessionV2Owner::open(
            &registry,
            nonce(),
            500000,
            RxSessionV2Limits::default(),
            || open_session_v2_rx_explicit(port).map(|p| p.with_diagnostics(capture.clone())),
            move || u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX),
        );
        match opened {
            Err(e) => Err(e),
            Ok(mut owner) => {
                let mut ready_at = None;
                let mut shown = 0;
                loop {
                    owner.poll();
                    show(owner.records(), &mut shown);
                    if owner.state() == RxSessionV2State::Capturing {
                        let time = ready_at.get_or_insert_with(Instant::now);
                        if time.elapsed() >= Duration::from_secs(settings.seconds) {
                            owner.request_stop();
                        }
                    }
                    if matches!(
                        owner.state(),
                        RxSessionV2State::Stopped | RxSessionV2State::Failed
                    ) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(1));
                }
                show(owner.records(), &mut shown);
                let receipt = owner.close(); // Close serial/reservation before file I/O.
                Ok(receipt)
            }
        }
    };
    if settings.record.is_none()
        && let Ok(receipt) = &receipt_result
    {
        write_receipt(&mut output, receipt)?;
    }
    let result = receipt_result.and_then(|r| valid_receipt(&r));
    writeln!(output, "run-result={result:?}\nadapter-original-io:").map_err(|e| e.to_string())?;
    capture
        .snapshot()
        .map_err(str::to_owned)?
        .write_text(&mut output)
        .map_err(|e| e.to_string())?;
    writeln!(output, "export=finished")
        .and_then(|()| output.flush())
        .map_err(|e| e.to_string())?;
    println!("Diagnostics saved: {path}");
    result
}
fn write_receipt(output: &mut impl Write, receipt: &RxSessionV2Receipt) -> Result<(), String> {
    writeln!(output,"receipt state={:?} frames={} stop-confirmed={} fault={:?} omitted-records={} omitted-bytes={}",receipt.state,receipt.frames,receipt.stop_confirmed,receipt.first_fault,receipt.omitted_records,receipt.omitted_bytes).map_err(|e|e.to_string())?;
    for record in &receipt.records {
        writeln!(output, "owner {record:?}").map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--help"] {
        println!("{USAGE}");
        return;
    }
    let result = options(&args).and_then(|settings| {
        if let Some(path) = settings.inspect {
            if let (Some(start), Some(limit)) = (settings.from_record, settings.limit_records) {
                inspect_page(&path, start, limit, &mut std::io::stdout().lock())
            } else {
                inspect(&path)
            }
        } else if settings.demo {
            demo(settings.archive.as_deref(), settings.record.as_deref())
        } else {
            hardware(settings)
        }
    });
    if let Err(e) = result {
        eprintln!("{e}\n{USAGE}");
        std::process::exit(1);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn output_path() -> String {
        static ATTEMPT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        std::env::temp_dir()
            .join(format!(
                "cansim-v2-cli-{}-{}.csrs",
                std::process::id(),
                ATTEMPT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ))
            .to_str()
            .unwrap()
            .to_owned()
    }
    #[test]
    fn cli_rejects_implicit_hardware_control_and_mixed_demo() {
        for args in [
            vec![],
            vec!["--port", "/dev/nope"],
            vec!["--demo", "--port", "/dev/nope"],
            vec!["--demo", "--demo"],
            vec!["--enable-control"],
            vec!["--inspect", "x", "--demo"],
            vec!["--archive", "x"],
            vec!["--record", "x"],
            vec!["--demo", "--record", "x", "--archive", "y"],
            vec!["--inspect", "x", "--record", "y"],
        ] {
            assert!(options(&args.into_iter().map(String::from).collect::<Vec<_>>()).is_err());
        }
        assert!(options(&["--demo".into()]).unwrap().demo);
    }

    #[test]
    fn page_options_are_bounded_paired_and_offline_only() {
        for args in [
            vec!["--inspect", "x", "--from-record", "0"],
            vec!["--inspect", "x", "--limit-records", "1"],
            vec![
                "--inspect",
                "x",
                "--from-record",
                "0",
                "--limit-records",
                "0",
            ],
            vec![
                "--inspect",
                "x",
                "--from-record",
                "0",
                "--limit-records",
                "257",
            ],
            vec![
                "--inspect",
                "x",
                "--from-record",
                "-1",
                "--limit-records",
                "1",
            ],
            vec!["--demo", "--from-record", "0", "--limit-records", "1"],
            vec![
                "--port",
                "/dev/not-opened",
                "--isolated-bench",
                "--servo-disconnected",
                "--diagnostics",
                "x",
                "--from-record",
                "0",
                "--limit-records",
                "1",
            ],
        ] {
            assert!(options(&args.into_iter().map(String::from).collect::<Vec<_>>()).is_err());
        }
        let args = [
            "--inspect",
            "x",
            "--from-record",
            "0",
            "--limit-records",
            "256",
        ]
        .map(String::from);
        let parsed = options(&args).unwrap();
        assert_eq!(parsed.from_record, Some(0));
        assert_eq!(parsed.limit_records, Some(256));
        assert!(USAGE.contains("--from-record"));
    }

    #[test]
    fn real_demo_writer_to_application_page_to_cli_preserves_range_and_tail_failure() {
        let path = output_path();
        demo(None, Some(&path)).unwrap();
        let full = open_rx_session_v2_archive(&path).unwrap();
        assert!(full.records.len() > 3);
        let mut output = Vec::new();
        inspect_page(&path, 1, 2, &mut output).unwrap();
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("SyntheticCFixture"));
        assert!(text.contains("Finalized; selected=2 from record=1"));
        assert!(text.contains(&format!("verified records={}", full.records.len())));
        assert!(text.contains("next=Some(3)"));
        for i in [1, 2] {
            assert!(text.contains(&format!("Record #{i}: {:?}", full.records[i])));
        }
        assert!(!text.contains("Record #0:"));
        assert!(!text.contains("Record #3:"));
        // Damage beyond this same page must change the CLI outcome, even
        // though all selected records remain intact and available to inspect.
        OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all(&[1])
            .unwrap();
        let mut output = Vec::new();
        assert!(inspect_page(&path, 1, 2, &mut output).is_err());
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("Damaged; selected=2"));
        assert!(text.contains("Capture receipt: None"));
        assert!(text.contains("Record #1:"));
    }
    #[test]
    fn actual_c_fixture_demo_runs_the_real_owner() {
        demo(None, None).unwrap();
    }

    #[test]
    fn recording_hardware_selection_still_requires_explicit_receive_preflight() {
        let args = [
            "--port",
            "/dev/not-opened",
            "--isolated-bench",
            "--servo-disconnected",
            "--diagnostics",
            "/tmp/not-created.diag",
            "--record",
            "/tmp/not-created.csrs",
        ];
        let parsed = options(&args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()).unwrap();
        assert_eq!(parsed.record.as_deref(), Some("/tmp/not-created.csrs"));
        for remove in ["--isolated-bench", "--servo-disconnected"] {
            let args = args
                .iter()
                .filter(|s| **s != remove)
                .map(|s| (*s).to_owned())
                .collect::<Vec<_>>();
            assert!(options(&args).is_err());
        }
    }

    #[test]
    fn background_recording_demo_preserves_real_prefix_and_refuses_existing_destination() {
        let path = output_path();
        let path = path.as_str();
        demo(None, Some(path)).unwrap();
        let h = open_rx_session_v2_archive(path).unwrap();
        assert_eq!(h.recovery, RxSessionV2ArchiveRecovery::Finalized);
        let s = h.summary.unwrap();
        assert_eq!(s.frames, 1);
        assert!(s.stop_confirmed);
        assert!(
            h.records
                .iter()
                .any(|r| matches!(r, RxSessionV2Record::Read { .. }))
        );
        let original = std::fs::read(path).unwrap();
        assert!(demo(None, Some(path)).is_err());
        assert_eq!(std::fs::read(path).unwrap(), original);
    }

    #[test]
    fn recording_preflight_refuses_before_factory_and_preserves_destination_context() {
        let path = output_path();
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(b"existing user artifact").unwrap();
        let opened = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let attempt = opened.clone();
        let result = recorded(
            &path,
            RxSessionV2ArchiveOrigin::LiveEsp32Gateway,
            [0x11; 16],
            move || -> Result<FixturePort, String> {
                attempt.store(true, std::sync::atomic::Ordering::Release);
                Err("must not open".into())
            },
            || 0,
            Some(Duration::from_secs(1)),
            |_| Ok(()),
        );
        assert!(!opened.load(std::sync::atomic::Ordering::Acquire));
        assert!(result.unwrap_err().contains(&path));
        assert_eq!(std::fs::read(path).unwrap(), b"existing user artifact");
    }

    #[test]
    fn source_receipt_is_observed_before_finish_and_failed_receipt_export_never_seals() {
        let path = output_path();
        let mut time = 0;
        let mut source_receipt = None;
        let result = recorded(
            &path,
            RxSessionV2ArchiveOrigin::SyntheticCFixture,
            [0x11; 16],
            || Ok(fixture_port()),
            move || {
                time += 1000;
                time
            },
            None,
            |receipt| {
                source_receipt = Some(receipt.clone());
                Err("synthetic diagnostic export failed".into())
            },
        );
        assert!(result.unwrap_err().contains("diagnostic export failed"));
        assert!(source_receipt.unwrap().stop_confirmed);
        let h = open_rx_session_v2_archive(path).unwrap();
        assert_eq!(h.recovery, RxSessionV2ArchiveRecovery::Incomplete);
        assert!(h.summary.is_none());
    }
}
