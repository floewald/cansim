//! Bounded, nonblocking handoff to a separately owned streaming writer.
use crate::{RxSessionV3Record, RxSessionV3Summary};
use cansim_recording_local::{
    RxSessionV3StreamAppendOutcome, RxSessionV3StreamCommitment, RxSessionV3StreamProducer,
    RxSessionV3StreamWriter,
};
use std::{
    sync::{
        Arc, Mutex,
        mpsc::{self, SyncSender},
    },
    thread,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV3RecorderSnapshot {
    pub submitted: u64,
    pub acknowledged: u64,
    pub accepting: bool,
    pub finished: bool,
    pub closed: bool,
    pub first_failure: Option<String>,
    pub limit_reached: bool,
}
impl Default for RxSessionV3RecorderSnapshot {
    fn default() -> Self {
        Self {
            submitted: 0,
            acknowledged: 0,
            accepting: true,
            finished: false,
            closed: false,
            first_failure: None,
            limit_reached: false,
        }
    }
}
pub(crate) type RecorderStatus = Arc<Mutex<RxSessionV3RecorderSnapshot>>;
enum Message {
    Record(RxSessionV3Record),
}
pub(crate) struct RxSessionV3RecorderWorker {
    tx: Option<SyncSender<Message>>,
    producer: Option<RxSessionV3StreamProducer>,
    status: RecorderStatus,
    terminal: Arc<Mutex<Option<RxSessionV3StreamCommitment>>>,
}
fn fail(status: &RecorderStatus, reason: String) {
    if let Ok(mut s) = status.lock() {
        s.accepting = false;
        s.first_failure
            .get_or_insert(reason.chars().take(256).collect());
    }
}
pub(crate) trait StreamSink: Send + 'static {
    fn append(
        &mut self,
        record: &RxSessionV3Record,
    ) -> std::io::Result<RxSessionV3StreamAppendOutcome>;
    fn finish(&mut self, commitment: RxSessionV3StreamCommitment) -> std::io::Result<()>;
}
impl StreamSink for RxSessionV3StreamWriter {
    fn append(
        &mut self,
        record: &RxSessionV3Record,
    ) -> std::io::Result<RxSessionV3StreamAppendOutcome> {
        RxSessionV3StreamWriter::append(self, record)
    }
    fn finish(&mut self, commitment: RxSessionV3StreamCommitment) -> std::io::Result<()> {
        RxSessionV3StreamWriter::finish(self, commitment)
    }
}
impl RxSessionV3RecorderWorker {
    pub fn start(writer: RxSessionV3StreamWriter, status: RecorderStatus) -> Result<Self, String> {
        let producer = writer.producer().map_err(|e| e.to_string())?;
        Self::start_sink(writer, producer, status)
    }
    pub(crate) fn start_sink(
        mut writer: impl StreamSink,
        producer: RxSessionV3StreamProducer,
        status: RecorderStatus,
    ) -> Result<Self, String> {
        let (tx, rx) = mpsc::sync_channel(256);
        let shared = status.clone();
        let terminal = Arc::new(Mutex::new(None::<RxSessionV3StreamCommitment>));
        let worker_terminal = terminal.clone();
        thread::Builder::new()
            .name("cansim-wire3-storage".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    while let Ok(message) = rx.recv() {
                        match message {
                            Message::Record(record) => match writer.append(&record) {
                                Ok(RxSessionV3StreamAppendOutcome::Persisted { .. }) => {
                                    if let Ok(mut s) = shared.lock() {
                                        s.acknowledged += 1;
                                    }
                                }
                                Ok(RxSessionV3StreamAppendOutcome::LimitReached) => {
                                    if let Ok(mut s) = shared.lock() {
                                        s.limit_reached = true;
                                        s.accepting = false;
                                    }
                                    break;
                                }
                                Err(e) => {
                                    fail(&shared, e.to_string());
                                    break;
                                }
                            },
                        }
                    }
                    let ready = shared.lock().is_ok_and(|s| {
                        s.first_failure.is_none()
                            && !s.limit_reached
                            && s.submitted == s.acknowledged
                    });
                    if ready
                        && let Ok(mut terminal) = worker_terminal.lock()
                        && let Some(commitment) = terminal.take()
                    {
                        match writer.finish(commitment) {
                            Ok(()) => {
                                if let Ok(mut s) = shared.lock() {
                                    s.finished = true;
                                }
                            }
                            Err(e) => fail(&shared, e.to_string()),
                        }
                    }
                }));
                if result.is_err() {
                    fail(
                        &shared,
                        "recording worker panicked; storage outcome uncertain".into(),
                    );
                }
                if let Ok(mut s) = shared.lock() {
                    s.accepting = false;
                    s.closed = true;
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            tx: Some(tx),
            producer: Some(producer),
            status,
            terminal,
        })
    }
    pub fn submit(&mut self, record: &RxSessionV3Record) {
        if self.tx.is_none() {
            return;
        }
        if self.status.lock().map_or(true, |s| !s.accepting) {
            self.tx.take();
            self.producer.take();
            return;
        }
        if let Err(e) = self
            .producer
            .as_mut()
            .expect("producer with sender")
            .observe(record)
        {
            fail(&self.status, e.to_string());
            self.tx.take();
            self.producer.take();
            return;
        }
        // Short status lock orders queue admission before acknowledgement; no I/O under it.
        let accepted = if let Ok(mut s) = self.status.lock() {
            if !s.accepting {
                false
            } else if self
                .tx
                .as_ref()
                .unwrap()
                .try_send(Message::Record(record.clone()))
                .is_ok()
            {
                s.submitted += 1;
                true
            } else {
                s.accepting = false;
                s.first_failure
                    .get_or_insert_with(|| "recording queue full or unavailable".into());
                false
            }
        } else {
            false
        };
        if !accepted {
            self.tx.take();
            self.producer.take();
        }
    }
    pub fn finish(&mut self, summary: RxSessionV3Summary) {
        let Some(producer) = self.producer.take() else {
            self.tx.take();
            return;
        };
        match producer.close(summary) {
            Ok(commitment) => {
                if let Ok(mut status) = self.status.lock() {
                    if status.first_failure.is_none() && !status.limit_reached {
                        if let Ok(mut terminal) = self.terminal.lock() {
                            *terminal = Some(commitment);
                        } else {
                            status.first_failure.get_or_insert_with(|| {
                                "recording terminal state unavailable".into()
                            });
                        }
                    }
                    status.accepting = false;
                }
            }
            Err(e) => fail(&self.status, e.to_string()),
        }
        // Dropping the only sender is the ordered drain barrier, even when full.
        self.tx.take();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_physical::{
        HostReceiptTimeUs,
        session_v3_recording::{RxSessionV3ArchiveOrigin, RxSessionV3ArchiveSource},
    };
    use std::{
        sync::mpsc,
        time::{Duration, Instant},
    };
    struct Blocked {
        writer: RxSessionV3StreamWriter,
        entered: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
    }
    impl StreamSink for Blocked {
        fn append(
            &mut self,
            r: &RxSessionV3Record,
        ) -> std::io::Result<RxSessionV3StreamAppendOutcome> {
            self.entered.send(()).unwrap();
            self.release.recv().unwrap();
            self.writer.append(r)
        }
        fn finish(&mut self, c: RxSessionV3StreamCommitment) -> std::io::Result<()> {
            self.writer.finish(c)
        }
    }
    #[test]
    fn blocked_writer_never_blocks_source_or_reports_clean_finish_on_queue_full() {
        let path = std::env::temp_dir().join(format!(
            "wire3-blocked-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let writer = RxSessionV3StreamWriter::create(
            &path,
            [5; 16],
            RxSessionV3ArchiveSource {
                origin: RxSessionV3ArchiveOrigin::SyntheticCFixture,
                adapter: 1,
                channel: 0,
            },
            1_000_000,
        )
        .unwrap();
        let producer = writer.producer().unwrap();
        let (entered, ready) = mpsc::channel();
        let (resume, release) = mpsc::channel();
        let status = Arc::new(Mutex::new(RxSessionV3RecorderSnapshot::default()));
        let mut worker = RxSessionV3RecorderWorker::start_sink(
            Blocked {
                writer,
                entered,
                release,
            },
            producer,
            status.clone(),
        )
        .unwrap();
        let record = RxSessionV3Record::Read {
            at: HostReceiptTimeUs::new(1),
            bytes: vec![0x55],
        };
        worker.submit(&record);
        ready.recv_timeout(Duration::from_secs(1)).unwrap();
        let start = Instant::now();
        for _ in 0..257 {
            worker.submit(&record);
        }
        assert!(start.elapsed() < Duration::from_secs(1));
        let state = status.lock().unwrap().clone();
        assert!(!state.accepting);
        assert!(!state.finished);
        assert!(state.first_failure.unwrap().contains("queue full"));
        drop(worker); // no join; source closure is independent of the blocked storage call.
        resume.send(()).unwrap();
        // Release each already-admitted record so the detached worker can exit.
        for _ in 0..256 {
            if ready.recv_timeout(Duration::from_millis(20)).is_ok() {
                resume.send(()).unwrap();
            } else {
                break;
            }
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        while !status.lock().unwrap().closed {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(!status.lock().unwrap().finished);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("pending"));
    }
    #[test]
    fn finish_with_full_queue_waits_off_thread_then_finalizes() {
        let path = std::env::temp_dir().join(format!(
            "wire3-full-finish-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let writer = RxSessionV3StreamWriter::create(
            &path,
            [6; 16],
            RxSessionV3ArchiveSource {
                origin: RxSessionV3ArchiveOrigin::SyntheticCFixture,
                adapter: 1,
                channel: 0,
            },
            1_000_000,
        )
        .unwrap();
        let producer = writer.producer().unwrap();
        let (entered, ready) = mpsc::channel();
        let (resume, release) = mpsc::channel();
        let status = Arc::new(Mutex::new(RxSessionV3RecorderSnapshot::default()));
        let mut worker = RxSessionV3RecorderWorker::start_sink(
            Blocked {
                writer,
                entered,
                release,
            },
            producer,
            status.clone(),
        )
        .unwrap();
        let record = RxSessionV3Record::Read {
            at: HostReceiptTimeUs::new(1),
            bytes: vec![0x55],
        };
        worker.submit(&record);
        ready.recv_timeout(Duration::from_secs(1)).unwrap();
        for _ in 0..256 {
            worker.submit(&record);
        }
        assert_eq!(status.lock().unwrap().submitted, 257);
        let summary = RxSessionV3Summary {
            state: crate::RxSessionV3State::Capturing,
            selected_profile: cansim_physical::gateway_capabilities_v3::GatewayCapabilitiesV3 {
                nominal_bitrate_bps: 500000,
                supports_classic_can: true,
                supports_can_fd: true,
                data_bitrate_bps: Some(2000000),
            },
            stop_confirmed: false,
            frames: 0,
            first_fault: None,
        };
        let start = Instant::now();
        worker.finish(summary);
        assert!(start.elapsed() < Duration::from_secs(1));
        assert!(status.lock().unwrap().first_failure.is_none());
        resume.send(()).unwrap();
        for _ in 0..256 {
            ready.recv_timeout(Duration::from_secs(2)).unwrap();
            resume.send(()).unwrap();
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        while !status.lock().unwrap().closed {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(2));
        }
        let final_status = status.lock().unwrap().clone();
        assert!(final_status.finished, "{final_status:?}");
        assert_eq!(final_status.submitted, final_status.acknowledged);
        std::fs::remove_file(path).unwrap();
    }
}
