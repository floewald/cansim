//! Software-only recording workload. Host elapsed time is a measurement, not
//! simulated CAN time, a physical rate guarantee or a long-duration soak.
use cansim_application::*;
use cansim_physical::recording_size::*;
use cansim_recording_local::{
    SegmentedPrefixRecovery, SegmentedRecordProducer, SegmentedTerminalCommitment,
};
use std::{
    path::Path,
    time::{Duration, Instant},
};
#[path = "../tests/support/growing_rx_port.rs"]
#[allow(dead_code)] // The shared correctness-demo constructor remains paced.
mod peer;

const TRACE_BYTES: u64 = 32768;
const RUN_BYTES: u64 = 64 * 1024 * 1024;
const USAGE: &str = "recording-load NEW_DIRECTORY FRAMES_1_TO_20000 BURST_1_TO_32 QUEUE_8_TO_256 APPEND_DELAY_MS_0_TO_100 BURST_INTERVAL_MS_0_TO_1000\nSynthetic disk-independent RX; fixed 32KiB linked traces / 64MiB total. No hardware, Settings change or CAN-rate/soak guarantee.";

#[derive(Debug)]
struct Config {
    frames: u64,
    burst: usize,
    queue: usize,
    append_delay: Duration,
    burst_interval: Duration,
}
impl Config {
    fn parse(args: &[String]) -> Result<Self, String> {
        if args.len() != 6 {
            return Err(USAGE.into());
        }
        let number = |i: usize| args[i].parse::<u64>().map_err(|_| USAGE.to_owned());
        let (frames, burst, queue, delay) = (number(1)?, number(2)?, number(3)?, number(4)?);
        let interval = number(5)?;
        if !(1..=20000).contains(&frames)
            || !(1..=32).contains(&burst)
            || !(8..=256).contains(&queue)
            || delay > 100
            || interval > 1000
        {
            return Err(USAGE.into());
        }
        Ok(Self {
            frames,
            burst: burst as usize,
            queue: queue as usize,
            append_delay: Duration::from_millis(delay),
            burst_interval: Duration::from_millis(interval),
        })
    }
}

struct DelayedSink {
    inner: GrowingRxSessionV2Recording,
    delay: Duration,
}
impl RxSessionV2RecordingSink for DelayedSink {
    fn source(&self) -> Option<RxSessionV2ArchiveSource> {
        self.inner.source()
    }
    fn is_fresh(&self) -> bool {
        self.inner.is_fresh()
    }
    fn growing_producer(&self) -> Result<Option<SegmentedRecordProducer>, String> {
        self.inner.growing_producer()
    }
    fn recording_limit(&self) -> Option<RecordingSizeStopReason> {
        self.inner.recording_limit()
    }
    fn append(&mut self, record: &RxSessionV2Record) -> Result<(), String> {
        // Intentional host disk-latency experiment, not simulation time. Nothing
        // in the producer consults this delay or waits for acknowledgement.
        if !self.delay.is_zero() {
            std::thread::sleep(self.delay);
        }
        self.inner.append(record)
    }
    fn finish(&mut self, receipt: &RxSessionV2Receipt) -> Result<(), String> {
        self.inner.finish(receipt)
    }
    fn finish_growing(&mut self, terminal: SegmentedTerminalCommitment) -> Result<(), String> {
        self.inner.finish_growing(terminal)
    }
}
#[derive(Debug)]
struct PageMeasurement {
    from: u64,
    returned: usize,
    elapsed: Duration,
}
#[derive(Debug)]
struct Report {
    source: RxSessionV2Summary,
    journal_records: u64,
    sampled_display_max: usize,
    sampled_backlog_max: usize,
    receive_and_stop: Duration,
    finish: Duration,
    recording: RxSessionV2RecorderSnapshot,
    finish_error: Option<String>,
    recovery: SegmentedPrefixRecovery,
    reopened_records: u64,
    charged_bytes: u64,
    reopened_summary: Option<RxSessionV2Summary>,
    pages: Vec<PageMeasurement>,
    deadline_reached: bool,
}
impl Report {
    fn complete(&self, config: &Config) -> bool {
        !self.deadline_reached
            && self.source.stop_confirmed
            && self.source.first_fault.is_none()
            && self.source.frames == config.frames
            && self.source.omitted_records == 0
            && self.source.omitted_bytes == 0
            && self.recording.finished
            && self.recording.first_failure.is_none()
            && self.recording.limit_reason.is_none()
            && self.finish_error.is_none()
            && self.recording.submitted == self.recording.acknowledged
            && self.recording.acknowledged as u64 == self.journal_records
            && self.reopened_records == self.journal_records
            && self.recovery == SegmentedPrefixRecovery::Finalized
            && self.reopened_summary.as_ref() == Some(&self.source)
    }
}
fn measure(path: &Path, config: &Config) -> Result<Report, String> {
    let port = peer::Port::independent(config.frames, config.burst, config.burst_interval)?;
    let inner = GrowingRxSessionV2Recording::create(
        path,
        [0x4c; 16],
        RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        },
        RecordingSizePolicy::new(
            TRACE_BYTES,
            RUN_BYTES,
            TraceLimitBehavior::ContinueLinkedTrace,
        )
        .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let recorder = RxSessionV2RecorderWorker::start_growing(
        config.queue,
        DelayedSink {
            inner,
            delay: config.append_delay,
        },
    )?;
    let storage = recorder.handle();
    let registry = ConnectionReservationRegistry::new(1).map_err(|e| e.to_string())?;
    let started = Instant::now();
    let mut owner = BackgroundRxSessionV2Owner::start_growing_recorded(
        &registry,
        ConnectionReservationTarget::ExclusiveFallback,
        peer::settings(),
        recorder,
        || Ok(port),
        peer::clock(),
    )?;
    let handle = owner.handle();
    let mut display_max = 0;
    let mut backlog_max = 0;
    let deadline_reached = loop {
        let s = handle.snapshot()?;
        let r = storage.snapshot()?;
        display_max = display_max.max(s.retained_records);
        backlog_max = backlog_max.max(r.submitted.saturating_sub(r.acknowledged));
        if s.closed || s.frames >= config.frames {
            break false;
        }
        // Host scheduling guard, not simulated duration or a performance target.
        if started.elapsed() >= Duration::from_secs(120) {
            break true;
        }
        std::thread::sleep(Duration::from_millis(2));
    };
    let source = if deadline_reached {
        owner.close()
    } else {
        owner.stop()
    }?
    .ok_or("source summary unavailable")?;
    let receive_and_stop = started.elapsed();
    let journal_records = handle.snapshot()?.total_records;
    // Close/source join first, including failure: optional slow disk is never
    // allowed to own the source reservation through its storage join.
    let released = registry
        .claim(
            ConnectionReservationTarget::ExclusiveFallback,
            "load probe after source close",
        )
        .map_err(|e| e.to_string())?;
    drop(released);
    let finish_started = Instant::now();
    let (recording, finish_error) = match owner.finish_recording() {
        Ok(r) => (r, None),
        Err(e) => {
            // A latched writer failure is also returned by close. Join it but
            // retain the passive snapshot so expected overflow cannot suppress
            // healthy source counts and the independently reopened prefix.
            let _ = owner.close_recording();
            (storage.snapshot()?, Some(e))
        }
    };
    let finish = finish_started.elapsed();
    let scan_started = Instant::now();
    let first = open_growing_rx_session_v2_page(path, 0, 128).map_err(|e| e.to_string())?;
    let mut pages = vec![PageMeasurement {
        from: 0,
        returned: first.records.len(),
        elapsed: scan_started.elapsed(),
    }];
    for from in [
        first.verified_records / 2,
        first.verified_records.saturating_sub(128),
    ] {
        let scan_started = Instant::now();
        let page = open_growing_rx_session_v2_page(path, from, 128).map_err(|e| e.to_string())?;
        if page.verified_records != first.verified_records
            || page.journal_crc != first.journal_crc
            || page.recovery != first.recovery
            || page.summary != first.summary
            || page.run_id != first.run_id
        {
            return Err("recording changed between sequential measurement scans".into());
        }
        pages.push(PageMeasurement {
            from,
            returned: page.records.len(),
            elapsed: scan_started.elapsed(),
        });
    }
    Ok(Report {
        source,
        journal_records,
        sampled_display_max: display_max,
        sampled_backlog_max: backlog_max,
        receive_and_stop,
        finish,
        recording,
        finish_error,
        recovery: first.recovery,
        reopened_records: first.verified_records,
        charged_bytes: first.verified_bytes,
        reopened_summary: first.summary,
        pages,
        deadline_reached,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    struct Temp(std::path::PathBuf);
    impl Temp {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            for _ in 0..128 {
                let path = std::env::temp_dir().join(format!(
                    "cansim-load-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match std::fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                    Err(e) => panic!("{e}"),
                }
            }
            panic!("unique test directory unavailable");
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
    fn args(frames: &str, burst: &str, queue: &str, delay: &str) -> Vec<String> {
        ["unused-new-directory", frames, burst, queue, delay, "0"]
            .map(str::to_owned)
            .to_vec()
    }
    #[test]
    fn bounded_controls_validate_before_output_creation() {
        let c = Config::parse(&args("20000", "32", "256", "100")).unwrap();
        assert_eq!(
            (c.frames, c.burst, c.queue, c.append_delay.as_millis()),
            (20000, 32, 256, 100)
        );
        for a in [
            args("0", "1", "64", "0"),
            args("20001", "1", "64", "0"),
            args("10", "0", "64", "0"),
            args("10", "33", "64", "0"),
            args("10", "1", "7", "0"),
            args("10", "1", "257", "0"),
            args("10", "1", "64", "101"),
            args("no", "1", "64", "0"),
        ] {
            assert!(Config::parse(&a).is_err());
        }
        assert!(Config::parse(&[]).is_err());
        assert!(peer::Port::independent(0, 1, Duration::ZERO).is_err());
        assert!(peer::Port::independent(10, 33, Duration::ZERO).is_err());
        let mut invalid_interval = args("10", "1", "64", "0");
        invalid_interval[5] = "1001".into();
        assert!(Config::parse(&invalid_interval).is_err());
    }
    #[test]
    fn independent_bursts_roundtrip_short_last_burst_and_keep_evidence_distinct() {
        for burst in [1, 32] {
            let f = Temp::new();
            let config = Config::parse(&args("65", &burst.to_string(), "256", "0")).unwrap();
            let path = f.0.join("run");
            let mut report = measure(&path, &config).unwrap();
            assert!(report.complete(&config), "{report:?}");
            assert!(report.sampled_display_max <= 2);
            assert!(report.sampled_backlog_max <= config.queue + 1);
            assert_eq!(report.pages.len(), 3);
            assert!(
                report
                    .pages
                    .iter()
                    .all(|p| p.returned <= 128 && p.from <= report.reopened_records)
            );
            assert!(path.join("segment-00000000000000000000.csrg").exists());
            assert!(
                measure(&path, &config).is_err(),
                "existing evidence cannot be overwritten"
            );
            // Source success alone cannot certify a saved trace. Each nearest
            // invalid report must remain incomplete without changing source.
            report.recording.first_failure = Some("injected classification near miss".into());
            assert!(!report.complete(&config));
            assert!(report.source.stop_confirmed);
            report.recording.first_failure = None;
            report.reopened_summary = None;
            assert!(!report.complete(&config));
        }
    }

    #[test]
    fn delayed_overflow_still_returns_healthy_source_and_incomplete_prefix_report() {
        let f = Temp::new();
        let config = Config::parse(&args("300", "32", "8", "100")).unwrap();
        // This is an intentionally delayed host sink workload, not a virtual
        // timing assertion or target latency. The existing blocked-storage
        // contract test proves overflow ordering with a scheduling barrier.
        let report = measure(&f.0.join("run"), &config).unwrap();
        assert!(report.source.stop_confirmed && report.source.first_fault.is_none());
        assert_eq!(report.source.frames, 300);
        assert_eq!(
            (report.source.omitted_records, report.source.omitted_bytes),
            (0, 0)
        );
        assert_eq!(report.source.state, RxSessionV2State::Stopped);
        assert!(
            report
                .recording
                .first_failure
                .as_deref()
                .is_some_and(|e| e.contains("queue full"))
        );
        assert!(report.finish_error.is_some());
        assert!(!report.complete(&config));
        assert_eq!(
            report.reopened_records,
            report.recording.acknowledged as u64
        );
        assert!(report.reopened_records < report.journal_records);
        assert_eq!(report.recovery, SegmentedPrefixRecovery::Incomplete);
        assert!(report.reopened_summary.is_none());
    }
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let result = Config::parse(&args).and_then(|config| {
        println!("SYNTHETIC DISK-INDEPENDENT RX: {config:?}; trace/run byte budgets={TRACE_BYTES}/{RUN_BYTES}; minimum burst interval, no catch-up; no hardware or physical CAN-rate claim");
        let report = measure(Path::new(&args[0]), &config)?;
        println!("Source: {:?}; original_records={}; receive_and_stop_ms={:.3}; deadline_reached={}", report.source, report.journal_records, report.receive_and_stop.as_secs_f64() * 1000.0, report.deadline_reached);
        println!("Recording: {:?}; finish_ms={:.3}; finish_error={:?}", report.recording, report.finish.as_secs_f64() * 1000.0, report.finish_error);
        println!("Sampled maxima (not exact peaks/RSS): display={}, submitted-minus-acknowledged={}", report.sampled_display_max, report.sampled_backlog_max);
        println!("Reopen: {:?}; records={}; charged_bytes={}; source_summary={:?}", report.recovery, report.reopened_records, report.charged_bytes, report.reopened_summary);
        for page in &report.pages { println!("Full-prefix scan: from={}, returned={}, ms={:.3}", page.from, page.returned, page.elapsed.as_secs_f64() * 1000.0); }
        if report.complete(&config) { println!("COMPLETE: source and saved/reopened evidence agree"); Ok(()) }
        else { Err("INCOMPLETE workload; source and recording outcomes above are independent; artifacts retained".into()) }
    });
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
