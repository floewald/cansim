//! Thin native adapter for the exact configured owner shared with MCP.
use cansim_workspace_local::{
    ConfiguredOperation as Operation, ConfiguredScopeDto, ConfiguredWorkspace, PortableProject,
};
use serde_json::Value;
use std::sync::{Arc, Mutex};
#[derive(Clone, Default)]
pub(crate) struct NativeConfiguredMeasurement(pub(crate) Arc<Mutex<ConfiguredWorkspace>>);
impl NativeConfiguredMeasurement {
    pub(crate) fn register_project(&self, project: PortableProject) -> Result<String, String> {
        self.0
            .lock()
            .map_err(|_| "measurement lock unavailable")?
            .register_project(project)
    }
    pub(crate) fn release_project(&self, token: &str) -> Result<(), String> {
        self.0
            .lock()
            .map_err(|_| "measurement lock unavailable")?
            .release_project(token);
        Ok(())
    }
    #[cfg(test)]
    fn start(&self, document: &str) -> Result<Value, String> {
        self.start_bound(document, None)
    }
    #[cfg(test)]
    fn start_bound(&self, document: &str, binding: Option<&str>) -> Result<Value, String> {
        let mut owner = self.0.lock().unwrap();
        let scope = owner.scope();
        owner.start(&scope, document, binding)
    }
    #[cfg(test)]
    fn operate(&self, id: &str, op: Operation) -> Result<Value, String> {
        let mut owner = self.0.lock().unwrap();
        let scope = owner.scope();
        owner.operate(&scope, id, op)
    }
    #[cfg(test)]
    fn stop(&self, id: &str) -> Result<Value, String> {
        let mut owner = self.0.lock().unwrap();
        let scope = owner.scope();
        owner.stop(&scope, id)
    }
    #[cfg(test)]
    fn current(&self) -> Result<Option<Value>, String> {
        self.0.lock().unwrap().current()
    }
    #[cfg(test)]
    fn get(&self, id: &str) -> Result<Value, String> {
        self.0.lock().unwrap().get(id)
    }
}
#[tauri::command]
pub(crate) fn inspect_configured_workspace(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
) -> Result<Value, String> {
    owner
        .0
        .lock()
        .map_err(|_| "measurement lock unavailable")?
        .inspect()
}
#[tauri::command]
pub(crate) async fn start_configured_measurement(
    app: tauri::AppHandle,
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    scope: ConfiguredScopeDto,
    document: String,
    binding_token: Option<String>,
) -> Result<Value, String> {
    let owner = owner.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let settings = crate::recording_settings::resolve_for_start(&app)?;
        let mut o = owner.0.lock().map_err(|_| "measurement lock unavailable")?;
        o.bind_archive_root(settings.effective_directory().join("configured-runs"))?;
        o.start(&scope, &document, binding_token.as_deref())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) fn operate_configured_measurement(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    scope: ConfiguredScopeDto,
    session_id: String,
    operation: Operation,
) -> Result<Value, String> {
    owner
        .0
        .lock()
        .map_err(|_| "measurement lock unavailable")?
        .operate(&scope, &session_id, operation)
}
#[tauri::command]
pub(crate) fn current_configured_measurement(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
) -> Result<Option<Value>, String> {
    owner
        .0
        .lock()
        .map_err(|_| "measurement lock unavailable")?
        .current()
}
#[tauri::command]
pub(crate) fn get_configured_measurement(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    session_id: String,
) -> Result<Value, String> {
    owner
        .0
        .lock()
        .map_err(|_| "measurement lock unavailable")?
        .get(&session_id)
}
#[tauri::command]
pub(crate) fn stop_configured_measurement(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    scope: ConfiguredScopeDto,
    session_id: String,
) -> Result<Value, String> {
    owner
        .0
        .lock()
        .map_err(|_| "measurement lock unavailable")?
        .stop(&scope, &session_id)
}
#[tauri::command]
pub(crate) fn save_configured_recording(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    scope: ConfiguredScopeDto,
    session_id: String,
) -> Result<Value, String> {
    owner
        .0
        .lock()
        .map_err(|_| "measurement lock unavailable")?
        .archive_save(&scope, &session_id)
}
#[tauri::command]
pub(crate) async fn list_configured_recordings(
    app: tauri::AppHandle,
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
) -> Result<Value, String> {
    let owner = owner.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let settings = crate::recording_settings::resolve_for_start(&app)?;
        let mut o = owner.0.lock().map_err(|_| "measurement lock unavailable")?;
        o.bind_archive_root(settings.effective_directory().join("configured-runs"))?;
        o.archive_list()
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) fn open_configured_recording(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    recording_id: String,
) -> Result<Value, String> {
    owner
        .0
        .lock()
        .map_err(|_| "measurement lock unavailable")?
        .archive_open(&recording_id)
}
#[tauri::command]
pub(crate) fn configured_recording_job(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    job_id: String,
) -> Result<Value, String> {
    owner
        .0
        .lock()
        .map_err(|_| "measurement lock unavailable")?
        .archive_job(&job_id)
}

#[tauri::command]
pub(crate) fn query_configured_recording(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    query: cansim_workspace_local::ConfiguredHistoryQueryDto,
) -> Result<Value, String> {
    owner
        .0
        .lock()
        .map_err(|_| "measurement lock unavailable")?
        .archive_query(&query)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    const DOCUMENT: &str = include_str!("../../../../examples/servo-workbench/body-can.bench.json");
    #[test]
    fn binding_is_frozen_and_rejects_foreign_bench_and_token() {
        let owner = NativeConfiguredMeasurement::default();
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/door-project");
        let project = cansim_workspace_local::load_portable_project(&folder).unwrap();
        let document = String::from_utf8(
            cansim_workspace_local::serialize_servo_workbench_json(&project.bench).unwrap(),
        )
        .unwrap();
        let token = owner.register_project(project).unwrap();
        assert!(owner.start_bound(DOCUMENT, Some(&token)).is_err());
        assert!(owner.start_bound(&document, Some("foreign")).is_err());
        let started = owner.start_bound(&document, Some(&token)).unwrap();
        let id = started["sessionId"].as_str().unwrap();
        let report = owner
            .operate(
                id,
                Operation::Send {
                    node_id: "lock_switch".into(),
                },
            )
            .unwrap();
        let sample = &report["project"]["signal_samples"][0];
        assert_eq!(sample["sequence"], report["observations"][1]["sequence"]);
        assert_eq!(sample["data"], json!([2, 0]));
        assert_eq!(sample["arxml_sha256"], report["project"]["arxml_sha256"]);
        assert_eq!(owner.current().unwrap().unwrap()["state"], report);
        owner.stop(id).unwrap();
    }
    #[test]
    fn cancelled_previews_release_capacity_without_invalidating_running_or_bound_projects() {
        let owner = NativeConfiguredMeasurement::default();
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/door-project");
        let load = || cansim_workspace_local::load_portable_project(&folder).unwrap();
        let project = load();
        let document = String::from_utf8(
            cansim_workspace_local::serialize_servo_workbench_json(&project.bench).unwrap(),
        )
        .unwrap();
        let retained = owner.register_project(project).unwrap();
        for _ in 0..40 {
            let temporary = owner.register_project(load()).unwrap();
            owner.release_project(&temporary).unwrap();
            owner.release_project(&temporary).unwrap();
        }
        let started = owner.start_bound(&document, Some(&retained)).unwrap();
        let id = started["sessionId"].as_str().unwrap();
        owner.release_project(&retained).unwrap();
        assert!(
            owner
                .operate(
                    id,
                    Operation::Send {
                        node_id: "lock_switch".into()
                    }
                )
                .unwrap()["project"]["signal_samples"]
                .is_array()
        );
        owner.stop(id).unwrap();
        assert!(owner.start_bound(&document, Some(&retained)).is_err());
    }
    #[test]
    fn sessions_are_immutable_and_stale_handles_cannot_control_replacements() {
        let owner = NativeConfiguredMeasurement::default();
        assert!(owner.current().unwrap().is_none());
        let started = owner.start(DOCUMENT).unwrap();
        let other_owner = NativeConfiguredMeasurement::default();
        let other = other_owner.start(DOCUMENT).unwrap();
        assert_ne!(started["sessionId"], other["sessionId"]);
        assert!(
            other_owner
                .get(started["sessionId"].as_str().unwrap())
                .is_err()
        );
        assert_eq!(owner.current().unwrap().unwrap(), started);
        assert_eq!(
            started["state"]["document_sha256"],
            cansim_workspace_local::configured_document_sha256(DOCUMENT.as_bytes())
        );
        assert_eq!(started["state"]["clock"], "virtual");
        let id = started["sessionId"].as_str().unwrap();
        assert!(owner.start(DOCUMENT).is_err());
        assert!(
            owner
                .operate(
                    id,
                    Operation::Send {
                        node_id: "missing".into()
                    }
                )
                .is_err()
        );
        let sent = owner
            .operate(
                id,
                Operation::Send {
                    node_id: "door_ecu".into(),
                },
            )
            .unwrap();
        assert_eq!(sent["observations"][0]["source"], "door_ecu");
        assert_eq!(owner.stop(id).unwrap()["running"], false);
        let next = owner.start(DOCUMENT).unwrap();
        assert_ne!(id, next["sessionId"].as_str().unwrap());
        assert!(
            owner
                .operate(id, Operation::Advance { delta_ms: 1 })
                .is_err()
        );
        assert!(owner.stop(id).is_err());
        assert!(owner.get(id).is_err());
        assert!(owner.get(next["sessionId"].as_str().unwrap()).is_ok());
        assert!(owner.stop(next["sessionId"].as_str().unwrap()).is_ok());
    }
}

#[cfg(test)]
mod parity_tests {
    use super::*;
    #[test]
    fn native_operations_match_isolated_shared_report() {
        let doc =
            include_str!("../../../../examples/servo-workbench/body-can-authenticated.bench.json");
        let owner = NativeConfiguredMeasurement::default();
        let start = owner.start(doc).unwrap();
        let id = start["sessionId"].as_str().unwrap();
        for _ in 0..2 {
            owner
                .operate(
                    id,
                    Operation::Send {
                        node_id: "lock_switch".into(),
                    },
                )
                .unwrap();
        }
        let native = owner.stop(id).unwrap();
        let bench = cansim_workspace_local::parse_servo_workbench_json(doc.as_bytes()).unwrap();
        let operations = [
            Operation::Send {
                node_id: "lock_switch".into(),
            },
            Operation::Send {
                node_id: "lock_switch".into(),
            },
        ];
        let report =
            cansim_workspace_local::run_configured_operations(&bench, &operations).unwrap();
        let expected = cansim_workspace_local::configured_measurement_json(
            &report,
            &cansim_workspace_local::configured_document_sha256(doc.as_bytes()),
        );
        let mut native = native;
        native.as_object_mut().unwrap().remove("scope");
        native.as_object_mut().unwrap().remove("session_id");
        assert_eq!(native, expected);
    }
}
