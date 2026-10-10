//! Explicit fake-source controls. No serial, raw-event or caller-path input.

use cansim_application::{
    DEVELOPMENT_BENCH_ADAPTER, DEVELOPMENT_BENCH_CHANNEL, FinitePhysicalRecordingWorkspace,
    PhysicalRecordingAttemptId, PhysicalRecordingAttemptSnapshot, PhysicalStreamCaptureState,
    RecordingStorageSettings, development_physical_motor_bench_events,
};
use cansim_physical::PhysicalHistorySource;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Mutex;
use tauri::Manager;

#[derive(Default)]
pub struct NativeFiniteRecordings(Mutex<Option<Controller>>);

const SOURCE_LABEL: &str = "Fake gateway test — not live hardware";

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum RecordingState {
    Capturing,
    Stopped,
    Finalized,
    Failed,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NativeRecordingSnapshot {
    attempt_id: String,
    destination: String,
    source_label: &'static str,
    state: RecordingState,
    admitted_facts: String,
    sink_acknowledged_facts: String,
    pending_facts: usize,
    fact_limit: usize,
    first_failure: Option<String>,
    fixture_events_written: usize,
    fixture_events_total: usize,
    fixture_exhausted: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReopenedRecording {
    attempt_id: String,
    source_label: &'static str,
    disposition: &'static str,
    verified_fact_count: String,
    source_history_exhausted: Option<bool>,
    facts: Vec<super::DesktopPhysicalMotorBenchFact>,
    samples: Vec<super::DesktopPhysicalMotorBenchSample>,
}

struct Controller {
    workspace: FinitePhysicalRecordingWorkspace,
    progress: BTreeMap<PhysicalRecordingAttemptId, usize>,
}

impl Controller {
    fn new(namespace: &str) -> Result<Self, String> {
        Ok(Self {
            workspace: FinitePhysicalRecordingWorkspace::new(namespace)
                .map_err(|e| e.to_string())?,
            progress: BTreeMap::new(),
        })
    }

    fn start(
        &mut self,
        settings: &RecordingStorageSettings,
    ) -> Result<NativeRecordingSnapshot, String> {
        let started = self
            .workspace
            .start(
                settings,
                PhysicalHistorySource::FakeGatewayTest {
                    adapter: DEVELOPMENT_BENCH_ADAPTER,
                    channel: DEVELOPMENT_BENCH_CHANNEL,
                },
            )
            .map_err(|e| e.to_string())?;
        self.progress.insert(started.id(), 0);
        self.snapshot(started)
    }

    fn owned(&self, token: &str) -> Result<PhysicalRecordingAttemptId, String> {
        // Canonical exact string lookup avoids constructing forgeable domain
        // handles or interpreting paths/ports as identifiers. At most 8 entries.
        if token.len() > 20 {
            return Err("invalid recording attempt token".to_owned());
        }
        self.progress
            .keys()
            .copied()
            .find(|id| id.value().to_string() == token)
            .ok_or_else(|| "recording attempt is not owned by this workspace".to_owned())
    }

    fn snapshot(
        &self,
        snapshot: PhysicalRecordingAttemptSnapshot,
    ) -> Result<NativeRecordingSnapshot, String> {
        let health = snapshot.health();
        let written = *self
            .progress
            .get(&snapshot.id())
            .ok_or("missing recording fixture progress")?;
        Ok(NativeRecordingSnapshot {
            attempt_id: snapshot.id().value().to_string(),
            destination: snapshot
                .destination()
                .to_str()
                .ok_or("recording destination is not UTF-8")?
                .to_owned(),
            source_label: SOURCE_LABEL,
            state: match health.state {
                PhysicalStreamCaptureState::Capturing => RecordingState::Capturing,
                PhysicalStreamCaptureState::Stopped => RecordingState::Stopped,
                PhysicalStreamCaptureState::Finalized => RecordingState::Finalized,
                PhysicalStreamCaptureState::Failed => RecordingState::Failed,
            },
            admitted_facts: health.coordinator.admitted_facts.to_string(),
            sink_acknowledged_facts: health.coordinator.sink_accepted_facts.to_string(),
            pending_facts: health.coordinator.pending_facts,
            fact_limit: health.fact_limit,
            first_failure: health
                .failure
                .map(|failure| format!("{:?}: {:?}", failure.operation, failure.kind)),
            fixture_events_written: written,
            fixture_events_total: 4,
            fixture_exhausted: written == 4,
        })
    }

    fn status(&self, token: &str) -> Result<NativeRecordingSnapshot, String> {
        self.snapshot(
            self.workspace
                .status(self.owned(token)?)
                .map_err(|e| e.to_string())?,
        )
    }
    fn list(&self) -> Result<Vec<NativeRecordingSnapshot>, String> {
        self.workspace
            .list()
            .into_iter()
            .map(|snapshot| self.snapshot(snapshot))
            .collect()
    }
    fn advance(&mut self, token: &str) -> Result<NativeRecordingSnapshot, String> {
        let id = self.owned(token)?;
        if self
            .workspace
            .status(id)
            .map_err(|e| e.to_string())?
            .health()
            .state
            != PhysicalStreamCaptureState::Capturing
        {
            return Err("fixture intake is closed or failed".to_owned());
        }
        let offset = self.progress[&id];
        let event = development_physical_motor_bench_events()
            .get(offset)
            .cloned()
            .ok_or("fixed fixture is exhausted; Stop explicitly")?;
        let snapshot = self
            .workspace
            .record(id, event)
            .map_err(|e| e.to_string())?;
        // Never skip/retry a failed event. The application latches its cause.
        self.progress.insert(id, offset + 1);
        self.snapshot(snapshot)
    }
    fn stop(&mut self, token: &str) -> Result<NativeRecordingSnapshot, String> {
        let id = self.owned(token)?;
        let snapshot = self.workspace.stop(id).map_err(|e| e.to_string())?;
        self.snapshot(snapshot)
    }
    fn finish(&mut self, token: &str) -> Result<NativeRecordingSnapshot, String> {
        let id = self.owned(token)?;
        // The CLI supports finish-from-Capturing; the desktop contract makes
        // intake closure a distinct operator action even for an empty attempt.
        if self
            .workspace
            .status(id)
            .map_err(|e| e.to_string())?
            .health()
            .state
            != PhysicalStreamCaptureState::Stopped
        {
            return Err(
                "Stop intake before Finalize; failed attempts cannot be finalized".to_owned(),
            );
        }
        let snapshot = self.workspace.finish(id).map_err(|e| e.to_string())?;
        self.snapshot(snapshot)
    }
    fn forget(&mut self, token: &str) -> Result<(), String> {
        let id = self.owned(token)?;
        self.workspace.forget(id).map_err(|e| e.to_string())?;
        self.progress.remove(&id);
        Ok(())
    }
    fn reopen(&self, token: &str) -> Result<ReopenedRecording, String> {
        let analysis = self
            .workspace
            .open_analysis(self.owned(token)?)
            .map_err(|e| e.to_string())?;
        Ok(ReopenedRecording {
            attempt_id: token.to_owned(),
            source_label: SOURCE_LABEL,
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
                .map(|fact| {
                    super::desktop_live_gateway_fact(fact.append_sequence().value(), fact.event())
                })
                .collect(),
            samples: analysis
                .samples()
                .iter()
                .map(|sample| super::DesktopPhysicalMotorBenchSample {
                    raw_sequence: sample.raw_event().value().to_string(),
                    segment: sample.segment().to_string(),
                    device_time_us: sample.device_timestamp().time().value().to_string(),
                    actual_position_ticks: sample.actual_position_ticks(),
                    target_position_ticks: sample.target_position_ticks(),
                })
                .collect(),
        })
    }
}

async fn on_worker<T: Send + 'static>(
    app: tauri::AppHandle,
    operation: impl FnOnce(&mut Controller) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<NativeFiniteRecordings>();
        let mut owner = state
            .0
            .lock()
            .map_err(|_| "finite recording lock was poisoned".to_owned())?;
        if owner.is_none() {
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_nanos();
            *owner = Some(Controller::new(&format!(
                "desktop-{}-{nonce}",
                std::process::id()
            ))?);
        }
        operation(
            owner
                .as_mut()
                .ok_or("finite recording workspace unavailable")?,
        )
    })
    .await
    .map_err(|e| format!("finite recording worker failed: {e}"))?
}

#[tauri::command]
pub async fn start_fake_motor_recording(
    app: tauri::AppHandle,
) -> Result<NativeRecordingSnapshot, String> {
    // Preference and recorder locks never nest. Snapshot settings before Start.
    let policy_app = app.clone();
    let settings = tauri::async_runtime::spawn_blocking(move || {
        crate::recording_settings::resolve_for_start(&policy_app)
    })
    .await
    .map_err(|e| format!("recording settings worker failed: {e}"))??;
    on_worker(app, move |controller| controller.start(&settings)).await
}
#[tauri::command]
pub async fn list_finite_recordings(
    app: tauri::AppHandle,
) -> Result<Vec<NativeRecordingSnapshot>, String> {
    on_worker(app, |controller| controller.list()).await
}
#[tauri::command]
pub async fn get_finite_recording_health(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeRecordingSnapshot, String> {
    on_worker(app, move |controller| controller.status(&attempt_id)).await
}
#[tauri::command]
pub async fn advance_fake_motor_recording(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeRecordingSnapshot, String> {
    on_worker(app, move |controller| controller.advance(&attempt_id)).await
}
#[tauri::command]
pub async fn stop_finite_recording(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeRecordingSnapshot, String> {
    on_worker(app, move |controller| controller.stop(&attempt_id)).await
}
#[tauri::command]
pub async fn finalize_finite_recording(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeRecordingSnapshot, String> {
    on_worker(app, move |controller| controller.finish(&attempt_id)).await
}
#[tauri::command]
pub async fn forget_finite_recording(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<(), String> {
    on_worker(app, move |controller| controller.forget(&attempt_id)).await
}
#[tauri::command]
pub async fn reopen_finite_recording(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<ReopenedRecording, String> {
    on_worker(app, move |controller| controller.reopen(&attempt_id)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_application::{MAX_FINITE_RECORDING_ATTEMPTS, RecordingStorageSettings};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct Directory(PathBuf);
    impl Directory {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "cansim-native-recording-{}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn settings(&self, name: &str) -> RecordingStorageSettings {
            RecordingStorageSettings::resolve(self.0.join(name), None).unwrap()
        }
    }
    impl Drop for Directory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn start_step_stop_finalize_reopen_has_explicit_source_and_exact_dto_fields() {
        let dir = Directory::new();
        let mut controller = Controller::new("native_test").unwrap();
        let started = controller.start(&dir.settings("default")).unwrap();
        let id = started.attempt_id.clone();
        assert_eq!(started.state, RecordingState::Capturing);
        assert_eq!(started.sink_acknowledged_facts, "0");
        assert!(started.source_label.contains("Fake"));
        assert!(controller.reopen(&id).is_err());
        assert!(
            controller.finish(&id).is_err(),
            "native finalization requires an explicit Stop"
        );
        for expected in 1..=4 {
            let health = controller.advance(&id).unwrap();
            assert_eq!(health.fixture_events_written, expected);
            assert_eq!(health.sink_acknowledged_facts, expected.to_string());
        }
        let exhausted = controller.status(&id).unwrap();
        assert!(exhausted.fixture_exhausted);
        assert!(controller.advance(&id).is_err());
        assert_eq!(controller.status(&id).unwrap(), exhausted);
        controller.stop(&id).unwrap();
        let prefix = controller.reopen(&id).unwrap();
        assert_eq!(prefix.disposition, "uncleanVerifiedPrefix");
        assert_eq!(prefix.facts.len(), 4);
        assert_eq!(prefix.samples.len(), 2);
        assert_eq!(prefix.source_history_exhausted, None);
        assert_ne!(
            prefix.samples[0].segment, prefix.samples[1].segment,
            "loss must break connectors"
        );
        assert!(controller.advance(&id).is_err());
        controller.finish(&id).unwrap();
        let analysis = controller.reopen(&id).unwrap();
        assert_eq!(analysis.disposition, "finalized");
        assert_eq!(
            analysis.facts[1].frame.as_ref().unwrap().payload,
            vec![125, 0, 213, 2, 3, 0, 100, 0]
        );
        let health = serde_json::to_value(controller.status(&id).unwrap()).unwrap();
        assert_eq!(health["state"], "finalized");
        assert_eq!(health["fixtureEventsWritten"], 4);
        assert_eq!(health["sinkAcknowledgedFacts"], "4");
        assert!(health["firstFailure"].is_null());
        let dto = serde_json::to_value(analysis).unwrap();
        assert!(dto["sourceHistoryExhausted"].is_null());
        assert_eq!(dto["facts"][1]["appendSequence"], "2");
        assert_eq!(dto["samples"][0]["deviceTimeUs"], "200000");
    }

    #[test]
    fn destination_binding_unknown_tokens_duplicate_start_and_terminal_forget() {
        let dir = Directory::new();
        let mut controller = Controller::new("binding").unwrap();
        let started = controller.start(&dir.settings("old")).unwrap();
        let id = started.attempt_id.clone();
        assert!(controller.start(&dir.settings("new")).is_err());
        assert!(!dir.0.join("new").exists());
        for invalid in ["", "0", "01", "../escape", "+1", "18446744073709551616"] {
            assert!(controller.advance(invalid).is_err());
            assert!(controller.stop(invalid).is_err());
            assert!(controller.finish(invalid).is_err());
            assert!(controller.reopen(invalid).is_err());
            assert!(controller.forget(invalid).is_err());
        }
        assert_eq!(controller.status(&id).unwrap(), started);
        assert!(controller.forget(&id).is_err());
        controller.advance(&id).unwrap();
        controller.stop(&id).unwrap();
        assert!(controller.forget(&id).is_err());
        controller.finish(&id).unwrap();
        let next = controller.start(&dir.settings("new")).unwrap();
        assert!(PathBuf::from(next.destination).starts_with(dir.0.join("new")));
        assert_eq!(
            controller.status(&id).unwrap().destination,
            started.destination
        );
        controller.forget(&id).unwrap();
        assert!(PathBuf::from(started.destination).exists());
        assert!(controller.status(&id).is_err());
    }

    #[test]
    fn append_obstruction_latches_failure_without_advancing_fixture_or_retrying() {
        let dir = Directory::new();
        let mut controller = Controller::new("fault").unwrap();
        let started = controller.start(&dir.settings("root")).unwrap();
        let id = started.attempt_id.clone();
        controller.advance(&id).unwrap();
        std::fs::write(
            PathBuf::from(&started.destination)
                .join("physical_stream_chunks/00000000000000000002.chunk.v1"),
            b"obstruction",
        )
        .unwrap();
        let error = controller.advance(&id).unwrap_err();
        assert!(error.contains(&started.destination));
        let failed = controller.status(&id).unwrap();
        assert_eq!(failed.state, RecordingState::Failed);
        assert_eq!(failed.fixture_events_written, 1);
        assert_eq!(failed.sink_acknowledged_facts, "1");
        assert!(failed.first_failure.is_some());
        assert!(controller.advance(&id).is_err());
        assert!(controller.finish(&id).is_err());
        assert_eq!(controller.status(&id).unwrap(), failed);
        assert_eq!(controller.reopen(&id).unwrap().facts.len(), 1);
        assert!(controller.start(&dir.settings("root")).is_ok());
    }

    #[test]
    fn bounded_retention_refuses_start_without_creating_or_evicting_artifacts() {
        let dir = Directory::new();
        let mut controller = Controller::new("capacity").unwrap();
        for _ in 0..MAX_FINITE_RECORDING_ATTEMPTS {
            let id = controller.start(&dir.settings("root")).unwrap().attempt_id;
            controller.stop(&id).unwrap();
            controller.finish(&id).unwrap();
        }
        assert_eq!(
            controller.list().unwrap().len(),
            MAX_FINITE_RECORDING_ATTEMPTS
        );
        assert!(controller.start(&dir.settings("untouched")).is_err());
        assert!(!dir.0.join("untouched").exists());
    }

    #[test]
    fn persisted_policy_is_used_and_malformed_preference_creates_no_capture() {
        let dir = Directory::new();
        let default = dir.0.join("default");
        let custom = dir.0.join("custom");
        let preference = dir.0.join("preference.json");
        std::fs::write(
            &preference,
            serde_json::to_vec(&serde_json::json!({"version":1,"customDirectory":custom})).unwrap(),
        )
        .unwrap();
        let policy = crate::recording_settings::load_policy(&default, &preference).unwrap();
        let mut controller = Controller::new("prefs").unwrap();
        let started = controller.start(&policy).unwrap();
        assert!(PathBuf::from(started.destination).starts_with(&custom));
        assert!(!default.exists());
        std::fs::write(&preference, b"invalid").unwrap();
        assert!(crate::recording_settings::load_policy(&default, &preference).is_err());
        assert_eq!(controller.list().unwrap().len(), 1);
    }
}
