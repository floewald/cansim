use cansim_application::{
    BackgroundPhysicalRecordingOwner, BackgroundRecordingError, MAX_BACKGROUND_RECORDING_BATCH,
    PhysicalRecordingSource, PhysicalRecordingSourceError, PhysicalStreamCaptureFailureKind,
    PhysicalStreamCaptureState, PhysicalStreamSourceFailure, RecordingStorageSettings,
    development_physical_motor_bench_events,
};
use cansim_core::AdapterId;
use cansim_physical::{
    HostReceiptTimeUs, PhysicalChannelId, PhysicalGatewayEvent, PhysicalHistorySource,
};
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
    mpsc,
};
use std::time::Duration;

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(std::env::temp_dir().join(format!(
                "cansim-background-{}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            )))
    }
    fn settings(&self) -> RecordingStorageSettings {
        RecordingStorageSettings::resolve(self.0.clone(), None).unwrap()
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn source_label() -> PhysicalHistorySource {
    PhysicalHistorySource::FakeGatewayTest {
        adapter: AdapterId::new(1),
        channel: PhysicalChannelId::new(0),
    }
}
enum Input {
    Batch(Vec<PhysicalGatewayEvent>),
    Fail,
    Panic,
}
struct Source {
    input: mpsc::Receiver<Input>,
    entered: mpsc::Sender<()>,
    closed: Arc<AtomicBool>,
    closing: Option<mpsc::Sender<()>>,
    release_close: Option<mpsc::Receiver<()>>,
    panic_on_close: bool,
}
impl PhysicalRecordingSource for Source {
    fn poll(
        &mut self,
        _time: HostReceiptTimeUs,
    ) -> Result<Vec<PhysicalGatewayEvent>, PhysicalRecordingSourceError> {
        let _ = self.entered.send(());
        match self.input.recv_timeout(Duration::from_millis(10)) {
            Ok(Input::Batch(events)) => Ok(events),
            Ok(Input::Fail) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                Err(PhysicalRecordingSourceError::new(
                    PhysicalStreamSourceFailure::Read,
                    "synthetic unplug",
                ))
            }
            Ok(Input::Panic) => panic!("synthetic source panic"),
            Err(mpsc::RecvTimeoutError::Timeout) => Ok(Vec::new()),
        }
    }
}
impl Drop for Source {
    fn drop(&mut self) {
        if let Some(closing) = self.closing.take() {
            let _ = closing.send(());
        }
        if let Some(release) = self.release_close.take() {
            release.recv_timeout(Duration::from_secs(5)).unwrap();
        }
        self.closed.store(true, Ordering::SeqCst);
        assert!(!self.panic_on_close, "synthetic source close panic");
    }
}
fn source() -> (
    Source,
    mpsc::Sender<Input>,
    mpsc::Receiver<()>,
    Arc<AtomicBool>,
) {
    let (input_tx, input_rx) = mpsc::channel();
    let (entered_tx, entered_rx) = mpsc::channel();
    let closed = Arc::new(AtomicBool::new(false));
    (
        Source {
            input: input_rx,
            entered: entered_tx,
            closed: closed.clone(),
            closing: None,
            release_close: None,
            panic_on_close: false,
        },
        input_tx,
        entered_rx,
        closed,
    )
}
fn entered(rx: &mpsc::Receiver<()>) {
    rx.recv_timeout(Duration::from_secs(5)).unwrap();
}

#[test]
fn background_intake_runs_without_ui_polls_and_stop_closes_before_finalize() {
    let dir = Directory::new();
    let mut owner = BackgroundPhysicalRecordingOwner::new("background").unwrap();
    let (source, input, poll, closed) = source();
    let events = development_physical_motor_bench_events().to_vec();
    input.send(Input::Batch(events.clone())).unwrap();
    let started = owner
        .start(&dir.settings(), source_label(), || Ok(source))
        .unwrap();
    let id = started.recording.id();
    assert!(started.worker_join_pending);
    assert!(
        owner.finish(id).is_err(),
        "finish-from-Capturing must not bypass the source owner"
    );
    entered(&poll);
    // The next source poll can occur only after the whole returned batch was
    // persisted. No status/UI call is needed to drive that progress.
    entered(&poll);
    let health = owner.status(id).unwrap();
    assert_eq!(health.recording.health().coordinator.sink_accepted_facts, 4);
    assert!(owner.reopen(id).is_err());
    assert!(
        owner
            .start::<Source>(&dir.settings(), source_label(), || panic!(
                "duplicate must not open a source"
            ))
            .is_err()
    );
    let stopped = owner.stop(id).unwrap();
    assert!(closed.load(Ordering::SeqCst));
    assert!(!stopped.worker_join_pending);
    assert_eq!(
        stopped.recording.health().state,
        PhysicalStreamCaptureState::Stopped
    );
    let prefix = owner.reopen(id).unwrap();
    assert_eq!(
        prefix
            .facts()
            .iter()
            .map(|fact| fact.event().clone())
            .collect::<Vec<_>>(),
        events
    );
    assert!(prefix.current_values().is_none());
    owner.finish(id).unwrap();
    assert_eq!(
        owner.status(id).unwrap().recording.health().state,
        PhysicalStreamCaptureState::Finalized
    );
    assert_eq!(owner.reopen(id).unwrap().facts().len(), 4);
}

#[test]
fn failed_health_does_not_release_a_source_lease_or_allow_replacement() {
    let dir = Directory::new();
    let mut owner = BackgroundPhysicalRecordingOwner::new("failure").unwrap();
    let (mut source, input, poll, closed) = source();
    let (closing_tx, closing_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    source.closing = Some(closing_tx);
    source.release_close = Some(release_rx);
    input
        .send(Input::Batch(vec![
            development_physical_motor_bench_events()[1].clone(),
        ]))
        .unwrap();
    let started = owner
        .start(&dir.settings(), source_label(), || Ok(source))
        .unwrap();
    let id = started.recording.id();
    entered(&poll);
    entered(&poll);
    input.send(Input::Fail).unwrap();
    closing_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let failed = owner.status(id).unwrap();
    assert_eq!(
        failed.recording.health().state,
        PhysicalStreamCaptureState::Failed
    );
    assert_eq!(failed.source_failure.unwrap().detail(), "synthetic unplug");
    assert!(failed.worker_join_pending);
    assert!(!closed.load(Ordering::SeqCst));
    assert!(matches!(
        owner.start::<Source>(&dir.settings(), source_label(), || panic!(
            "must not replace a closing source"
        )),
        Err(BackgroundRecordingError::WorkerStillOwned)
    ));
    assert!(owner.reopen(id).is_err());
    assert!(owner.forget(id).is_err());
    assert!(owner.finish(id).is_err());
    release_tx.send(()).unwrap();
    let stopped = owner.stop(id).unwrap();
    assert!(closed.load(Ordering::SeqCst));
    assert_eq!(
        stopped.recording.health().state,
        PhysicalStreamCaptureState::Failed
    );
    assert_eq!(owner.reopen(id).unwrap().facts().len(), 1);
    assert!(owner.finish(id).is_err());
    let (source, _input, _poll, _closed) = self::source();
    owner
        .start(&dir.settings(), source_label(), || Ok(source))
        .unwrap();
}

#[test]
fn factory_failure_and_panicked_source_cannot_become_healthy_stopped_receipts() {
    for stage in [
        PhysicalStreamSourceFailure::Open,
        PhysicalStreamSourceFailure::Handshake,
    ] {
        let dir = Directory::new();
        let mut owner = BackgroundPhysicalRecordingOwner::new("factory").unwrap();
        let (failed_tx, failed_rx) = mpsc::channel();
        let started = owner
            .start::<Source>(&dir.settings(), source_label(), move || {
                failed_tx.send(()).unwrap();
                Err(PhysicalRecordingSourceError::new(stage, "factory failed"))
            })
            .unwrap();
        failed_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let stopped = owner.stop(started.recording.id()).unwrap();
        assert_eq!(
            stopped.recording.health().failure.unwrap().kind,
            PhysicalStreamCaptureFailureKind::Source(stage)
        );
        assert_eq!(stopped.source_failure.unwrap().detail(), "factory failed");
        assert!(
            !started
                .recording
                .destination()
                .join("physical_stream_manifest.v1")
                .exists()
        );
        assert_eq!(
            owner.reopen(started.recording.id()).unwrap().facts().len(),
            0
        );
    }
    let dir = Directory::new();
    let mut owner = BackgroundPhysicalRecordingOwner::new("panic").unwrap();
    let (source, input, poll, closed) = source();
    // Queue the fault before the first poll: an old idle-entry notification
    // must not allow Stop to cancel before the intended fault was consumed.
    input.send(Input::Panic).unwrap();
    let id = owner
        .start(&dir.settings(), source_label(), || Ok(source))
        .unwrap()
        .recording
        .id();
    entered(&poll);
    let stopped = owner.stop(id).unwrap();
    assert!(closed.load(Ordering::SeqCst));
    assert_eq!(
        stopped.recording.health().failure.unwrap().kind,
        PhysicalStreamCaptureFailureKind::Source(PhysicalStreamSourceFailure::Worker)
    );
    assert!(owner.finish(id).is_err());
}

#[test]
fn writer_uncertainty_is_not_relabelled_and_foreign_stop_does_not_cancel() {
    let dir = Directory::new();
    let mut owner = BackgroundPhysicalRecordingOwner::new("writer").unwrap();
    let (mut source, input, poll, closed) = source();
    let (closing_tx, closing_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    source.closing = Some(closing_tx);
    source.release_close = Some(release_rx);
    let started = owner
        .start(&dir.settings(), source_label(), || Ok(source))
        .unwrap();
    let id = started.recording.id();
    entered(&poll);
    let mut foreign = cansim_application::FinitePhysicalRecordingWorkspace::new("foreign").unwrap();
    let foreign_id = foreign.start(&dir.settings(), source_label()).unwrap().id();
    assert!(owner.stop(foreign_id).is_err());
    assert!(!closed.load(Ordering::SeqCst));
    std::fs::write(
        started
            .recording
            .destination()
            .join("physical_stream_chunks/00000000000000000001.chunk.v1"),
        b"obstruction",
    )
    .unwrap();
    input
        .send(Input::Batch(
            development_physical_motor_bench_events().to_vec(),
        ))
        .unwrap();
    closing_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let failed = owner.status(id).unwrap();
    assert_eq!(
        failed.recording.health().failure.unwrap().kind,
        PhysicalStreamCaptureFailureKind::WriterIndeterminate
    );
    assert!(failed.source_failure.is_none());
    assert_eq!(failed.recording.health().coordinator.sink_accepted_facts, 0);
    release_tx.send(()).unwrap();
    assert_eq!(
        owner.stop(id).unwrap().recording.health(),
        failed.recording.health()
    );
    assert!(owner.finish(id).is_err());
}

#[test]
fn oversized_batch_and_drop_never_create_a_finalization_manifest() {
    let dir = Directory::new();
    let mut owner = BackgroundPhysicalRecordingOwner::new("oversized").unwrap();
    let (source, input, poll, closed) = source();
    input
        .send(Input::Batch(vec![
            development_physical_motor_bench_events()
                [1]
            .clone();
            MAX_BACKGROUND_RECORDING_BATCH + 1
        ]))
        .unwrap();
    let started = owner
        .start(&dir.settings(), source_label(), || Ok(source))
        .unwrap();
    entered(&poll);
    let stopped = owner.stop(started.recording.id()).unwrap();
    assert!(closed.load(Ordering::SeqCst));
    assert_eq!(
        stopped.recording.health().state,
        PhysicalStreamCaptureState::Failed
    );
    assert_eq!(
        stopped.recording.health().coordinator.sink_accepted_facts,
        0
    );
    assert!(
        !started
            .recording
            .destination()
            .join("physical_stream_manifest.v1")
            .exists()
    );
    let (source, _input, poll, closed) = self::source();
    let started = owner
        .start(&dir.settings(), source_label(), || Ok(source))
        .unwrap();
    entered(&poll);
    drop(owner);
    assert!(closed.load(Ordering::SeqCst));
    assert!(
        !started
            .recording
            .destination()
            .join("physical_stream_manifest.v1")
            .exists()
    );
}

#[test]
fn factory_and_source_close_panics_fail_closed_and_storage_preflight_is_lazy() {
    let dir = Directory::new();
    let mut owner = BackgroundPhysicalRecordingOwner::new("preflight").unwrap();
    std::fs::write(&dir.0, b"not a directory").unwrap();
    assert!(
        owner
            .start::<Source>(&dir.settings(), source_label(), || panic!(
                "storage refusal must not invoke factory"
            ))
            .is_err()
    );
    assert!(owner.list().unwrap().is_empty());
    std::fs::remove_file(&dir.0).unwrap();
    let (called_tx, called_rx) = mpsc::channel();
    let started = owner
        .start::<Source>(&dir.settings(), source_label(), move || {
            called_tx.send(()).unwrap();
            panic!("synthetic factory panic");
        })
        .unwrap();
    called_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let failed = owner.stop(started.recording.id()).unwrap();
    assert_eq!(
        failed.recording.health().state,
        PhysicalStreamCaptureState::Failed
    );
    assert_eq!(
        failed.source_failure.unwrap().stage,
        PhysicalStreamSourceFailure::Worker
    );
    let (mut source, _input, poll, closed) = source();
    source.panic_on_close = true;
    let started = owner
        .start(&dir.settings(), source_label(), || Ok(source))
        .unwrap();
    entered(&poll);
    let failed = owner.stop(started.recording.id()).unwrap();
    assert!(closed.load(Ordering::SeqCst));
    assert_eq!(
        failed.recording.health().state,
        PhysicalStreamCaptureState::Failed
    );
    assert!(owner.finish(started.recording.id()).is_err());
    assert!(
        !started
            .recording
            .destination()
            .join("physical_stream_manifest.v1")
            .exists()
    );
}

#[test]
fn retained_source_details_are_utf8_bounded_and_idle_is_not_completion() {
    let detail =
        PhysicalRecordingSourceError::new(PhysicalStreamSourceFailure::Read, "界".repeat(500));
    assert!(detail.detail().len() <= 1024);
    assert!(!detail.detail().is_empty());
    let dir = Directory::new();
    let mut owner = BackgroundPhysicalRecordingOwner::new("idle").unwrap();
    let (source, input, poll, _closed) = source();
    input.send(Input::Batch(Vec::new())).unwrap();
    let started = owner
        .start(&dir.settings(), source_label(), || Ok(source))
        .unwrap();
    entered(&poll);
    entered(&poll); // A successful idle poll preceded this second entry.
    let health = owner.status(started.recording.id()).unwrap();
    assert_eq!(
        health.recording.health().state,
        PhysicalStreamCaptureState::Capturing
    );
    assert_eq!(health.recording.health().coordinator.sink_accepted_facts, 0);
    assert!(health.source_failure.is_none());
    assert!(health.worker_join_pending);
    owner.stop(started.recording.id()).unwrap();
}
