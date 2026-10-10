//! Native binding only; the application worker owns capture independently of UI.

use crate::gateway_lease::{GatewayLease, GatewayLeases};
use cansim_application::{
    BackgroundPhysicalRecordingOwner, BackgroundRecordingSnapshot, PhysicalRecordingAttemptId,
    PhysicalRecordingSource, PhysicalRecordingSourceError, PhysicalStreamCaptureState,
    RecordingStorageSettings,
};
use cansim_core::AdapterId;
use cansim_physical::{PhysicalChannelId, PhysicalHistorySource};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Mutex;
use tauri::Manager;

#[derive(Default)]
pub struct NativeH1Recordings(Mutex<Option<Controller>>);

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeH1RecordingSnapshot {
    attempt_id: String,
    destination: String,
    source_label: &'static str,
    port: String,
    adapter: String,
    channel: String,
    state: &'static str,
    admitted_facts: String,
    sink_acknowledged_facts: String,
    pending_facts: usize,
    fact_limit: usize,
    worker_join_pending: bool,
    gateway_lease_held: bool,
    first_failure: Option<String>,
    source_failure: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeH1ReopenedRecording {
    attempt_id: String,
    source_label: &'static str,
    disposition: &'static str,
    verified_fact_count: String,
    source_history_exhausted: Option<bool>,
    facts: Vec<crate::DesktopPhysicalMotorBenchFact>,
    has_more: bool,
}

#[derive(Clone)]
struct Selection {
    port: String,
    adapter: AdapterId,
    channel: PhysicalChannelId,
}

struct Controller {
    // Drop order matters: join/source-close before releasing the gateway lease.
    owner: BackgroundPhysicalRecordingOwner,
    gateway: Option<(PhysicalRecordingAttemptId, GatewayLease)>,
    selections: BTreeMap<PhysicalRecordingAttemptId, Selection>,
}

impl Controller {
    fn new(namespace: &str) -> Result<Self, String> {
        Ok(Self {
            owner: BackgroundPhysicalRecordingOwner::new(namespace).map_err(|e| e.to_string())?,
            gateway: None,
            selections: BTreeMap::new(),
        })
    }

    fn start<S: PhysicalRecordingSource>(
        &mut self,
        settings: &RecordingStorageSettings,
        leases: &GatewayLeases,
        selection: Selection,
        factory: impl FnOnce() -> Result<S, PhysicalRecordingSourceError> + Send + 'static,
    ) -> Result<NativeH1RecordingSnapshot, String> {
        let gateway = leases.claim("H1 recording")?;
        let started = self
            .owner
            .start(
                settings,
                PhysicalHistorySource::LiveEsp32Gateway {
                    adapter: selection.adapter,
                    channel: selection.channel,
                },
                factory,
            )
            .map_err(|e| e.to_string())?;
        let id = started.recording.id();
        // The source may already have failed/closed. Retain app ownership until
        // explicit Stop joins the worker, not merely until health says Failed.
        self.gateway = Some((id, gateway));
        self.selections.insert(id, selection);
        self.snapshot(started)
    }

    fn owned(&self, token: &str) -> Result<PhysicalRecordingAttemptId, String> {
        if token.len() > 20 {
            return Err("invalid recording attempt token".to_owned());
        }
        self.selections
            .keys()
            .copied()
            .find(|id| id.value().to_string() == token)
            .ok_or_else(|| "recording attempt is not owned by this H1 workspace".to_owned())
    }

    fn snapshot(
        &self,
        snapshot: BackgroundRecordingSnapshot,
    ) -> Result<NativeH1RecordingSnapshot, String> {
        let recording = snapshot.recording;
        let health = recording.health();
        let selected = self
            .selections
            .get(&recording.id())
            .ok_or("missing H1 source binding")?;
        Ok(NativeH1RecordingSnapshot {
            attempt_id: recording.id().value().to_string(),
            destination: recording
                .destination()
                .to_str()
                .ok_or("recording destination is not UTF-8")?
                .to_owned(),
            source_label: "Live ESP32 gateway — receive-only recording",
            port: selected.port.clone(),
            adapter: selected.adapter.value().to_string(),
            channel: selected.channel.value().to_string(),
            state: match health.state {
                PhysicalStreamCaptureState::Capturing => "capturing",
                PhysicalStreamCaptureState::Stopped => "stopped",
                PhysicalStreamCaptureState::Finalized => "finalized",
                PhysicalStreamCaptureState::Failed => "failed",
            },
            admitted_facts: health.coordinator.admitted_facts.to_string(),
            sink_acknowledged_facts: health.coordinator.sink_accepted_facts.to_string(),
            pending_facts: health.coordinator.pending_facts,
            fact_limit: health.fact_limit,
            worker_join_pending: snapshot.worker_join_pending,
            gateway_lease_held: self
                .gateway
                .as_ref()
                .is_some_and(|(id, _)| *id == recording.id()),
            first_failure: health
                .failure
                .map(|f| format!("{:?}: {:?}", f.operation, f.kind)),
            source_failure: snapshot.source_failure.map(|e| e.to_string()),
        })
    }

    fn status(&self, token: &str) -> Result<NativeH1RecordingSnapshot, String> {
        self.snapshot(
            self.owner
                .status(self.owned(token)?)
                .map_err(|e| e.to_string())?,
        )
    }

    fn list(&self) -> Result<Vec<NativeH1RecordingSnapshot>, String> {
        self.owner
            .list()
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|s| self.snapshot(s))
            .collect()
    }

    fn stop(&mut self, token: &str) -> Result<NativeH1RecordingSnapshot, String> {
        let id = self.owned(token)?;
        let before = self.owner.status(id).map_err(|e| e.to_string())?;
        let stopped = if before.worker_join_pending {
            self.owner.stop(id).map_err(|e| e.to_string())?
        } else if before.recording.health().state == PhysicalStreamCaptureState::Failed
            && self
                .gateway
                .as_ref()
                .is_some_and(|(active, _)| *active == id)
        {
            // Thread creation failure has no join handle/source to close. It
            // still needs explicit Stop to release its conservative native lease.
            before
        } else {
            return Err("no recording worker is owned for this Stop".to_owned());
        };
        // An old retained token cannot release a newer session's lease.
        if self
            .gateway
            .as_ref()
            .is_some_and(|(active, _)| *active == id)
        {
            self.gateway = None;
        }
        self.snapshot(stopped)
    }

    fn finish(&mut self, token: &str) -> Result<NativeH1RecordingSnapshot, String> {
        let id = self.owned(token)?;
        let finished = self.owner.finish(id).map_err(|e| e.to_string())?;
        self.snapshot(finished)
    }

    fn forget(&mut self, token: &str) -> Result<(), String> {
        let id = self.owned(token)?;
        self.require_gateway_released(id)?;
        self.owner.forget(id).map_err(|e| e.to_string())?;
        self.selections.remove(&id);
        Ok(())
    }

    fn reopen(&self, token: &str) -> Result<NativeH1ReopenedRecording, String> {
        let id = self.owned(token)?;
        self.require_gateway_released(id)?;
        let analysis = self.owner.reopen(id).map_err(|e| e.to_string())?;
        // First page only; a later shared history-view contract owns navigation.
        let limit = 16;
        Ok(NativeH1ReopenedRecording {
            attempt_id: token.to_owned(),
            source_label: "Live ESP32 gateway — historical recording",
            disposition: match analysis.disposition() {
                cansim_application::PhysicalRecordingDisposition::Finalized { .. } => "finalized",
                cansim_application::PhysicalRecordingDisposition::RecoverableUncleanPrefix {
                    ..
                } => "uncleanVerifiedPrefix",
            },
            verified_fact_count: analysis.facts().len().to_string(),
            source_history_exhausted: analysis.source_history_exhausted(),
            facts: analysis
                .facts()
                .iter()
                .take(limit)
                .map(|f| crate::desktop_live_gateway_fact(f.append_sequence().value(), f.event()))
                .collect(),
            has_more: analysis.facts().len() > limit,
        })
    }

    fn require_gateway_released(&self, id: PhysicalRecordingAttemptId) -> Result<(), String> {
        // Failed/no-worker receipts can still retain native ownership (e.g.
        // thread creation refusal). Never erase their release token or imply
        // Stop occurred merely because there is no application join handle.
        if self
            .gateway
            .as_ref()
            .is_some_and(|(active, _)| *active == id)
        {
            return Err("Stop and release gateway ownership before this operation".to_owned());
        }
        Ok(())
    }
}

async fn on_worker<T: Send + 'static>(
    app: tauri::AppHandle,
    operation: impl FnOnce(&mut Controller, &GatewayLeases) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let leases = app.state::<crate::DesktopState>().gateway_leases.clone();
        let state = app.state::<NativeH1Recordings>();
        let mut controller = state
            .0
            .lock()
            .map_err(|_| "native H1 recording lock poisoned")?;
        if controller.is_none() {
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_nanos();
            *controller = Some(Controller::new(&format!(
                "h1-{}-{nonce}",
                std::process::id()
            ))?);
        }
        operation(
            controller
                .as_mut()
                .ok_or("H1 recording owner unavailable")?,
            &leases,
        )
    })
    .await
    .map_err(|e| format!("native H1 recording operation failed: {e}"))?
}

/// No frame/control arguments: selection and a receive-only capability request.
#[tauri::command]
pub async fn start_h1_recording(
    app: tauri::AppHandle,
    port: String,
    adapter: String,
    channel: String,
) -> Result<NativeH1RecordingSnapshot, String> {
    let (adapter, channel) = crate::selected_gateway_scope(&port, &adapter, &channel)?;
    let selection = Selection {
        port,
        adapter,
        channel,
    };
    // Preference lock never nests with capture/source locks. This immutable
    // policy stays bound even if Settings changes during an active recording.
    let settings_app = app.clone();
    let settings = tauri::async_runtime::spawn_blocking(move || {
        crate::recording_settings::resolve_for_start(&settings_app)
    })
    .await
    .map_err(|e| format!("recording settings operation failed: {e}"))??;
    on_worker(app, move |controller, leases| {
        let source = selection.clone();
        controller.start(&settings, leases, selection, move || {
            cansim_esp32_serial::open_recording_explicit(
                &source.port,
                source.adapter,
                source.channel,
            )
        })
    })
    .await
}

#[tauri::command]
pub async fn list_h1_recordings(
    app: tauri::AppHandle,
) -> Result<Vec<NativeH1RecordingSnapshot>, String> {
    on_worker(app, |controller, _| controller.list()).await
}
#[tauri::command]
pub async fn get_h1_recording_health(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeH1RecordingSnapshot, String> {
    on_worker(app, move |controller, _| controller.status(&attempt_id)).await
}
#[tauri::command]
pub async fn stop_h1_recording(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeH1RecordingSnapshot, String> {
    on_worker(app, move |controller, _| controller.stop(&attempt_id)).await
}
#[tauri::command]
pub async fn finalize_h1_recording(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeH1RecordingSnapshot, String> {
    on_worker(app, move |controller, _| controller.finish(&attempt_id)).await
}
#[tauri::command]
pub async fn forget_h1_recording(app: tauri::AppHandle, attempt_id: String) -> Result<(), String> {
    on_worker(app, move |controller, _| controller.forget(&attempt_id)).await
}
#[tauri::command]
pub async fn reopen_h1_recording(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeH1ReopenedRecording, String> {
    on_worker(app, move |controller, _| controller.reopen(&attempt_id)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_application::{
        PhysicalStreamSourceFailure, development_physical_motor_bench_events,
    };
    use cansim_physical::{HostReceiptTimeUs, PhysicalGatewayEvent};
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
                    "cansim-native-h1-{}-{}-{}",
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

    enum Input {
        Batch(Vec<PhysicalGatewayEvent>),
        Fail,
    }
    struct Source {
        input: mpsc::Receiver<Input>,
        entered: mpsc::Sender<()>,
        closing: mpsc::Sender<()>,
        closed: Arc<AtomicBool>,
        close_gate: Option<mpsc::Receiver<()>>,
    }
    impl PhysicalRecordingSource for Source {
        fn poll(
            &mut self,
            _: HostReceiptTimeUs,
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
                Err(mpsc::RecvTimeoutError::Timeout) => Ok(vec![]),
            }
        }
    }
    impl Drop for Source {
        fn drop(&mut self) {
            if let Some(gate) = self.close_gate.take() {
                let _ = self.closing.send(());
                gate.recv_timeout(Duration::from_secs(5)).unwrap();
                self.closed.store(true, Ordering::Release);
                return;
            }
            self.closed.store(true, Ordering::Release);
            let _ = self.closing.send(());
        }
    }
    fn selection() -> Selection {
        Selection {
            port: "scripted-no-device".to_owned(),
            adapter: AdapterId::new(1),
            channel: PhysicalChannelId::new(0),
        }
    }
    fn source() -> (
        Source,
        mpsc::Sender<Input>,
        mpsc::Receiver<()>,
        mpsc::Receiver<()>,
        Arc<AtomicBool>,
    ) {
        let (tx, rx) = mpsc::channel();
        let (entered_tx, entered_rx) = mpsc::channel();
        let (closing_tx, closing_rx) = mpsc::channel();
        let closed = Arc::new(AtomicBool::new(false));
        (
            Source {
                input: rx,
                entered: entered_tx,
                closing: closing_tx,
                closed: closed.clone(),
                close_gate: None,
            },
            tx,
            entered_rx,
            closing_rx,
            closed,
        )
    }

    #[test]
    fn native_h1_background_capture_closes_source_then_releases_gateway_and_finalizes() {
        let dir = Directory::new();
        let leases = GatewayLeases::default();
        let mut controller = Controller::new("native_h1").unwrap();
        let (source, input, entered, _, closed) = source();
        let events = development_physical_motor_bench_events().to_vec();
        input.send(Input::Batch(events.clone())).unwrap();
        let started = controller
            .start(&dir.settings(), &leases, selection(), || Ok(source))
            .unwrap();
        let token = started.attempt_id;
        entered.recv_timeout(Duration::from_secs(5)).unwrap();
        entered.recv_timeout(Duration::from_secs(5)).unwrap(); // batch persisted without status/UI
        assert_eq!(
            controller.status(&token).unwrap().sink_acknowledged_facts,
            "4"
        );
        assert!(leases.claim("H2 guarded control").is_err());
        assert!(controller.reopen(&token).is_err());
        assert!(controller.finish(&token).is_err());
        assert!(controller.stop("01").is_err());
        assert!(leases.claim("H1 receive").is_err());
        let stopped = controller.stop(&token).unwrap();
        assert!(closed.load(Ordering::Acquire));
        assert_eq!(stopped.state, "stopped");
        assert!(!stopped.worker_join_pending);
        assert!(leases.claim("H2 guarded control").is_ok());
        let prefix = controller.reopen(&token).unwrap();
        assert_eq!(prefix.disposition, "uncleanVerifiedPrefix");
        assert_eq!(prefix.verified_fact_count, "4");
        assert_eq!(prefix.source_history_exhausted, None);
        assert_eq!(controller.finish(&token).unwrap().state, "finalized");
        assert_eq!(controller.reopen(&token).unwrap().disposition, "finalized");
        let raw = controller
            .owner
            .reopen(controller.owned(&token).unwrap())
            .unwrap();
        assert_eq!(
            raw.facts()
                .iter()
                .map(|f| f.event().clone())
                .collect::<Vec<_>>(),
            events
        );
        controller.forget(&token).unwrap();
        assert!(controller.list().unwrap().is_empty());
        assert!(dir.0.exists(), "Forget cannot remove recording files");
    }

    #[test]
    fn failed_source_keeps_gateway_until_explicit_join_and_cannot_be_finalized() {
        let dir = Directory::new();
        let leases = GatewayLeases::default();
        let mut controller = Controller::new("failed_h1").unwrap();
        let (source, input, _, closing, closed) = source();
        input
            .send(Input::Batch(vec![
                development_physical_motor_bench_events()[1].clone(),
            ]))
            .unwrap();
        input.send(Input::Fail).unwrap();
        let token = controller
            .start(&dir.settings(), &leases, selection(), || Ok(source))
            .unwrap()
            .attempt_id;
        closing.recv_timeout(Duration::from_secs(5)).unwrap();
        let failed = controller.status(&token).unwrap();
        assert_eq!(failed.state, "failed");
        assert_eq!(failed.sink_acknowledged_facts, "1");
        assert!(failed.source_failure.unwrap().contains("synthetic unplug"));
        assert!(failed.worker_join_pending);
        assert!(closed.load(Ordering::Acquire));
        assert!(leases.claim("H1 receive").is_err());
        assert!(
            controller
                .start::<Source>(&dir.settings(), &leases, selection(), || panic!(
                    "must not open another source"
                ))
                .is_err()
        );
        assert!(controller.forget(&token).is_err());
        assert_eq!(controller.stop(&token).unwrap().state, "failed");
        assert!(controller.finish(&token).is_err());
        assert_eq!(controller.reopen(&token).unwrap().verified_fact_count, "1");
        assert!(leases.claim("H2 guarded control").is_ok());
    }

    #[test]
    fn competing_gateway_or_bad_storage_refuses_before_source_creation() {
        let dir = Directory::new();
        let leases = GatewayLeases::default();
        let mut controller = Controller::new("preflight_h1").unwrap();
        let active = leases.claim("H2 guarded control").unwrap();
        assert!(
            controller
                .start::<Source>(&dir.settings(), &leases, selection(), || panic!(
                    "busy gateway must not open source"
                ))
                .unwrap_err()
                .contains("H2 guarded control")
        );
        assert!(!dir.0.exists(), "busy gateway must not create artifact");
        drop(active);
        std::fs::write(&dir.0, b"not a directory").unwrap();
        assert!(
            controller
                .start::<Source>(&dir.settings(), &leases, selection(), || panic!(
                    "bad storage must not open source"
                ))
                .is_err()
        );
        assert!(controller.list().unwrap().is_empty());
        assert!(leases.claim("H1 receive").is_ok());
        std::fs::remove_file(&dir.0).unwrap();
    }

    #[test]
    fn stop_and_controller_drop_hold_gateway_until_source_close_completes() {
        for abandon in [false, true] {
            let dir = Directory::new();
            let leases = GatewayLeases::default();
            let mut controller = Controller::new("closing_h1").unwrap();
            let (mut source, _input, entered, closing, closed) = source();
            let (release, gate) = mpsc::channel();
            source.close_gate = Some(gate);
            let started = controller
                .start(&dir.settings(), &leases, selection(), || Ok(source))
                .unwrap();
            let token = started.attempt_id;
            entered.recv_timeout(Duration::from_secs(5)).unwrap();
            let path = PathBuf::from(started.destination);
            let join = std::thread::spawn(move || {
                if !abandon {
                    controller.stop(&token).unwrap();
                }
                drop(controller);
            });
            closing.recv_timeout(Duration::from_secs(5)).unwrap();
            assert!(!closed.load(Ordering::Acquire));
            assert!(
                leases.claim("H2 guarded control").is_err(),
                "port must stay owned throughout join/source close"
            );
            release.send(()).unwrap();
            join.join().unwrap();
            assert!(closed.load(Ordering::Acquire));
            assert!(leases.claim("H1 receive").is_ok());
            assert!(
                !path.join("physical_stream_manifest.v1").exists(),
                "Stop/Drop cannot finalize an artifact"
            );
        }
    }

    #[test]
    fn old_attempt_cannot_release_new_gateway_and_reopen_is_bounded() {
        let dir = Directory::new();
        let leases = GatewayLeases::default();
        let mut controller = Controller::new("old_h1").unwrap();
        let (source, input, entered, _, _) = source();
        input
            .send(Input::Batch(vec![
                development_physical_motor_bench_events()
                    [1]
                .clone();
                20
            ]))
            .unwrap();
        let old = controller
            .start(&dir.settings(), &leases, selection(), || Ok(source))
            .unwrap()
            .attempt_id;
        entered.recv_timeout(Duration::from_secs(5)).unwrap();
        entered.recv_timeout(Duration::from_secs(5)).unwrap();
        controller.stop(&old).unwrap();
        controller.finish(&old).unwrap();
        let reopened = controller.reopen(&old).unwrap();
        assert_eq!(reopened.verified_fact_count, "20");
        assert_eq!(reopened.facts.len(), 16);
        assert!(reopened.has_more);
        let (source, _input, entered, _, _) = self::source();
        let new = controller
            .start(&dir.settings(), &leases, selection(), || Ok(source))
            .unwrap()
            .attempt_id;
        entered.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(controller.stop(&old).is_err());
        assert!(controller.stop(&format!("0{new}")).is_err());
        assert!(leases.claim("H2 guarded control").is_err());
        controller.stop(&new).unwrap();
        assert!(leases.claim("H2 guarded control").is_ok());
    }

    #[test]
    fn failed_attempt_without_worker_cannot_forget_its_retained_native_lease() {
        let dir = Directory::new();
        let leases = GatewayLeases::default();
        let mut controller = Controller::new("no_worker_h1").unwrap();
        let (source, input, _, closing, _) = source();
        input.send(Input::Fail).unwrap();
        let token = controller
            .start(&dir.settings(), &leases, selection(), || Ok(source))
            .unwrap()
            .attempt_id;
        closing.recv_timeout(Duration::from_secs(5)).unwrap();
        let id = controller.owned(&token).unwrap();
        // Model the thread-creation-refusal state without exhausting OS threads:
        // Failed + no application worker, but explicit native Stop still owed.
        controller.owner.stop(id).unwrap();
        assert!(!controller.status(&token).unwrap().worker_join_pending);
        assert!(controller.status(&token).unwrap().gateway_lease_held);
        assert!(controller.reopen(&token).is_err());
        assert!(
            controller.forget(&token).is_err(),
            "cannot delete the only token capable of releasing gateway ownership"
        );
        assert!(leases.claim("H2 guarded control").is_err());
        let stopped = controller.stop(&token).unwrap();
        assert_eq!(stopped.state, "failed");
        assert!(!stopped.gateway_lease_held);
        assert!(leases.claim("H2 guarded control").is_ok());
        assert!(controller.reopen(&token).is_ok());
        controller.forget(&token).unwrap();
        assert!(controller.list().unwrap().is_empty());
    }
}
