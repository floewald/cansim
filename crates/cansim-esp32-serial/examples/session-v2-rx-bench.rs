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
const USAGE: &str = "session-v2-rx-bench --demo [--archive NEW_FILE | --record NEW_FILE]\n  or: --inspect FILE (offline archive/stream)\n  or: --port ENDPOINT --isolated-bench --servo-disconnected --diagnostics NEW_FILE [--seconds 1..30]\nExplicit session-v2 only, Classic CAN 500000 bit/s; no Arm or CAN command.\nRequires matching v2 RX gateway firmware. Existing v1 images will not work.\nDiagnostics are a bounded original-I/O prefix, NOT a canonical recording.\n--archive exports after close; --record appends during the synthetic demo. Both are finite; hardware recording integration is not enabled here.";
#[derive(Debug, PartialEq, Eq)]
struct Options {
    demo: bool,
    port: Option<String>,
    diagnostics: Option<String>,
    seconds: u64,
    archive: Option<String>,
    record: Option<String>,
    inspect: Option<String>,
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
        if seen.len() != 1 || !valid(path) {
            return Err("--inspect requires only one bounded archive path".into());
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
        || settings.record.is_some()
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
fn demo(archive: Option<&str>, record: Option<&str>) -> Result<(), String> {
    println!("SYNTHETIC DEMO — actual C runtime request/reply fixture; no device opened");
    // Storage preflight precedes owner creation. A refused append returns at
    // once: dropping the owner releases its port, without an invented Stop.
    let mut recording = record
        .map(|path| {
            RxSessionV2Recording::create(
                path,
                RxSessionV2ArchiveSource {
                    origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
                    adapter: 1,
                    channel: 0,
                },
            )
        })
        .transpose()
        .map_err(|e| e.to_string())?;
    let f = fixture();
    let port = FixturePort {
        script: VecDeque::from([
            (f["write.0"].clone(), f["read.0"].clone()),
            (
                f["write.1"].clone(),
                [f["read.1"].clone(), f["read.2"].clone()].concat(),
            ),
            (f["write.2"].clone(), f["read.3"].clone()),
        ]),
        ready: VecDeque::new(),
    };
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
    record_new(&mut recording, owner.records())?;
    for _ in 0..100 {
        owner.poll();
        record_new(&mut recording, owner.records())?;
        show(owner.records(), &mut shown);
        if owner.state() == RxSessionV2State::Capturing && owner.frames() > 0 {
            owner.request_stop();
            record_new(&mut recording, owner.records())?;
        }
        if matches!(
            owner.state(),
            RxSessionV2State::Stopped | RxSessionV2State::Failed
        ) {
            break;
        }
    }
    let receipt = owner.close();
    if let Some(recording) = &mut recording {
        recording.finish(&receipt).map_err(|e| e.to_string())?;
        println!(
            "Finite synthetic stream recorded: {} entries (no hardware/throughput claim)",
            recording.acknowledged_records()
        );
    }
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
fn record_new(
    recording: &mut Option<RxSessionV2Recording>,
    records: &[RxSessionV2Record],
) -> Result<(), String> {
    if let Some(recording) = recording {
        for record in &records[recording.acknowledged_records()..] {
            recording.append(record).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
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
    writeln!(output,"cansim-session-v2-rx-diagnostic-v1\nprotocol=session-v2 recording=none export=pending no-crash-durability\nselected-port={:?} adapter=1 channel=0 classic-bitrate=500000",settings.port).and_then(|()|output.flush()).map_err(|e|e.to_string())?;
    let capture = DiagnosticCapture::new(CaptureLimits::new(8192, 262144, 45_000_000).unwrap());
    let registry = ConnectionReservationRegistry::new(1).map_err(|e| e.to_string())?;
    let start = Instant::now();
    let port = settings.port.as_ref().unwrap();
    println!("Selected {port}: SESSION V2 / RECEIVE ONLY / Classic 500000 bit/s / no CAN commands");
    let opened = RxSessionV2Owner::open(
        &registry,
        nonce(),
        500000,
        RxSessionV2Limits::default(),
        || open_session_v2_rx_explicit(port).map(|p| p.with_diagnostics(capture.clone())),
        move || u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX),
    );
    let result = match opened {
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
            writeln!(output,"receipt state={:?} frames={} stop-confirmed={} fault={:?} omitted-records={} omitted-bytes={}",receipt.state,receipt.frames,receipt.stop_confirmed,receipt.first_fault,receipt.omitted_records,receipt.omitted_bytes).map_err(|e|e.to_string())?;
            for record in &receipt.records {
                writeln!(output, "owner {record:?}").map_err(|e| e.to_string())?;
            }
            valid_receipt(&receipt)
        }
    };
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
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--help"] {
        println!("{USAGE}");
        return;
    }
    let result = options(&args).and_then(|settings| {
        if let Some(path) = settings.inspect {
            inspect(&path)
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
    fn actual_c_fixture_demo_runs_the_real_owner() {
        demo(None, None).unwrap();
    }
}
