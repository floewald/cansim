//! Explicit virtual-only workspace adapter; no physical lease or adapter handle.

use crate::workspace_panel::{PanelValues, ProjectedWorkspacePanel};
use cansim_application::{
    MotorWorkspaceDefinition, MotorWorkspacePhase, MotorWorkspaceSession,
    MotorWorkspaceSessionSnapshot,
};
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    sync::{Arc, Mutex},
};

const BUNDLED: &[u8] = include_bytes!("../../../../examples/motor-workspace/bench.workspace.json");

#[derive(Default, Clone)]
pub(crate) struct NativeVirtualMotorWorkspace(Arc<Mutex<Owner>>);
#[derive(Default)]
struct Owner {
    next: u64,
    current: Option<OwnedSession>,
}
struct OwnedSession {
    id: u64,
    session: MotorWorkspaceSession,
}

#[derive(Debug, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(crate) enum Control {
    // Struct variants make serde reject extra fields even on no-argument
    // commands; internally tagged unit variants otherwise ignore those keys.
    Start {},
    Stop {},
    Advance { delta_ms: u64 },
    Target { action_id: String },
    NewRun {},
}

impl Owner {
    fn selected(&mut self, token: &str) -> Result<&mut OwnedSession, String> {
        let id = token
            .parse::<u64>()
            .ok()
            .filter(|id| *id > 0 && id.to_string() == token)
            .ok_or("invalid virtual workspace token")?;
        self.current
            .as_mut()
            .filter(|current| current.id == id)
            .ok_or_else(|| {
                "virtual workspace selection is stale; open or refresh the current run".into()
            })
    }

    fn refuse_running_replacement(&self) -> Result<(), String> {
        if let Some(current) = &self.current
            && current.session.snapshot().map_err(|e| e.to_string())?.phase
                == MotorWorkspacePhase::Running
        {
            return Err(
                "Stop the running virtual workspace before opening or creating another run".into(),
            );
        }
        Ok(())
    }

    fn install(&mut self, definition: MotorWorkspaceDefinition) -> Result<Snapshot, String> {
        self.refuse_running_replacement()?;
        let id = self
            .next
            .checked_add(1)
            .ok_or("virtual workspace token limit reached")?;
        self.current = Some(OwnedSession {
            id,
            session: MotorWorkspaceSession::new(definition),
        });
        self.next = id;
        self.current.as_ref().expect("installed session").snapshot()
    }
}

impl NativeVirtualMotorWorkspace {
    fn load(&self, path: Option<&str>) -> Result<Snapshot, String> {
        self.0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .refuse_running_replacement()?;
        // I/O and parsing stay outside the owner lock. Revalidate before install
        // because another Start could have happened while reading the file.
        let definition = match path {
            None => cansim_workspace_local::parse_motor_workspace_json(BUNDLED)?,
            Some(path) => {
                if path.len() > 4096 || !Path::new(path).is_absolute() {
                    return Err(
                        "use an absolute generated JSON file path (at most4096 bytes)".into(),
                    );
                }
                cansim_workspace_local::read_motor_workspace(Path::new(path))?
            }
        };
        self.0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .install(definition)
    }

    fn get(&self, token: &str) -> Result<Snapshot, String> {
        self.0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .selected(token)?
            .snapshot()
    }

    fn current(&self) -> Result<Snapshot, String> {
        // Explicit passive recovery after a lost replacement reply or webview
        // reload. This transfers presentation identity, never starts a run.
        self.0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .current
            .as_ref()
            .ok_or("no virtual workspace is open")?
            .snapshot()
    }

    fn control(&self, token: &str, action: Control) -> Result<Snapshot, String> {
        let mut owner = self
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?;
        if matches!(action, Control::NewRun {}) {
            let definition = owner.selected(token)?.session.definition().clone();
            return owner.install(definition);
        }
        let selected = owner.selected(token)?;
        let result = match action {
            Control::Start {} => selected.session.start(),
            Control::Stop {} => selected.session.stop(),
            Control::Advance { delta_ms } => selected.session.advance_by_ms(delta_ms),
            Control::Target { action_id } => selected.session.apply_action(&action_id),
            Control::NewRun {} => unreachable!("handled before borrowing the current run"),
        };
        result.map_err(|e| e.to_string())?;
        selected.snapshot()
    }
}

impl OwnedSession {
    fn snapshot(&self) -> Result<Snapshot, String> {
        Ok(Snapshot::from_application(
            self.id,
            self.session.snapshot().map_err(|e| e.to_string())?,
        ))
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Snapshot {
    token: String,
    name: String,
    phase: &'static str,
    virtual_time_ns: String,
    status_period_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    cyclic_command: Option<CyclicCommand>,
    actions: Vec<Action>,
    #[serde(skip_serializing_if = "Option::is_none")]
    panel: Option<ProjectedWorkspacePanel>,
    requested_target_ticks: Option<u16>,
    latest_status: Option<Status>,
    observations: Vec<Observation>,
    total_observations: String,
    omitted_observations: String,
    admitted_commands: usize,
    fault: Option<String>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Action {
    id: String,
    target_ticks: u16,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CyclicCommand {
    name: String,
    signal_name: String,
    period_ms: u64,
    transmitted_commands: String,
    status_samples: Vec<Status>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    raw_sequence: String,
    at_ns: String,
    target_ticks: u16,
    actual_ticks: u16,
    moving: bool,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Observation {
    sequence: String,
    at_ns: String,
    identifier: u32,
    data: Vec<u8>,
}

impl Snapshot {
    fn from_application(id: u64, report: MotorWorkspaceSessionSnapshot) -> Self {
        let phase = match report.phase {
            MotorWorkspacePhase::Ready => "ready",
            MotorWorkspacePhase::Running => "running",
            MotorWorkspacePhase::Stopped => "stopped",
            MotorWorkspacePhase::Completed => "completed",
            MotorWorkspacePhase::Faulted => "faulted",
        };
        Self {
            // Resolve widget values from this exact native snapshot, never
            // from button echoes, a previous token or the displayed raw page.
            panel: report.panel.as_ref().map(|panel| {
                ProjectedWorkspacePanel::new(
                    panel,
                    &PanelValues {
                        requested: report.requested_target_ticks,
                        reported_target: report
                            .latest_status
                            .as_ref()
                            .map(|status| status.target_ticks),
                        reported_actual: report
                            .latest_status
                            .as_ref()
                            .map(|status| status.actual_ticks),
                        status_available: report.latest_status.is_some(),
                    },
                )
            }),
            token: id.to_string(),
            name: report.name,
            phase,
            virtual_time_ns: report.virtual_time_ns.to_string(),
            status_period_ms: report.status_period_ms,
            cyclic_command: report.cyclic_command.map(|command| CyclicCommand {
                name: command.name,
                signal_name: command.signal.name,
                period_ms: command.period_ms,
                transmitted_commands: report.transmitted_commands.to_string(),
                status_samples: report
                    .status_samples
                    .into_iter()
                    .map(|status| Status {
                        raw_sequence: status.raw_sequence.to_string(),
                        at_ns: status.at_ns.to_string(),
                        target_ticks: status.target_ticks,
                        actual_ticks: status.actual_ticks,
                        moving: status.moving,
                    })
                    .collect(),
            }),
            actions: report
                .actions
                .into_iter()
                .map(|action| Action {
                    id: action.id,
                    target_ticks: action.target_ticks,
                })
                .collect(),
            requested_target_ticks: report.requested_target_ticks,
            latest_status: report.latest_status.map(|status| Status {
                raw_sequence: status.raw_sequence.to_string(),
                at_ns: status.at_ns.to_string(),
                target_ticks: status.target_ticks,
                actual_ticks: status.actual_ticks,
                moving: status.moving,
            }),
            observations: report
                .observations
                .into_iter()
                .map(|raw| Observation {
                    sequence: raw.sequence.to_string(),
                    at_ns: raw.at_ns.to_string(),
                    identifier: raw.observation.frame().identifier().raw(),
                    data: raw
                        .observation
                        .frame()
                        .payload()
                        .unwrap_or_default()
                        .to_vec(),
                })
                .collect(),
            total_observations: report.total_observations.to_string(),
            omitted_observations: report.omitted_observations.to_string(),
            admitted_commands: report.admitted_commands,
            fault: report.fault,
        }
    }
}

#[tauri::command]
pub(crate) async fn load_virtual_motor_workspace(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    path: Option<String>,
) -> Result<Snapshot, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || state.load(path.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) fn get_virtual_motor_workspace(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    token: Option<String>,
) -> Result<Snapshot, String> {
    match token {
        Some(token) => state.get(&token),
        None => state.current(),
    }
}
#[tauri::command]
pub(crate) fn control_virtual_motor_workspace(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    token: String,
    action: Control,
) -> Result<Snapshot, String> {
    state.control(&token, action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cyclic_workspace_real_generator_owner_and_panel_dto_contract() {
        use std::{fs, process::Command};
        let directory =
            std::env::temp_dir().join(format!("cansim-native-cyclic-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("workspace.json");
        let examples =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/motor-workspace");
        let generated = Command::new("python3")
            .arg(examples.join("generate.py"))
            .arg("--workspace")
            .arg(examples.join("cyclic"))
            .arg("--output")
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            generated.status.success(),
            "{}",
            String::from_utf8_lossy(&generated.stderr)
        );
        let native = NativeVirtualMotorWorkspace::default();
        let ready = native.load(Some(path.to_str().unwrap())).unwrap();
        native.control(&ready.token, Control::Start {}).unwrap();
        let staged = native
            .control(
                &ready.token,
                Control::Target {
                    action_id: "high".into(),
                },
            )
            .unwrap();
        assert_eq!(staged.total_observations, "0");
        assert!(staged.latest_status.is_none());
        let observed = native
            .control(&ready.token, Control::Advance { delta_ms: 100 })
            .unwrap();
        let golden: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/cyclic-virtual-motor-workspace.json"
        ))
        .unwrap();
        assert_eq!(
            serde_json::json!({"ready": ready, "observed": observed}),
            golden
        );
        let before = serde_json::to_value(native.get(&ready.token).unwrap()).unwrap();
        assert_eq!(
            serde_json::to_value(native.current().unwrap()).unwrap(),
            before
        );
        assert!(
            native.load(Some(path.to_str().unwrap())).is_err(),
            "running owner cannot be replaced"
        );
        native.control(&ready.token, Control::Stop {}).unwrap();
        assert!(
            native
                .control(&ready.token, Control::Advance { delta_ms: 100 })
                .is_err()
        );
        let fresh = native.control(&ready.token, Control::NewRun {}).unwrap();
        assert_ne!(fresh.token, ready.token);
        assert_eq!(
            fresh.cyclic_command.as_ref().unwrap().transmitted_commands,
            "0"
        );
        assert!(fresh.requested_target_ticks.is_none());
        assert!(native.control(&ready.token, Control::Start {}).is_err());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn defined_virtual_panel_python_native_dto_and_lifecycle_contract() {
        use std::{fs, process::Command};
        let temp = std::env::temp_dir().join(format!("cansim-native-panel-{}", std::process::id()));
        fs::create_dir(&temp).unwrap();
        let path = temp.join("workspace.json");
        let examples =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/motor-workspace");
        let generated = Command::new("python3")
            .arg(examples.join("generate.py"))
            .arg("--workspace")
            .arg(examples.join("servo"))
            .arg("--output")
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            generated.status.success(),
            "{}",
            String::from_utf8_lossy(&generated.stderr)
        );
        let native = NativeVirtualMotorWorkspace::default();
        let ready = native.load(Some(path.to_str().unwrap())).unwrap();
        assert_eq!(ready.phase, "ready");
        assert_eq!(ready.total_observations, "0");
        native.control(&ready.token, Control::Start {}).unwrap();
        native
            .control(
                &ready.token,
                Control::Target {
                    action_id: "high".into(),
                },
            )
            .unwrap();
        let requested = native.get(&ready.token).unwrap();
        assert!(
            requested.latest_status.is_none(),
            "intent must not fabricate received state"
        );
        native
            .control(&ready.token, Control::Advance { delta_ms: 100 })
            .unwrap();
        let observed = native.get(&ready.token).unwrap();
        let golden: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/defined-virtual-motor-workspace.json"
        ))
        .unwrap();
        assert_eq!(
            serde_json::json!({"ready":ready,"observed":observed}),
            golden
        );
        // Status/projections do not disappear when subsequent command frames
        // evict its original raw row from the bounded presentation window.
        for _ in 0..70 {
            native
                .control(
                    &ready.token,
                    Control::Target {
                        action_id: "low".into(),
                    },
                )
                .unwrap();
        }
        let evicted = serde_json::to_value(native.get(&ready.token).unwrap()).unwrap();
        assert_eq!(evicted["omittedObservations"], "8");
        assert_eq!(evicted["panel"]["widgets"][2]["value"], 400);
        assert_eq!(evicted["panel"]["widgets"][3]["value"], 600);
        assert_eq!(evicted["panel"]["widgets"][4]["value"], 10);
        assert_eq!(evicted["latestStatus"]["rawSequence"], "7");
        assert!(
            !evicted["observations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|raw| raw["sequence"] == "7")
        );
        // The panel uses the same admission gates and native token; no new command API.
        assert!(
            native
                .control(
                    "999",
                    Control::Target {
                        action_id: "high".into()
                    }
                )
                .is_err()
        );
        native.control(&ready.token, Control::Stop {}).unwrap();
        let stopped = serde_json::to_value(native.get(&ready.token).unwrap()).unwrap();
        assert!(
            native
                .control(
                    &ready.token,
                    Control::Target {
                        action_id: "high".into()
                    }
                )
                .is_err()
        );
        fs::write(
            &path,
            r#"{"version":2,"panel":{"title":"bad","widgets":[]}}"#,
        )
        .unwrap();
        assert!(native.load(Some(path.to_str().unwrap())).is_err());
        assert_eq!(
            serde_json::to_value(native.current().unwrap()).unwrap(),
            stopped
        );
        let fresh = native.control(&ready.token, Control::NewRun {}).unwrap();
        assert_ne!(fresh.token, ready.token);
        assert_eq!(
            serde_json::to_value(fresh.panel.unwrap()).unwrap()["widgets"]
                .as_array()
                .unwrap()
                .len(),
            6
        );
        assert!(fresh.latest_status.is_none());
        assert!(native.get(&ready.token).is_err());
        fs::remove_file(path).unwrap();
        fs::remove_dir(temp).unwrap();
    }

    #[test]
    fn virtual_motor_workspace_panel_contract() {
        let native = NativeVirtualMotorWorkspace::default();
        let ready = native.load(None).unwrap();
        for json in [
            r#"{"kind":"start"}"#,
            r#"{"kind":"target","actionId":"direction_1"}"#,
            r#"{"kind":"advance","deltaMs":100}"#,
        ] {
            native
                .control(&ready.token, serde_json::from_str(json).unwrap())
                .unwrap();
        }
        let observed = native.get(&ready.token).unwrap();
        for json in [
            r#"{"kind":"start","port":"forbidden"}"#,
            r#"{"kind":"target","action_id":"direction_1"}"#,
        ] {
            assert!(serde_json::from_str::<Control>(json).is_err());
        }
        // This real producer's serialized DTO is also consumed by the real
        // panel's browserless test; no separately handwritten agreement.
        let golden: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/virtual-motor-workspace.json"
        ))
        .unwrap();
        assert_eq!(
            serde_json::json!({"ready":ready,"observed":observed}),
            golden
        );
    }

    #[test]
    fn virtual_motor_workspace_lifecycle_rejects_stale_and_running_replacement() {
        let native = NativeVirtualMotorWorkspace::default();
        let opened = native.load(None).unwrap();
        assert_eq!(opened.phase, "ready");
        let passive = native.get(&opened.token).unwrap();
        assert_eq!(passive.virtual_time_ns, "0");
        native.control(&opened.token, Control::Start {}).unwrap();
        native
            .control(
                &opened.token,
                Control::Target {
                    action_id: "direction_1".into(),
                },
            )
            .unwrap();
        let old = native.get(&opened.token).unwrap();
        assert!(native.load(None).is_err());
        assert!(native.control(&opened.token, Control::NewRun {}).is_err());
        assert!(native.control("01", Control::Stop {}).is_err());
        assert!(native.control("999", Control::Stop {}).is_err());
        assert_eq!(
            native.get(&opened.token).unwrap().virtual_time_ns,
            old.virtual_time_ns
        );
        let stepped = native
            .control(&opened.token, Control::Advance { delta_ms: 100 })
            .unwrap();
        assert_eq!(stepped.latest_status.unwrap().actual_ticks, 10);
        native.control(&opened.token, Control::Stop {}).unwrap();
        assert!(
            native
                .control(
                    &opened.token,
                    Control::Target {
                        action_id: "direction_2".into()
                    }
                )
                .is_err()
        );
        let fresh = native.control(&opened.token, Control::NewRun {}).unwrap();
        assert_ne!(fresh.token, opened.token);
        assert_eq!(fresh.phase, "ready");
        assert!(fresh.latest_status.is_none());
        assert!(native.get(&opened.token).is_err());
        let recovered = native.current().unwrap();
        assert_eq!(recovered.token, fresh.token);
        assert_eq!(recovered.virtual_time_ns, "0");
        assert_eq!(recovered.phase, "ready");
    }

    #[test]
    fn virtual_motor_workspace_python_file_and_bundled_definition_agree() {
        use std::{fs, process::Command};
        let temp =
            std::env::temp_dir().join(format!("cansim-native-workspace-{}", std::process::id()));
        fs::create_dir(&temp).unwrap();
        let path = temp.join("bench.json");
        let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../examples/motor-workspace/define.py");
        let result = Command::new("python3")
            .arg(script)
            .arg("--output")
            .arg(&path)
            .output()
            .unwrap();
        assert!(result.status.success());
        assert_eq!(
            cansim_workspace_local::read_motor_workspace(&path)
                .unwrap()
                .spec(),
            cansim_workspace_local::parse_motor_workspace_json(BUNDLED)
                .unwrap()
                .spec()
        );
        let native = NativeVirtualMotorWorkspace::default();
        let report = native.load(Some(path.to_str().unwrap())).unwrap();
        assert_eq!(report.name, "Virtual motor bench");
        fs::write(&path, b"{\"mode\":\"physical\"}").unwrap();
        assert!(native.load(Some(path.to_str().unwrap())).is_err());
        assert_eq!(native.get(&report.token).unwrap().token, report.token);
        fs::remove_file(&path).unwrap();
        fs::remove_dir(&temp).unwrap();
    }
}
