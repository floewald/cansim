//! Runnable software-only RX capture/store/reopen tracer. No ports are opened.
use cansim_application::*;
use cansim_physical::recording_size::*;
use std::time::{Duration, Instant};
#[path = "../tests/support/growing_rx_port.rs"]
mod peer;

const USAGE: &str = "growing-rx-recording demo NEW_DIRECTORY FRAMES TRACE_BYTES RUN_BYTES stop|next\n  or: inspect DIRECTORY FROM_RECORD LIMIT_1_TO_256\nSoftware-only paced synthetic peer, not a hardware/rate/soak test. Explicit byte policy; no production defaults.";
fn run(args: &[String]) -> Result<(), String> {
    if args.len() == 4 && args[0] == "inspect" {
        let page = open_growing_rx_session_v2_page(
            &args[1],
            args[2].parse::<u64>().map_err(|e| e.to_string())?,
            args[3].parse::<usize>().map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        println!(
            "{:?}: {} verified records, {} charged bytes, source={:?}, summary={:?}",
            page.recovery, page.verified_records, page.verified_bytes, page.source, page.summary
        );
        for (i, r) in page.records.iter().enumerate() {
            println!("#{} {r:?}", page.start_record + i as u64);
        }
        return Ok(());
    }
    if args.len() != 6 || args[0] != "demo" {
        return Err(USAGE.into());
    }
    let frames = args[2].parse::<u64>().map_err(|e| e.to_string())?;
    if !(1..=1_000_000).contains(&frames) {
        return Err("demo frames must be 1..1000000".into());
    }
    let behavior = match args[5].as_str() {
        "stop" => TraceLimitBehavior::StopRecording,
        "next" => TraceLimitBehavior::ContinueLinkedTrace,
        _ => return Err(USAGE.into()),
    };
    let policy = RecordingSizePolicy::new(
        args[3].parse::<u64>().map_err(|e| e.to_string())?,
        args[4].parse::<u64>().map_err(|e| e.to_string())?,
        behavior,
    )
    .map_err(|e| e.to_string())?;
    let sink = GrowingRxSessionV2Recording::create(
        &args[1],
        [0x47; 16],
        RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        policy,
    )
    .map_err(|e| e.to_string())?;
    let recorder = RxSessionV2RecorderWorker::start_growing(64, sink)?;
    let port = peer::Port::new(frames, false, recorder.handle());
    let registry = ConnectionReservationRegistry::new(1).map_err(|e| e.to_string())?;
    let mut owner = BackgroundRxSessionV2Owner::start_growing_recorded(
        &registry,
        ConnectionReservationTarget::ExclusiveFallback,
        peer::settings(),
        recorder,
        || Ok(port),
        peer::clock(),
    )?;
    let handle = owner.handle();
    println!(
        "SYNTHETIC RX: {frames} frames; trace/run limits {}/{}, {behavior:?}",
        policy.max_trace_bytes(),
        policy.max_run_bytes()
    );
    let mut last = Instant::now();
    loop {
        let s = handle.snapshot()?;
        if s.frames >= frames || s.closed {
            break;
        }
        if last.elapsed() >= Duration::from_secs(2) {
            println!(
                "frames={} journal={} display={} recording={:?}",
                s.frames,
                s.total_records,
                s.retained_records,
                owner.recording_handle().unwrap().snapshot()?
            );
            last = Instant::now();
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let source = owner.stop()?.ok_or("source receipt missing")?;
    println!("Source closed: {source:?}");
    let saved = owner.finish_recording()?;
    println!("Recording: {saved:?}");
    let page = open_growing_rx_session_v2_page(
        &args[1],
        handle.snapshot()?.total_records.saturating_sub(1),
        1,
    )
    .map_err(|e| e.to_string())?;
    println!(
        "Reopened: {:?}, {} records, last page={}, summary={:?}",
        page.recovery,
        page.verified_records,
        page.records.len(),
        page.summary
    );
    if !source.stop_confirmed || source.frames != frames {
        return Err("synthetic capture did not complete".into());
    }
    if saved.first_failure.is_some() {
        return Err("recording failed".into());
    }
    Ok(())
}
fn main() {
    if let Err(e) = run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
