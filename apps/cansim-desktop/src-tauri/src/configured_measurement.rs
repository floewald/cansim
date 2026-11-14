//! Session-bound, virtual-only configured-node measurement.
use cansim_application::ConfiguredNodeMeasurement;
use cansim_workspace_local::ConfiguredOperation as Operation;
use cansim_workspace_local::PortableProject;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub(crate) struct NativeConfiguredMeasurement(Mutex<Owner>);
#[derive(Default)]
struct Owner {
    current: Option<(
        String,
        String,
        ConfiguredNodeMeasurement,
        Option<Arc<PortableProject>>,
    )>,
    bindings: Vec<(String, Arc<PortableProject>)>,
}

impl NativeConfiguredMeasurement {
    pub(crate) fn register_project(&self, project: PortableProject) -> Result<String, String> {
        let mut owner = self.0.lock().map_err(|_| "measurement lock unavailable")?;
        if owner.bindings.len() >= 32 {
            return Err("portable preview limit reached; close an unused preview".into());
        }
        let token = uuid::Uuid::new_v4().to_string();
        owner.bindings.push((token.clone(), Arc::new(project)));
        Ok(token)
    }
    pub(crate) fn release_project(&self, token: &str) -> Result<(), String> {
        let mut owner = self.0.lock().map_err(|_| "measurement lock unavailable")?;
        owner.bindings.retain(|(id, _)| id != token);
        Ok(())
    }
    #[cfg(test)]
    fn start(&self, document: &str) -> Result<Value, String> {
        self.start_bound(document, None)
    }
    fn start_bound(&self, document: &str, binding_token: Option<&str>) -> Result<Value, String> {
        let bench = cansim_workspace_local::parse_servo_workbench_json(document.as_bytes())?;
        let measurement = ConfiguredNodeMeasurement::start(&bench)?;
        let mut owner = self.0.lock().map_err(|_| "measurement lock unavailable")?;
        if owner.current.is_some() {
            return Err("measurement already running".into());
        }
        let binding = match binding_token {
            Some(token) => {
                let project = owner
                    .bindings
                    .iter()
                    .find(|(id, _)| id == token)
                    .map(|(_, p)| Arc::clone(p))
                    .ok_or("unknown portable project binding")?;
                if project.bench != bench {
                    return Err("portable binding does not match the run bench".into());
                }
                Some(project)
            }
            None => None,
        };
        let id = uuid::Uuid::new_v4().to_string();
        let digest = cansim_workspace_local::configured_document_sha256(document.as_bytes());
        let state = report_json(&measurement, &digest, binding.as_deref())?;
        owner.current = Some((id.clone(), digest, measurement, binding));
        Ok(json!({"sessionId":id,"state":state}))
    }
    fn operate(&self, id: &str, operation: Operation) -> Result<Value, String> {
        let mut owner = self.0.lock().map_err(|_| "measurement lock unavailable")?;
        let (_, digest, measurement, binding) = owner
            .current
            .as_mut()
            .filter(|(current, _, _, _)| current == id)
            .ok_or("stale measurement session")?;
        operation.apply(measurement)?;
        report_json(measurement, digest, binding.as_deref())
    }
    fn current(&self) -> Result<Option<Value>, String> {
        let owner = self.0.lock().map_err(|_| "measurement lock unavailable")?;
        owner
            .current
            .as_ref()
            .map(|(id, digest, measurement, binding)| {
                report_json(measurement, digest, binding.as_deref())
                    .map(|state| json!({"sessionId":id,"state":state}))
            })
            .transpose()
    }
    fn get(&self, id: &str) -> Result<Value, String> {
        let owner = self.0.lock().map_err(|_| "measurement lock unavailable")?;
        let (_, digest, measurement, binding) = owner
            .current
            .as_ref()
            .filter(|(current, _, _, _)| current == id)
            .ok_or("stale measurement session")?;
        report_json(measurement, digest, binding.as_deref())
    }
    fn stop(&self, id: &str) -> Result<Value, String> {
        let mut owner = self.0.lock().map_err(|_| "measurement lock unavailable")?;
        if owner
            .current
            .as_ref()
            .is_none_or(|(current, _, _, _)| current != id)
        {
            return Err("stale measurement session".into());
        }
        let (_, digest, mut measurement, binding) =
            owner.current.take().expect("session checked above");
        measurement.stop();
        report_json(&measurement, &digest, binding.as_deref())
    }
}
fn report_json(
    measurement: &ConfiguredNodeMeasurement,
    digest: &str,
    binding: Option<&PortableProject>,
) -> Result<Value, String> {
    let report = measurement.report();
    let mut value = cansim_workspace_local::configured_measurement_json(&report, digest);
    if let Some(project) = binding {
        value["project"] = json!({"arxml_sha256":project.arxml_sha256,"panel_source_sha256":project.panel_sha256,"panel_definition_sha256":project.panel_definition_sha256,"panel":project.panel,"signal_samples":project.signal_samples(&report)?});
    }
    Ok(value)
}
#[tauri::command]
pub(crate) fn start_configured_measurement(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    document: String,
    binding_token: Option<String>,
) -> Result<Value, String> {
    owner.start_bound(&document, binding_token.as_deref())
}
#[tauri::command]
pub(crate) fn operate_configured_measurement(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    session_id: String,
    operation: Operation,
) -> Result<Value, String> {
    owner.operate(&session_id, operation)
}
#[tauri::command]
pub(crate) fn current_configured_measurement(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
) -> Result<Option<Value>, String> {
    owner.current()
}
#[tauri::command]
pub(crate) fn get_configured_measurement(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    session_id: String,
) -> Result<Value, String> {
    owner.get(&session_id)
}
#[tauri::command]
pub(crate) fn stop_configured_measurement(
    owner: tauri::State<'_, NativeConfiguredMeasurement>,
    session_id: String,
) -> Result<Value, String> {
    owner.stop(&session_id)
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert_eq!(native, expected);
    }
}
