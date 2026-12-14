//! Explicit virtual-only workspace adapter; no physical lease or adapter handle.

use crate::workspace_panel::{PanelValues, ProjectedWorkspacePanel};
use cansim_application::{
    BackgroundVirtualWorkspace, MotorWorkspacePhase, VirtualAutomationOperation,
    VirtualAutomationSnapshot, VirtualRecordingSnapshot, VirtualWorkspaceJobSnapshot,
};
use cansim_automation::DesktopBridge;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

const BUNDLED: &[u8] = include_bytes!("../../../../examples/motor-workspace/bench.workspace.json");
const SERVO_EXAMPLE: &[u8] =
    include_bytes!("../../../../examples/motor-workspace/servo.workspace.json");

const ARXML_EXAMPLE: &str = include_str!("../../../../examples/arxml/virtual-servo.arxml");
const ARXML_LIMIT: usize = 32768;

fn arxml_selection_json(info: cansim_application::ArxmlSelectionInfo) -> serde_json::Value {
    serde_json::json!({"revision": info.revision.to_string(), "digest": info.digest, "channelPath": info.channel_path})
}

fn arxml_trace_json(value: cansim_application::ArxmlTraceProjection) -> serde_json::Value {
    use cansim_application::FrameDecodeOutcome;
    serde_json::json!({"instanceId":value.instance_id,"token":value.session_token.to_string(),
        "revision":value.session_revision.to_string(),"selectionRevision":value.selection_revision.to_string(),
        "digest":value.definition_digest,"channelPath":value.channel_path,"virtualTimeNs":value.virtual_time_ns.to_string(),
        "omittedObservations":value.omitted_observations.to_string(),"rows":value.rows.into_iter().map(|row| {
            let decode = match row.decode {
                FrameDecodeOutcome::NoMatchingMessage => serde_json::json!({"kind":"noMatch"}),
                FrameDecodeOutcome::Rejected {message_name, reason} => serde_json::json!({"kind":"rejected","messageName":message_name,"reason":format!("{reason:?}")}),
                FrameDecodeOutcome::Decoded(message) => serde_json::json!({"kind":"decoded","messageName":message.message_name(),"samples":message.samples().iter().map(|sample|serde_json::json!({"name":sample.signal_name(),"rawValue":sample.raw_value().to_string(),"enumLabel":sample.enum_label(),"physicalValue":sample.physical_value().map(|physical|serde_json::json!({"numerator":physical.numerator().to_string(),"denominator":physical.denominator().to_string(),"display":physical.display(),"unit":physical.unit()}))})).collect::<Vec<_>>()})
            };
            serde_json::json!({"sequence":row.source.sequence.to_string(),"atNs":row.source.at_ns.to_string(),"decode":decode})
        }).collect::<Vec<_>>()})
}

#[derive(Default, Clone)]
pub(crate) struct NativeVirtualMotorWorkspace(Arc<Mutex<BackgroundVirtualWorkspace>>);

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
    Input { input_id: String, value: u16 },
    NewRun {},
    SaveRecording {},
    DiscardRecording {},
}

fn decimal(value: &str, allow_zero: bool) -> Result<u64, String> {
    value
        .parse::<u64>()
        .ok()
        .filter(|number| (*number > 0 || allow_zero) && number.to_string() == value)
        .ok_or_else(|| "invalid virtual workspace token/revision".into())
}

impl NativeVirtualMotorWorkspace {
    fn load_bench(&self, document: &str, expected_revision: &str) -> Result<Snapshot, String> {
        let expected = decimal(expected_revision, true)?;
        let bench = cansim_workspace_local::parse_servo_workbench_json(document.as_bytes())?;
        let definition = bench.virtual_workspace()?;
        let snapshot = self
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .open(definition, Some(expected))?;
        Ok(Snapshot::from_application(snapshot))
    }
    pub(crate) fn automation_owner(&self) -> Arc<Mutex<BackgroundVirtualWorkspace>> {
        self.0.clone()
    }
    fn arxml_watch(
        &self,
        instance_id: &str,
        token: &str,
        revision: &str,
        selection_revision: &str,
    ) -> Result<serde_json::Value, String> {
        let watch = self
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .watch_arxml(
                instance_id,
                decimal(token, false)?,
                decimal(revision, true)?,
                decimal(selection_revision, true)?,
            )?;
        Ok(cansim_automation::virtual_arxml_watch_json(&watch))
    }
    fn arxml_install(
        &self,
        token: &str,
        revision: &str,
        selection_revision: &str,
        source: &str,
    ) -> Result<serde_json::Value, String> {
        if source.len() > ARXML_LIMIT {
            return Err("ARXML source exceeds 32768 bytes".into());
        }
        let token = decimal(token, false)?;
        let revision = decimal(revision, true)?;
        let selection_revision = decimal(selection_revision, true)?;
        // Parse before taking the owner lock; the owner rechecks all identities after parsing.
        let prepared = cansim_application::prepare_virtual_arxml(source)?;
        let info = self
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .install_arxml(token, revision, selection_revision, prepared)?;
        Ok(arxml_selection_json(info))
    }

    fn pinned(&self, source: &GraphicsSource) -> Result<Snapshot, String> {
        let snapshot = self.get(&source.token)?;
        if snapshot.instance_id != source.instance_id || snapshot.session_ref != source.session_ref
        {
            return Err("Graphics source is unavailable; the run was replaced".into());
        }
        Ok(snapshot)
    }
    fn bind_storage(&self, directory: PathBuf) -> Result<(), String> {
        self.0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .bind_recording_directory(directory)
    }

    fn recordings(&self) -> Result<Vec<Recording>, String> {
        Ok(self
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .recordings()?
            .into_iter()
            .map(Recording::from_application)
            .collect())
    }

    fn discover_recordings(&self) -> Result<Job, String> {
        Ok(Job::from_application(
            self.0
                .lock()
                .map_err(|_| "virtual workspace lock unavailable")?
                .discover_recordings()?,
        ))
    }

    fn open_catalog_recording(&self, id: &str) -> Result<Job, String> {
        Ok(Job::from_application(
            self.0
                .lock()
                .map_err(|_| "virtual workspace lock unavailable")?
                .open_catalog_recording(id)?,
        ))
    }

    fn job(&self, id: &str) -> Result<Job, String> {
        Ok(Job::from_application(
            self.0
                .lock()
                .map_err(|_| "virtual workspace lock unavailable")?
                .job(id)?,
        ))
    }

    fn open_recording(&self, id: &str) -> Result<Job, String> {
        Ok(Job::from_application(
            self.0
                .lock()
                .map_err(|_| "virtual workspace lock unavailable")?
                .open_recording(id)?,
        ))
    }

    fn read_recording(&self, id: &str, first_sequence: &str, limit: usize) -> Result<Job, String> {
        let first = decimal(first_sequence, false)?;
        Ok(Job::from_application(
            self.0
                .lock()
                .map_err(|_| "virtual workspace lock unavailable")?
                .read_recording(id, first, limit)?,
        ))
    }

    fn load_at(&self, path: Option<&str>, expected_revision: &str) -> Result<Snapshot, String> {
        let expected = decimal(expected_revision, true)?;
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
        let snapshot = self
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .open(definition, Some(expected))?;
        Ok(Snapshot::from_application(snapshot))
    }

    fn load_servo_at(&self, expected_revision: &str) -> Result<Snapshot, String> {
        let expected = decimal(expected_revision, true)?;
        // The bundled file is inert and still goes through the same validator
        // and revision-checked owner as a user-provided document.
        let definition = cansim_workspace_local::parse_motor_workspace_json(SERVO_EXAMPLE)?;
        let snapshot = self
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .open(definition, Some(expected))?;
        Ok(Snapshot::from_application(snapshot))
    }

    fn get(&self, token: &str) -> Result<Snapshot, String> {
        let snapshot = self
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .get(decimal(token, false)?)?;
        Ok(Snapshot::from_application(snapshot))
    }

    fn current(&self) -> Result<Snapshot, String> {
        // Explicit passive recovery after a lost replacement reply or webview
        // reload. This transfers presentation identity, never starts a run.
        let snapshot = self
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .current()?;
        Ok(Snapshot::from_application(snapshot))
    }

    fn control_at(
        &self,
        token: &str,
        expected_revision: &str,
        action: Control,
    ) -> Result<Snapshot, String> {
        let mut owner = self
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?;
        let token = decimal(token, false)?;
        let expected = decimal(expected_revision, true)?;
        if matches!(action, Control::SaveRecording {}) {
            return Ok(Snapshot::from_application(
                owner.save_recording(token, Some(expected))?,
            ));
        }
        if matches!(action, Control::DiscardRecording {}) {
            return Ok(Snapshot::from_application(
                owner.discard_recording(token, expected)?,
            ));
        }
        let operation = match action {
            Control::Start {} => VirtualAutomationOperation::Start,
            Control::Stop {} => VirtualAutomationOperation::Stop,
            Control::Advance { delta_ms } => VirtualAutomationOperation::Advance { delta_ms },
            Control::Target { action_id } => VirtualAutomationOperation::Action { action_id },
            Control::Input { input_id, value } => {
                VirtualAutomationOperation::Input { input_id, value }
            }
            Control::NewRun {} => VirtualAutomationOperation::NewRun,
            Control::SaveRecording {} => unreachable!(),
            Control::DiscardRecording {} => unreachable!(),
        };
        Ok(Snapshot::from_application(owner.control(
            token,
            Some(expected),
            operation,
        )?))
    }
    // Old single-client fixture sequences remain concise while all externally
    // reachable mutations require the caller's explicit expected revision.
    #[cfg(test)]
    fn load(&self, path: Option<&str>) -> Result<Snapshot, String> {
        let revision = self.0.lock().unwrap().revision().to_string();
        self.load_at(path, &revision)
    }
    #[cfg(test)]
    fn control(&self, token: &str, action: Control) -> Result<Snapshot, String> {
        let revision = self.0.lock().unwrap().revision().to_string();
        self.control_at(token, &revision, action)
    }
}

#[derive(Clone, Debug)]
struct GraphicsSource {
    instance_id: String,
    session_ref: String,
    token: String,
    invalid: bool,
}

#[derive(Default)]
struct GraphicsState {
    source: Option<GraphicsSource>,
    opening: bool,
}
impl GraphicsState {
    fn reserve(&mut self, source: GraphicsSource, window_exists: bool) -> Result<(), String> {
        if self.opening || window_exists {
            return Err("Graphics is already detached".into());
        }
        self.source = Some(source);
        self.opening = true;
        Ok(())
    }
    fn finish_open(&mut self, succeeded: bool) {
        self.opening = false;
        if !succeeded {
            self.source = None;
        }
    }
}
#[derive(Default)]
pub(crate) struct NativeGraphics(Mutex<GraphicsState>);

#[tauri::command]
pub(crate) fn get_virtual_arxml_selection(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
) -> Result<serde_json::Value, String> {
    Ok(arxml_selection_json(
        state
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .arxml_selection()?,
    ))
}

#[tauri::command]
pub(crate) fn install_virtual_arxml(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    token: String,
    revision: String,
    selection_revision: String,
    source: Option<String>,
) -> Result<serde_json::Value, String> {
    state.arxml_install(
        &token,
        &revision,
        &selection_revision,
        source.as_deref().unwrap_or(ARXML_EXAMPLE),
    )
}

#[tauri::command]
pub(crate) fn clear_virtual_arxml(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    token: String,
    revision: String,
    selection_revision: String,
) -> Result<serde_json::Value, String> {
    Ok(arxml_selection_json(
        state
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .clear_arxml(
                decimal(&token, false)?,
                decimal(&revision, true)?,
                decimal(&selection_revision, true)?,
            )?,
    ))
}

#[tauri::command]
pub(crate) fn project_virtual_arxml(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
) -> Result<serde_json::Value, String> {
    Ok(arxml_trace_json(
        state
            .0
            .lock()
            .map_err(|_| "virtual workspace lock unavailable")?
            .project_arxml()?,
    ))
}

#[tauri::command]
pub(crate) async fn project_virtual_arxml_watch(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    instance_id: String,
    token: String,
    revision: String,
    selection_revision: String,
) -> Result<serde_json::Value, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        state.arxml_watch(&instance_id, &token, &revision, &selection_revision)
    })
    .await
    .map_err(|error| format!("Watch worker failed: {error}"))?
}

#[tauri::command]
pub(crate) async fn open_virtual_graphics(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    workspace: tauri::State<'_, NativeVirtualMotorWorkspace>,
    graphics: tauri::State<'_, NativeGraphics>,
    instance_id: String,
    session_ref: String,
    token: String,
) -> Result<(), String> {
    use tauri::Manager;
    if window.label() != "main" {
        return Err("Only the main workbench can detach graphics".into());
    }
    let source = GraphicsSource {
        instance_id,
        session_ref,
        token,
        invalid: false,
    };
    workspace.pinned(&source)?;
    let mut selected = graphics.0.lock().map_err(|_| "graphics lock unavailable")?;
    selected.reserve(source, app.get_webview_window("virtual-graphics").is_some())?;
    drop(selected);
    let result = tauri::WebviewWindowBuilder::new(
        &app,
        "virtual-graphics",
        tauri::WebviewUrl::App("index.html?view=virtual-graphics".into()),
    )
    .title("Cansim · virtual graphics")
    .inner_size(800.0, 600.0)
    .build();
    let mut selected = graphics.0.lock().map_err(|_| "graphics lock unavailable")?;
    selected.finish_open(result.is_ok());
    result.map(|_| ()).map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn get_detached_virtual_graphics(
    window: tauri::WebviewWindow,
    workspace: tauri::State<'_, NativeVirtualMotorWorkspace>,
    graphics: tauri::State<'_, NativeGraphics>,
) -> Result<Snapshot, String> {
    if window.label() != "virtual-graphics" {
        return Err("Not the detached graphics window".into());
    }
    let mut selected = graphics.0.lock().map_err(|_| "graphics lock unavailable")?;
    let source = selected
        .source
        .as_mut()
        .ok_or("Graphics source unavailable")?;
    if source.invalid {
        return Err("Graphics source is unavailable; the run was replaced".into());
    }
    match workspace.pinned(source) {
        Ok(snapshot) => Ok(snapshot),
        Err(_) => {
            source.invalid = true;
            Err("Graphics source is unavailable; the run was replaced".into())
        }
    }
}

#[tauri::command]
pub(crate) fn redock_virtual_graphics(window: tauri::WebviewWindow) -> Result<(), String> {
    if window.label() != "virtual-graphics" {
        return Err("Not the detached graphics window".into());
    }
    window.close().map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn virtual_graphics_detached(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    graphics: tauri::State<'_, NativeGraphics>,
) -> Result<Option<GraphicsDescriptor>, String> {
    use tauri::Manager;
    if window.label() != "main" {
        return Err("Only the main workbench can inspect layout".into());
    }
    if app.get_webview_window("virtual-graphics").is_none() {
        return Ok(None);
    }
    let selected = graphics.0.lock().map_err(|_| "graphics lock unavailable")?;
    Ok(selected.source.as_ref().map(|source| GraphicsDescriptor {
        instance_id: source.instance_id.clone(),
        session_ref: source.session_ref.clone(),
        token: source.token.clone(),
    }))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GraphicsDescriptor {
    instance_id: String,
    session_ref: String,
    token: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Snapshot {
    instance_id: String,
    revision: String,
    session_ref: String,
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
    status_samples: Vec<Status>,
    observations: Vec<Observation>,
    total_observations: String,
    omitted_observations: String,
    admitted_commands: usize,
    fault: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    job: Option<Job>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recording: Option<Recording>,
    #[serde(skip_serializing_if = "is_false")]
    recording_available: bool,
}

fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Recording {
    id: String,
    session_token: String,
    profile: &'static str,
    state: &'static str,
    completed_fact_writes: String,
    finalized_fact_count: Option<String>,
    failure: Option<String>,
}
impl Recording {
    fn from_application(value: VirtualRecordingSnapshot) -> Self {
        Self {
            id: value.id,
            session_token: value.session_token.to_string(),
            profile: value.profile,
            state: value.state,
            completed_fact_writes: value.completed_fact_writes.to_string(),
            finalized_fact_count: value.finalized_fact_count.map(|count| count.to_string()),
            failure: value.failure,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Job {
    id: String,
    kind: &'static str,
    state: &'static str,
    stage: &'static str,
    completed_fact_writes: String,
    error: Option<String>,
    recording: Option<Recording>,
    inspection_id: Option<String>,
    page: Option<RecordingPage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    catalog: Option<Vec<CatalogEntry>>,
}

#[derive(Debug, Serialize)]
struct CatalogEntry {
    id: String,
    label: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RecordingPage {
    #[serde(flatten)]
    page: crate::DesktopRecordingPage,
    profile: &'static str,
    next_sequence: Option<String>,
    status_samples: Vec<RecordingStatus>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RecordingStatus {
    raw_sequence: String,
    at_ns: String,
    target_ticks: u16,
    actual_ticks: u16,
    enabled: bool,
    moving: bool,
    rolling_counter: u8,
}
impl Job {
    fn from_application(value: VirtualWorkspaceJobSnapshot) -> Self {
        Self {
            id: value.id,
            kind: value.kind,
            state: value.state,
            stage: value.stage,
            completed_fact_writes: value.completed_fact_writes.to_string(),
            error: value.error,
            recording: value.recording.map(Recording::from_application),
            inspection_id: value.inspection_id,
            page: value.page.map(|page| RecordingPage {
                status_samples: page
                    .facts()
                    .iter()
                    .filter_map(|fact| {
                        cansim_application::recording_motor_status(
                            fact,
                            cansim_application::VirtualCaptureProfile::MotorTargetV1,
                        )
                    })
                    .map(|sample| RecordingStatus {
                        raw_sequence: sample.raw_sequence.to_string(),
                        at_ns: sample.at_ns.to_string(),
                        target_ticks: sample.target_ticks,
                        actual_ticks: sample.actual_ticks,
                        enabled: sample.enabled,
                        moving: sample.moving,
                        rolling_counter: sample.rolling_counter,
                    })
                    .collect(),
                next_sequence: if page.has_more() {
                    page.facts()
                        .last()
                        .and_then(|fact| fact.sequence().value().checked_add(1))
                        .map(|next| next.to_string())
                } else {
                    None
                },
                page: crate::desktop_recording_page(&page),
                profile: "motor-target-v1",
            }),
            catalog: value.catalog.map(|entries| {
                entries
                    .into_iter()
                    .map(|entry| CatalogEntry {
                        id: entry.id,
                        label: entry.label,
                    })
                    .collect()
            }),
        }
    }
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
#[derive(Clone, Debug, Serialize)]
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
    fn from_application(snapshot: VirtualAutomationSnapshot) -> Self {
        let report = snapshot.state;
        let phase = match report.phase {
            MotorWorkspacePhase::Ready => "ready",
            MotorWorkspacePhase::Running => "running",
            MotorWorkspacePhase::Stopped => "stopped",
            MotorWorkspacePhase::Completed => "completed",
            MotorWorkspacePhase::Faulted => "faulted",
        };
        // The application bounds these samples to the same raw observation
        // window for both one-shot and cyclic workspaces.
        let status_samples: Vec<Status> = report
            .status_samples
            .iter()
            .map(|status| Status {
                raw_sequence: status.raw_sequence.to_string(),
                at_ns: status.at_ns.to_string(),
                target_ticks: status.target_ticks,
                actual_ticks: status.actual_ticks,
                moving: status.moving,
            })
            .collect();
        Self {
            session_ref: format!("{}:{}", snapshot.instance_id, snapshot.token),
            instance_id: snapshot.instance_id,
            revision: snapshot.revision.to_string(),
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
            token: snapshot.token.to_string(),
            name: report.name,
            phase,
            virtual_time_ns: report.virtual_time_ns.to_string(),
            status_period_ms: report.status_period_ms,
            cyclic_command: report.cyclic_command.map(|command| CyclicCommand {
                name: command.name,
                signal_name: command.signal.name,
                period_ms: command.period_ms,
                transmitted_commands: report.transmitted_commands.to_string(),
                // Preserve the existing cyclic DTO while exposing the same
                // samples at the common workspace level.
                status_samples: status_samples.clone(),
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
            status_samples,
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
            job: snapshot.job.map(Job::from_application),
            recording: snapshot.recording.map(Recording::from_application),
            recording_available: snapshot.recording_available,
        }
    }
}

#[tauri::command]
pub(crate) async fn load_virtual_motor_workspace(
    app: tauri::AppHandle,
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    path: Option<String>,
    expected_revision: String,
) -> Result<Snapshot, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        // Preference I/O is outside the virtual facade lock. Binding affects
        // future starts only; an admitted writer keeps its original location.
        let settings = crate::recording_settings::resolve_for_start(&app)?;
        state.bind_storage(settings.effective_directory().join("virtual-motor"))?;
        state.load_at(path.as_deref(), &expected_revision)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) async fn load_servo_workbench_virtual(
    app: tauri::AppHandle,
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    document: String,
    expected_revision: String,
) -> Result<Snapshot, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let settings = crate::recording_settings::resolve_for_start(&app)?;
        state.bind_storage(settings.effective_directory().join("virtual-motor"))?;
        state.load_bench(&document, &expected_revision)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ServoPanelDraftInput {
    panel_title: String,
    low_label: String,
    low_target_ticks: u16,
    high_label: String,
    high_target_ticks: u16,
}

impl From<ServoPanelDraftInput> for cansim_application::ServoPanelDraft {
    fn from(input: ServoPanelDraftInput) -> Self {
        Self {
            panel_title: input.panel_title,
            low_label: input.low_label,
            low_target_ticks: input.low_target_ticks,
            high_label: input.high_label,
            high_target_ticks: input.high_target_ticks,
        }
    }
}

#[tauri::command]
pub(crate) fn preview_servo_panel_draft(draft: ServoPanelDraftInput) -> Result<String, String> {
    let definition = cansim_application::build_servo_panel(&draft.into())?;
    let bytes = cansim_workspace_local::serialize_motor_panel_workspace_json(&definition)?;
    String::from_utf8(bytes).map_err(|error| format!("workspace JSON is not UTF-8: {error}"))
}

async fn save_servo_panel_with(
    draft: ServoPanelDraftInput,
    path: String,
    write: impl FnOnce(&Path, &cansim_application::MotorWorkspaceDefinition) -> Result<(), String>
    + Send
    + 'static,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let definition = cansim_application::build_servo_panel(&draft.into())?;
        write(Path::new(&path), &definition)?;
        Ok(path)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) async fn save_new_servo_panel_draft(
    draft: ServoPanelDraftInput,
    path: String,
) -> Result<String, String> {
    save_servo_panel_with(
        draft,
        path,
        cansim_workspace_local::write_new_motor_panel_workspace,
    )
    .await
}

#[tauri::command]
pub(crate) fn run_virtual_lin_demo() -> Result<serde_json::Value, String> {
    let report = cansim_application::virtual_lin_demo()?;
    Ok(cansim_automation::virtual_lin_demo_json(&report))
}

#[tauri::command]
pub(crate) fn run_virtual_two_motor_demo(
    target_a: u16,
    target_b: u16,
) -> Result<serde_json::Value, String> {
    let report = cansim_application::bundled_two_motor_project(target_a, target_b)?.run()?;
    Ok(cansim_automation::virtual_motor_project_report_json(
        &report,
    ))
}

#[tauri::command]
pub(crate) async fn load_virtual_servo_example(
    app: tauri::AppHandle,
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    expected_revision: String,
) -> Result<Snapshot, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let settings = crate::recording_settings::resolve_for_start(&app)?;
        state.bind_storage(settings.effective_directory().join("virtual-motor"))?;
        state.load_servo_at(&expected_revision)
    })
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
    expected_revision: String,
    action: Control,
) -> Result<Snapshot, String> {
    state.control_at(&token, &expected_revision, action)
}

#[tauri::command]
pub(crate) fn list_virtual_recordings(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
) -> Result<Vec<Recording>, String> {
    state.recordings()
}
#[tauri::command]
pub(crate) async fn discover_virtual_recordings(
    app: tauri::AppHandle,
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
) -> Result<Job, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let settings = crate::recording_settings::resolve_for_start(&app)?;
        state.bind_storage(settings.effective_directory().join("virtual-motor"))?;
        state.discover_recordings()
    })
    .await
    .map_err(|error| error.to_string())?
}
#[tauri::command]
pub(crate) fn open_virtual_catalog_recording(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    recording_id: String,
) -> Result<Job, String> {
    state.open_catalog_recording(&recording_id)
}
#[tauri::command]
pub(crate) fn get_virtual_workspace_job(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    job_id: String,
) -> Result<Job, String> {
    state.job(&job_id)
}
#[tauri::command]
pub(crate) fn open_virtual_recording(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    recording_id: String,
) -> Result<Job, String> {
    state.open_recording(&recording_id)
}
#[tauri::command]
pub(crate) fn close_virtual_recording_inspection(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    inspection_id: String,
) -> Result<(), String> {
    state
        .0
        .lock()
        .map_err(|_| "virtual workspace lock unavailable")?
        .close_recording_inspection(&inspection_id)
}
#[tauri::command]
pub(crate) fn read_virtual_recording(
    state: tauri::State<'_, NativeVirtualMotorWorkspace>,
    inspection_id: String,
    first_sequence: String,
    limit: usize,
) -> Result<Job, String> {
    state.read_recording(&inspection_id, &first_sequence, limit)
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum AiMode {
    ReadOnly,
    VirtualControl,
}

#[derive(Default, Clone)]
pub(crate) struct NativeVirtualAiAccess(Arc<Mutex<Option<EnabledAiAccess>>>);

struct EnabledAiAccess {
    bridge: DesktopBridge,
    mode: AiMode,
    executable: PathBuf,
}

#[derive(Serialize)]
pub(crate) struct AiAccessSnapshot {
    enabled: bool,
    mode: AiMode,
    endpoint: Option<String>,
    token: Option<String>,
    config: Option<String>,
}

pub(crate) fn automation_binary() -> Result<PathBuf, String> {
    let name = if cfg!(windows) {
        "cansim-automation.exe"
    } else {
        "cansim-automation"
    };
    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut candidates = Vec::new();
    if let Some(parent) = current.parent() {
        candidates.push(parent.join(name));
        if parent.file_name().is_some_and(|part| part == "deps")
            && let Some(debug) = parent.parent()
        {
            candidates.push(debug.join(name));
        }
    }
    // Development builds use separate native/core target directories. Installed
    // apps instead carry the adapter beside the executable; no PATH search or
    // arbitrary executable picked by an AI request is permitted.
    candidates.push(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../target/debug")
            .join(name),
    );
    candidates.into_iter().find(|path| path.is_file())
        .ok_or_else(|| "Build/install cansim-automation beside Cansim before enabling AI access (development: cargo build -p cansim-automation)".to_string())?
        .canonicalize().map_err(|error| error.to_string())
}

impl NativeVirtualAiAccess {
    fn snapshot(&self) -> Result<AiAccessSnapshot, String> {
        let state = self.0.lock().map_err(|_| "AI access lock unavailable")?;
        Ok(match state.as_ref() {
            None => AiAccessSnapshot {
                enabled: false,
                mode: AiMode::ReadOnly,
                endpoint: None,
                token: None,
                config: None,
            },
            Some(enabled) => {
                let endpoint = enabled.bridge.endpoint();
                let token = enabled.bridge.token().to_string();
                let mut args = vec!["--desktop-endpoint".to_string(), endpoint.clone()];
                if matches!(enabled.mode, AiMode::VirtualControl) {
                    args.push("--allow-virtual-control".into());
                }
                let config = serde_json::json!({"mcpServers":{"cansim":{"command":enabled.executable,"args":args,"env":{"CANSIM_DESKTOP_TOKEN":token}}}});
                let config =
                    serde_json::to_string_pretty(&config).map_err(|error| error.to_string())?;
                AiAccessSnapshot {
                    enabled: true,
                    mode: enabled.mode,
                    endpoint: Some(endpoint),
                    token: Some(token),
                    config: Some(config),
                }
            }
        })
    }

    fn enable(
        &self,
        owner: &NativeVirtualMotorWorkspace,
        configured: &crate::configured_measurement::NativeConfiguredMeasurement,
        mode: AiMode,
    ) -> Result<AiAccessSnapshot, String> {
        let executable = automation_binary()?;
        let mut state = self.0.lock().map_err(|_| "AI access lock unavailable")?;
        if state.is_some() {
            return Err(
                "AI access is already enabled; disable it before changing permissions".into(),
            );
        }
        let bridge = DesktopBridge::start_with_configured(
            owner.0.clone(),
            matches!(mode, AiMode::VirtualControl),
            configured.0.clone(),
        )?;
        *state = Some(EnabledAiAccess {
            bridge,
            mode,
            executable,
        });
        drop(state);
        self.snapshot()
    }

    fn disable(&self) -> Result<AiAccessSnapshot, String> {
        let mut state = self.0.lock().map_err(|_| "AI access lock unavailable")?;
        if let Some(enabled) = state.as_mut() {
            // close synchronizes revocation itself. Never acquire the virtual
            // owner lock during network shutdown/join, or invent virtual Stop.
            enabled.bridge.close()?;
        }
        state.take();
        drop(state);
        self.snapshot()
    }
}

#[tauri::command]
pub(crate) fn get_virtual_ai_access(
    state: tauri::State<'_, NativeVirtualAiAccess>,
) -> Result<AiAccessSnapshot, String> {
    state.snapshot()
}

#[tauri::command]
pub(crate) async fn enable_virtual_ai_access(
    app: tauri::AppHandle,
    state: tauri::State<'_, NativeVirtualAiAccess>,
    owner: tauri::State<'_, NativeVirtualMotorWorkspace>,
    configured: tauri::State<'_, crate::configured_measurement::NativeConfiguredMeasurement>,
    mode: AiMode,
) -> Result<AiAccessSnapshot, String> {
    let state = state.inner().clone();
    let owner = owner.inner().clone();
    let configured = configured.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let settings = crate::recording_settings::resolve_for_start(&app)?;
        owner.bind_storage(settings.effective_directory().join("virtual-motor"))?;
        configured
            .0
            .lock()
            .map_err(|_| "measurement lock unavailable")?
            .bind_archive_root(settings.effective_directory().join("configured-runs"))?;
        state.enable(&owner, &configured, mode)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) async fn disable_virtual_ai_access(
    state: tauri::State<'_, NativeVirtualAiAccess>,
) -> Result<AiAccessSnapshot, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || state.disable())
        .await
        .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servo_panel_draft_preview_and_create_new_preserve_active_owner() {
        let draft = ServoPanelDraftInput {
            panel_title: "Servo controls".into(),
            low_label: "Low preset".into(),
            low_target_ticks: 400,
            high_label: "High preset".into(),
            high_target_ticks: 600,
        };
        let owner = NativeVirtualMotorWorkspace::default();
        let before = owner.load(None).unwrap();
        let preview = preview_servo_panel_draft(draft.clone()).unwrap();
        assert_eq!(
            preview,
            include_str!("../../tests/fixtures/servo-panel-draft.json")
        );
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cansim-servo-draft-{}-{unique}.json",
            std::process::id()
        ));
        let path_string = path.to_str().unwrap().to_owned();
        assert_eq!(
            tauri::async_runtime::block_on(save_new_servo_panel_draft(
                draft.clone(),
                path_string.clone()
            ))
            .unwrap(),
            path_string
        );
        assert_eq!(std::fs::read(&path).unwrap(), preview.as_bytes());
        let reopened = cansim_workspace_local::read_motor_workspace(&path).unwrap();
        assert_eq!(
            reopened.spec().panel.as_ref().unwrap().title,
            "Servo controls"
        );
        assert!(
            tauri::async_runtime::block_on(save_new_servo_panel_draft(
                draft.clone(),
                "relative.json".into()
            ))
            .is_err()
        );
        assert!(
            tauri::async_runtime::block_on(save_new_servo_panel_draft(draft.clone(), path_string))
                .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), preview.as_bytes());
        let mut invalid = draft;
        invalid.low_target_ticks = 1001;
        assert!(preview_servo_panel_draft(invalid.clone()).is_err());
        invalid.low_target_ticks = 400;
        invalid.panel_title.clear();
        assert!(preview_servo_panel_draft(invalid).is_err());
        let after = owner.current().unwrap();
        assert_eq!(before.token, after.token);
        assert_eq!(before.revision, after.revision);
        assert_eq!(before.virtual_time_ns, after.virtual_time_ns);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn blocked_draft_writer_does_not_hold_workspace_owner() {
        let owner = NativeVirtualMotorWorkspace::default();
        let before = owner.load(None).unwrap();
        let draft = ServoPanelDraftInput {
            panel_title: "Servo controls".into(),
            low_label: "Low preset".into(),
            low_target_ticks: 400,
            high_label: "High preset".into(),
            high_target_ticks: 600,
        };
        let (entered_tx, entered_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let task = tauri::async_runtime::spawn(save_servo_panel_with(
            draft,
            "/unused".into(),
            move |_, _| {
                entered_tx.send(()).unwrap();
                release_rx
                    .recv_timeout(std::time::Duration::from_secs(5))
                    .map_err(|e| e.to_string())?;
                Ok(())
            },
        ));
        entered_rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        let current = owner.current().unwrap();
        assert_eq!(current.revision, before.revision);
        assert_eq!(current.token, before.token);
        release_tx.send(()).unwrap();
        assert_eq!(
            tauri::async_runtime::block_on(task).unwrap().unwrap(),
            "/unused"
        );
    }

    #[test]
    fn isolated_lin_demo_returns_real_report_without_touching_owner() {
        let owner = NativeVirtualMotorWorkspace::default();
        let before = owner.load(None).unwrap();
        let result = run_virtual_lin_demo().unwrap();
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/virtual-lin-demo-report.json"
        ))
        .unwrap();
        assert_eq!(
            result, fixture,
            "component fixture must match the native producer"
        );
        assert_eq!(result["ownership"], "isolated_lin_demo");
        assert_eq!(result["events"].as_array().unwrap().len(), 10);
        let after = owner.current().unwrap();
        assert_eq!(before.token, after.token);
        assert_eq!(before.revision, after.revision);
        assert_eq!(before.virtual_time_ns, after.virtual_time_ns);
    }

    #[test]
    fn isolated_two_motor_demo_returns_real_report_without_touching_owner() {
        let owner = NativeVirtualMotorWorkspace::default();
        let before = owner.load(None).unwrap();
        let result = run_virtual_two_motor_demo(600, 0).unwrap();
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/two-motor-project-report.json"
        ))
        .unwrap();
        assert_eq!(
            result, fixture,
            "component fixture must match the native producer"
        );
        assert_eq!(result["ownership"], "isolated_motor_demo");
        assert_eq!(result["at_ns"], "100000000");
        assert_eq!(result["motors"][0]["position_ticks"], 10);
        assert_eq!(result["motors"][1]["position_ticks"], 0);
        let observations = result["observations"].as_array().unwrap();
        assert!(observations.iter().any(|row| row["network_id"] == "can_a"
            && row["source_participant"] == "motor_a"
            && row["identifier"] == 0x101));
        assert!(observations.iter().any(|row| row["network_id"] == "can_b"
            && row["source_participant"] == "motor_b"
            && row["identifier"] == 0x101));
        assert!(run_virtual_two_motor_demo(1001, 0).is_err());
        let after = owner.current().unwrap();
        assert_eq!(before.token, after.token);
        assert_eq!(before.revision, after.revision);
        assert_eq!(before.virtual_time_ns, after.virtual_time_ns);
    }

    #[test]
    fn graphics_source_pins_owner_and_run_without_mutation() {
        let owner = NativeVirtualMotorWorkspace::default();
        let first = owner.load(None).unwrap();
        let source = GraphicsSource {
            instance_id: first.instance_id.clone(),
            session_ref: first.session_ref.clone(),
            token: first.token.clone(),
            invalid: false,
        };
        let mut windows = GraphicsState::default();
        windows.reserve(source.clone(), false).unwrap();
        assert!(
            windows.reserve(source.clone(), false).is_err(),
            "concurrent opens are bounded"
        );
        windows.finish_open(true);
        assert!(
            windows.reserve(source.clone(), true).is_err(),
            "existing window is bounded"
        );
        windows.reserve(source.clone(), false).unwrap();
        windows.finish_open(false);
        assert!(
            windows.source.is_none(),
            "failed creation cannot retain a source"
        );
        let again = owner.pinned(&source).unwrap();
        assert_eq!(again.revision, first.revision);
        assert_eq!(again.virtual_time_ns, first.virtual_time_ns);
        let foreign = GraphicsSource {
            instance_id: "foreign".into(),
            ..source.clone()
        };
        assert!(owner.pinned(&foreign).is_err());
        owner.control(&first.token, Control::Start {}).unwrap();
        owner.control(&first.token, Control::Stop {}).unwrap();
        let replacement = owner.control(&first.token, Control::NewRun {}).unwrap();
        assert_ne!(replacement.session_ref, source.session_ref);
        assert!(owner.pinned(&source).is_err());
    }

    fn fixture(snapshot: &Snapshot) -> serde_json::Value {
        assert!(!snapshot.instance_id.is_empty());
        assert_eq!(
            snapshot.session_ref,
            format!("{}:{}", snapshot.instance_id, snapshot.token)
        );
        let mut value = serde_json::to_value(snapshot).unwrap();
        // Only nondeterministic process identity is normalized. Revision, raw
        // references and all actual engine evidence remain producer-derived.
        value["instanceId"] = "fixture-instance".into();
        value["sessionRef"] = format!("fixture-instance:{}", snapshot.token).into();
        value
    }

    #[test]
    fn recorded_jobs_save_and_reopen_the_same_native_owner_without_hiding_pending_work() {
        use std::{
            fs,
            time::{Duration, Instant},
        };
        let root = std::env::temp_dir().join(format!(
            "cansim-native-virtual-recording-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let native = NativeVirtualMotorWorkspace::default();
        native.bind_storage(root.clone()).unwrap();
        let ready = native.load_at(None, "0").unwrap();
        assert!(ready.recording_available);
        let admitted = native
            .control_at(&ready.token, &ready.revision, Control::Start {})
            .unwrap();
        assert_eq!(
            admitted.phase, "ready",
            "accepted job is not completed Start"
        );
        assert_eq!(admitted.job.as_ref().unwrap().state, "running");
        fn settled(native: &NativeVirtualMotorWorkspace) -> Snapshot {
            let deadline = Instant::now() + Duration::from_secs(30);
            loop {
                let snapshot = native.current().unwrap();
                if snapshot
                    .job
                    .as_ref()
                    .is_none_or(|job| job.state != "running")
                {
                    return snapshot;
                }
                assert!(
                    Instant::now() < deadline,
                    "native recording job did not finish"
                );
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        let started = settled(&native);
        assert_eq!(started.phase, "running");
        assert_eq!(started.revision, "3");
        native
            .control_at(
                &started.token,
                &started.revision,
                Control::Target {
                    action_id: "direction_1".into(),
                },
            )
            .unwrap();
        let targeted = settled(&native);
        native
            .control_at(
                &targeted.token,
                &targeted.revision,
                Control::Advance { delta_ms: 100 },
            )
            .unwrap();
        let observed = settled(&native);
        assert_eq!(observed.latest_status.as_ref().unwrap().actual_ticks, 10);
        let stopped = native
            .control_at(&observed.token, &observed.revision, Control::Stop {})
            .unwrap();
        assert_eq!(stopped.phase, "stopped");
        assert_ne!(stopped.recording.as_ref().unwrap().state, "saved");
        native
            .control_at(&stopped.token, &stopped.revision, Control::SaveRecording {})
            .unwrap();
        let saved = settled(&native);
        assert_eq!(saved.recording.as_ref().unwrap().state, "saved");
        let recording = native.recordings().unwrap().pop().unwrap();
        assert_eq!(recording.profile, "motor-target-v1");
        let opening = native.open_recording(&recording.id).unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        let read = loop {
            let job = native.job(&opening.id).unwrap();
            if job.state != "running" {
                break job;
            }
            assert!(Instant::now() < deadline, "native reader did not finish");
            std::thread::sleep(Duration::from_millis(1));
        };
        assert_eq!(read.state, "succeeded");
        let samples = &read.page.as_ref().unwrap().status_samples;
        assert_eq!(samples.len(), 1);
        assert_eq!(
            (
                samples[0].raw_sequence.as_str(),
                samples[0].at_ns.as_str(),
                samples[0].target_ticks,
                samples[0].actual_ticks
            ),
            ("8", "100000000", 750, 10)
        );
        let mut produced = serde_json::json!({"ready":&ready,"admitted":&admitted,"started":&started,"observed":&observed,"stopped":&stopped,"saved":&saved,"opening":&opening,"opened":&read,"recordings":[&recording]});
        fn normalize_identity(value: &mut serde_json::Value, instance: &str) {
            match value {
                serde_json::Value::String(text) => {
                    *text = text.replace(instance, "fixture-instance")
                }
                serde_json::Value::Array(values) => {
                    for value in values {
                        normalize_identity(value, instance)
                    }
                }
                serde_json::Value::Object(values) => {
                    for value in values.values_mut() {
                        normalize_identity(value, instance)
                    }
                }
                _ => {}
            }
        }
        // Normalize only the dynamic owner prefix. Job/attempt ordinals,
        // revisions, original bytes/clocks and terminal fields stay producer data.
        normalize_identity(&mut produced, &ready.instance_id);
        let artifact = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../target/cansim/virtual-recording-native-produced.json");
        fs::create_dir_all(artifact.parent().unwrap()).unwrap();
        fs::write(&artifact, serde_json::to_vec_pretty(&produced).unwrap()).unwrap();
        let golden: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/virtual-recording-workspace.json"
        ))
        .unwrap();
        assert_eq!(
            produced, golden,
            "native producer fixture changed; inspect target/cansim/virtual-recording-native-produced.json before updating"
        );
        let page = read.page.unwrap();
        assert_eq!(page.profile, "motor-target-v1");
        assert_eq!(page.page.facts.len(), 9);
        assert_eq!(page.page.facts[0].fact_type, "Recording started");
        let status = observed.latest_status.unwrap();
        assert!(
            page.page
                .facts
                .iter()
                .any(|fact| fact.sequence == status.raw_sequence)
        );
        assert_eq!(
            native.current().unwrap().virtual_time_ns,
            saved.virtual_time_ns,
            "inspection never advances or reruns engine"
        );
        assert!(native.open_recording("/not/an/owned/recording").is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn native_discard_guards_unsaved_recording_and_targets_exact_snapshot() {
        use std::{
            fs,
            time::{Duration, Instant},
        };
        let root = std::env::temp_dir().join(format!(
            "cansim-native-discard-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let native = NativeVirtualMotorWorkspace::default();
        native.bind_storage(root.clone()).unwrap();
        let ready = native.load_at(None, "0").unwrap();
        native
            .control_at(&ready.token, &ready.revision, Control::Start {})
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        let started = loop {
            let current = native.current().unwrap();
            if current
                .job
                .as_ref()
                .is_none_or(|job| job.state != "running")
            {
                break current;
            }
            assert!(Instant::now() < deadline, "recording start did not settle");
            std::thread::sleep(Duration::from_millis(1));
        };
        assert_eq!(started.phase, "running");
        assert!(
            native
                .control_at(
                    &started.token,
                    &started.revision,
                    Control::DiscardRecording {}
                )
                .is_err()
        );
        let stopped = native
            .control_at(&started.token, &started.revision, Control::Stop {})
            .unwrap();
        assert!(native.load_at(None, &stopped.revision).is_err());
        assert!(
            native
                .control_at(&stopped.token, &stopped.revision, Control::NewRun {})
                .is_err()
        );
        assert!(
            native
                .control_at(
                    &stopped.token,
                    &started.revision,
                    Control::DiscardRecording {}
                )
                .is_err()
        );
        assert!(
            native
                .control_at("999", &stopped.revision, Control::DiscardRecording {})
                .is_err()
        );
        let discarded = native
            .control_at(
                &stopped.token,
                &stopped.revision,
                Control::DiscardRecording {},
            )
            .unwrap();
        assert_eq!(discarded.recording.as_ref().unwrap().state, "discarded");
        assert_eq!(discarded.token, stopped.token);
        assert!(
            native
                .control_at(
                    &discarded.token,
                    &discarded.revision,
                    Control::DiscardRecording {}
                )
                .is_err()
        );
        assert!(
            native
                .control_at(
                    &discarded.token,
                    &discarded.revision,
                    Control::SaveRecording {}
                )
                .is_err()
        );
        let fresh = native
            .control_at(&discarded.token, &discarded.revision, Control::NewRun {})
            .unwrap();
        assert_ne!(fresh.token, stopped.token);
        assert!(
            fs::read_dir(&root).unwrap().next().is_some(),
            "discard does not delete attempt files"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn native_mutations_require_exact_revision_and_share_application_owner() {
        let native = NativeVirtualMotorWorkspace::default();
        assert_eq!(
            native.current().unwrap_err(),
            "no virtual workspace is open"
        );
        let ready = native.load_at(None, "0").unwrap();
        assert_eq!(ready.revision, "1");
        assert!(native.load_at(None, "0").is_err());
        assert!(
            native
                .control_at(&ready.token, "0", Control::Start {})
                .is_err()
        );
        assert!(
            native
                .control_at(&ready.token, "01", Control::Start {})
                .is_err()
        );
        let started = native
            .control_at(&ready.token, "1", Control::Start {})
            .unwrap();
        assert_eq!(started.revision, "2");
        let application = native.0.lock().unwrap().current().unwrap();
        assert_eq!(started.instance_id, application.instance_id);
        assert_eq!(
            started.session_ref,
            format!("{}:{}", application.instance_id, application.token)
        );
        assert_eq!(
            started.virtual_time_ns,
            application.state.virtual_time_ns.to_string()
        );
        assert!(
            native
                .control_at(&ready.token, "1", Control::Stop {})
                .is_err()
        );
        assert_eq!(
            serde_json::to_value(started).unwrap(),
            serde_json::to_value(native.current().unwrap()).unwrap()
        );
        let stopped = native
            .control_at(&ready.token, "2", Control::Stop {})
            .unwrap();
        let fresh = native
            .control_at(&ready.token, &stopped.revision, Control::NewRun {})
            .unwrap();
        assert_ne!(ready.token, fresh.token);
        assert!(
            native
                .control_at(&ready.token, &fresh.revision, Control::Start {})
                .is_err()
        );
    }

    #[test]
    fn attached_mcp_stdio_and_native_commands_operate_the_exact_same_owner() {
        use cansim_automation::{McpServer, serve};
        use serde_json::json;
        let native = NativeVirtualMotorWorkspace::default();
        let ready = native.load_at(None, "0").unwrap();
        native
            .control_at(&ready.token, &ready.revision, Control::Start {})
            .unwrap();
        let mut bridge = DesktopBridge::start(native.0.clone(), true).unwrap();
        let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
        let messages = [
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"native-composition","version":"1"}}}),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_session_inspect","arguments":{}}}),
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"cansim_virtual_action","arguments":{"session_token":ready.session_ref,"expected_revision":"2","action_id":"direction_1"}}}),
            json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"cansim_virtual_advance","arguments":{"session_token":ready.session_ref,"expected_revision":"3","delta_ms":100}}}),
        ];
        let input = messages
            .iter()
            .map(|message| format!("{message}\n"))
            .collect::<String>();
        let mut output = Vec::new();
        serve(&mut mcp, std::io::Cursor::new(input), &mut output).unwrap();
        let replies: Vec<serde_json::Value> = String::from_utf8(output)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(replies.len(), 4);
        assert_eq!(replies[1]["result"]["structuredContent"]["revision"], "2");
        let mcp_state = &replies[3]["result"]["structuredContent"];
        let native_state = native.current().unwrap();
        assert_eq!(native_state.revision, "4");
        assert_eq!(mcp_state["session_token"], native_state.session_ref);
        assert_eq!(mcp_state["revision"], native_state.revision);
        assert_eq!(mcp_state["virtual_time_ns"], native_state.virtual_time_ns);
        assert_eq!(
            mcp_state["latest_status"]["raw_sequence"],
            native_state.latest_status.as_ref().unwrap().raw_sequence
        );
        assert_eq!(mcp_state["latest_status"]["actual_ticks"], 10);
        assert_eq!(
            mcp_state["observations"].as_array().unwrap().len(),
            native_state.observations.len()
        );
        for (api, raw) in mcp_state["observations"]
            .as_array()
            .unwrap()
            .iter()
            .zip(&native_state.observations)
        {
            assert_eq!(api["sequence"], raw.sequence);
            assert_eq!(api["at_ns"], raw.at_ns);
            assert_eq!(api["data"], json!(raw.data));
        }
        // EOF ends only the adapter's input, never the desktop-owned run.
        assert_eq!(native.current().unwrap().phase, "running");
        native
            .control_at(&ready.token, &native_state.revision, Control::Stop {})
            .unwrap();
        let input = json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"cansim_session_inspect","arguments":{}}}).to_string() + "\n";
        let mut output = Vec::new();
        serve(&mut mcp, std::io::Cursor::new(input), &mut output).unwrap();
        let recovered: serde_json::Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(recovered["result"]["structuredContent"]["phase"], "stopped");
        bridge.close().unwrap();
    }

    #[test]
    fn bundled_servo_document_opens_through_shared_mcp_owner() {
        use cansim_automation::{McpServer, serve};
        use serde_json::json;

        let native = NativeVirtualMotorWorkspace::default();
        let mut bridge = DesktopBridge::start(native.0.clone(), true).unwrap();
        let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
        let document = std::str::from_utf8(SERVO_EXAMPLE).unwrap();
        let messages = [
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"servo-example","version":"1"}}}),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_workspace_open","arguments":{"document":document,"expected_revision":"0"}}}),
        ];
        let input = messages
            .iter()
            .map(|message| format!("{message}\n"))
            .collect::<String>();
        let mut output = Vec::new();
        serve(&mut mcp, std::io::Cursor::new(input), &mut output).unwrap();
        let replies: Vec<serde_json::Value> = String::from_utf8(output)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let api = &replies[1]["result"]["structuredContent"];
        let current = native.current().unwrap();
        assert_eq!(current.name, "Servo panel bench");
        assert_eq!(current.phase, "ready");
        assert_eq!(current.virtual_time_ns, "0");
        assert!(current.panel.is_some());
        assert_eq!(api["session_token"], current.session_ref);
        assert_eq!(api["revision"], current.revision);
        bridge.close().unwrap();
    }

    #[test]
    fn ai_access_descriptor_is_explicit_ephemeral_and_revocation_preserves_run() {
        assert!(serde_json::from_str::<AiMode>("\"physicalControl\"").is_err());
        let native = NativeVirtualMotorWorkspace::default();
        let ready = native.load(None).unwrap();
        native.control(&ready.token, Control::Start {}).unwrap();
        let before = serde_json::to_value(native.current().unwrap()).unwrap();
        let access = NativeVirtualAiAccess::default();
        assert!(!access.snapshot().unwrap().enabled);
        let bridge = DesktopBridge::start(native.0.clone(), false).unwrap();
        let endpoint = bridge.endpoint();
        let token = bridge.token().to_string();
        *access.0.lock().unwrap() = Some(EnabledAiAccess {
            bridge,
            mode: AiMode::ReadOnly,
            executable: PathBuf::from("/fixture/cansim-automation"),
        });
        let exposed = access.snapshot().unwrap();
        assert!(exposed.enabled);
        let config: serde_json::Value =
            serde_json::from_str(exposed.config.as_ref().unwrap()).unwrap();
        assert_eq!(
            config["mcpServers"]["cansim"]["args"],
            serde_json::json!(["--desktop-endpoint", endpoint])
        );
        assert_eq!(
            config["mcpServers"]["cansim"]["env"]["CANSIM_DESKTOP_TOKEN"],
            token
        );
        let disabled = access.disable().unwrap();
        assert!(!disabled.enabled);
        assert!(disabled.token.is_none());
        assert!(disabled.config.is_none());
        assert!(cansim_automation::DesktopClient::connect(&endpoint, &token).is_err());
        assert_eq!(
            before,
            serde_json::to_value(native.current().unwrap()).unwrap()
        );
    }

    #[test]
    fn cyclic_workspace_real_generator_owner_and_panel_dto_contract() {
        use std::{fs, process::Command};
        let directory =
            std::env::temp_dir().join(format!("cansim-native-cyclic-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("workspace.json");
        let examples =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/motor-workspace");
        let generated = Command::new(crate::PYTHON)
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
            serde_json::json!({"ready": fixture(&ready), "observed": fixture(&observed)}),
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
        let generated = Command::new(crate::PYTHON)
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
        assert_eq!(
            fs::read(&path).unwrap(),
            SERVO_EXAMPLE,
            "the bundled servo demo must match the actual Python generator"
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
            serde_json::json!({"ready":fixture(&ready),"observed":fixture(&observed)}),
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
        assert!(
            evicted["statusSamples"].as_array().unwrap().is_empty(),
            "evicted status is retained as latest but is not invented inside the raw window"
        );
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
        let stopped = serde_json::to_value(native.get(&ready.token).unwrap()).unwrap();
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
    fn arxml_watch_frontend_fixture_uses_native_owner_and_shared_projection() {
        let native = NativeVirtualMotorWorkspace::default();
        let ready = native.load_servo_at("0").unwrap();
        let selected = native
            .arxml_install(&ready.token, &ready.revision, "0", ARXML_EXAMPLE)
            .unwrap();
        let selection_revision = selected["revision"].as_str().unwrap();
        let make_watch = |revision: &str| {
            native
                .arxml_watch(
                    &ready.instance_id,
                    &ready.token,
                    revision,
                    selection_revision,
                )
                .unwrap()
        };
        let mut empty = make_watch(&ready.revision);
        assert_eq!(empty["session_token"], ready.session_ref);
        assert!(
            native
                .arxml_watch(
                    "wrong-instance",
                    &ready.token,
                    &ready.revision,
                    selection_revision
                )
                .is_err()
        );
        let started = native
            .control_at(&ready.token, &ready.revision, Control::Start {})
            .unwrap();
        let at_zero = native
            .control_at(
                &ready.token,
                &started.revision,
                Control::Advance { delta_ms: 100 },
            )
            .unwrap();
        let mut zero = make_watch(&at_zero.revision);
        let action = native
            .control_at(
                &ready.token,
                &at_zero.revision,
                Control::Target {
                    action_id: "high".into(),
                },
            )
            .unwrap();
        let advanced = native
            .control_at(
                &ready.token,
                &action.revision,
                Control::Advance { delta_ms: 100 },
            )
            .unwrap();
        let mut position = make_watch(&advanced.revision);
        assert!(
            native
                .arxml_watch(
                    &ready.instance_id,
                    &ready.token,
                    &at_zero.revision,
                    selection_revision
                )
                .is_err()
        );
        // Runtime owner identity/revisions vary; retain producer values/facts while
        // normalizing those identities for deterministic frontend lifecycle tests.
        for (index, value) in [&mut empty, &mut zero, &mut position]
            .into_iter()
            .enumerate()
        {
            value["instance_id"] = serde_json::json!("owner");
            value["session_token"] = serde_json::json!("owner:1");
            value["session_revision"] = serde_json::json!((index + 1).to_string());
        }
        let actual = serde_json::json!({"empty":empty,"zero":zero,"position":position});
        let expected: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/virtual-arxml-watch.json"
        ))
        .unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn arxml_desktop_dto_preserves_source_and_rejects_stale_selection() {
        let native = NativeVirtualMotorWorkspace::default();
        let ready = native.load_servo_at("0").unwrap();
        let selection = native
            .arxml_install(&ready.token, &ready.revision, "0", ARXML_EXAMPLE)
            .unwrap();
        assert!(selection["digest"].is_string());
        assert!(
            native
                .arxml_install(&ready.token, &ready.revision, "0", ARXML_EXAMPLE)
                .is_err()
        );
        let started = native
            .control_at(&ready.token, &ready.revision, Control::Start {})
            .unwrap();
        let target = native
            .control_at(
                &ready.token,
                &started.revision,
                Control::Target {
                    action_id: "high".into(),
                },
            )
            .unwrap();
        let advanced = native
            .control_at(
                &ready.token,
                &target.revision,
                Control::Advance { delta_ms: 100 },
            )
            .unwrap();
        let projection = arxml_trace_json(native.0.lock().unwrap().project_arxml().unwrap());
        let raw_before =
            serde_json::to_value(&native.get(&ready.token).unwrap().observations).unwrap();
        assert_eq!(projection["token"], ready.token);
        assert_eq!(projection["revision"], advanced.revision);
        assert_eq!(projection["selectionRevision"], selection["revision"]);
        let decoded_samples: Vec<_> = projection["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|row| row["decode"]["samples"].as_array())
            .flatten()
            .collect();
        assert!(
            decoded_samples
                .iter()
                .any(|sample| sample["name"] == "CommandFlags"
                    && sample["rawValue"] == "1"
                    && sample["enumLabel"] == "Enable command")
        );
        // This projection is consumed by the React component test. The native producer,
        // not a second hand-written decoder, defines both scaled and unscaled shapes.
        let fixture = serde_json::json!({
            "modelPosition": decoded_samples.iter().find(|sample| sample["name"] == "ModelPosition" && sample["rawValue"] == "10").unwrap(),
            "commandFlags": decoded_samples.iter().find(|sample| sample["name"] == "CommandFlags" && sample["rawValue"] == "1").unwrap()
        });
        let expected: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/arxml-trace-values.json"))
                .unwrap();
        assert_eq!(fixture, expected);
        let command_row = projection["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| {
                row["decode"]["samples"].as_array().is_some_and(|samples| {
                    samples.iter().any(|sample| {
                        sample["name"] == "CommandFlags" && sample["enumLabel"] == "Enable command"
                    })
                })
            })
            .unwrap();
        assert!(
            raw_before
                .as_array()
                .unwrap()
                .iter()
                .any(|raw| raw["sequence"] == command_row["sequence"]
                    && raw["identifier"] == 0x100
                    && raw["data"] == serde_json::json!([0x58, 0x02, 0x01]))
        );
        assert!(
            decoded_samples
                .iter()
                .any(|sample| sample["name"] == "ModelPosition"
                    && sample["rawValue"] == "10"
                    && sample.get("enumLabel").is_some_and(|label| label.is_null()))
        );
        assert!(
            projection["rows"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["decode"]["kind"] == "decoded" && row["sequence"].is_string())
        );
        assert!(
            native
                .arxml_install(&ready.token, &ready.revision, "1", ARXML_EXAMPLE)
                .is_err()
        );
        assert!(
            native
                .arxml_install(&ready.token, &advanced.revision, "1", &"x".repeat(32769))
                .is_err()
        );
        let second_source = ARXML_EXAMPLE.replace(
            "<COMPU-SCALE>\n                <LOWER-LIMIT INTERVAL-TYPE=\"CLOSED\">1</LOWER-LIMIT>\n                <UPPER-LIMIT INTERVAL-TYPE=\"CLOSED\">1</UPPER-LIMIT>\n                <COMPU-CONST><VT>Enable command</VT></COMPU-CONST>\n              </COMPU-SCALE>",
            "",
        );
        assert_ne!(second_source, ARXML_EXAMPLE);
        let replacement = native
            .arxml_install(&ready.token, &advanced.revision, "1", &second_source)
            .unwrap();
        assert_ne!(replacement["digest"], selection["digest"]);
        let next = arxml_trace_json(native.0.lock().unwrap().project_arxml().unwrap());
        assert_eq!(next["selectionRevision"], replacement["revision"]);
        let command = next["rows"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|row| row["decode"]["samples"].as_array().into_iter().flatten())
            .find(|sample| sample["name"] == "CommandFlags" && sample["rawValue"] == "1")
            .unwrap();
        assert!(
            command
                .get("enumLabel")
                .is_some_and(|label| label.is_null()),
            "unlisted raw value must not acquire a label"
        );
        let after_selection = native.get(&ready.token).unwrap();
        assert_eq!(after_selection.revision, advanced.revision);
        assert_eq!(
            serde_json::to_value(&after_selection.observations).unwrap(),
            raw_before
        );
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
            serde_json::json!({"ready":fixture(&ready),"observed":fixture(&observed)}),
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
    fn python_import_preview_to_bench_to_native_owner_uses_the_generated_panel() {
        use std::{fs, process::Command};
        let temp =
            std::env::temp_dir().join(format!("cansim-native-import-{}", std::process::id()));
        fs::create_dir(&temp).unwrap();
        fs::create_dir(temp.join("config")).unwrap();
        fs::create_dir(temp.join("panels")).unwrap();
        fs::write(temp.join("config/workspace.py"), "low = TargetAction(id='low', target_ticks=400)\nhigh = TargetAction(id='custom-high', target_ticks=550)\nworkspace = MotorWorkspace(name='Python import bench', status_period_ms=50, actions=(low, high))\n").unwrap();
        fs::write(temp.join("panels/main.py"), "panel = Panel(title='Python controls')\npanel.button('Move from Python', action=actions['custom-high'])\npanel.value('Position', source=motor.reported_actual_ticks)\n").unwrap();
        let path = temp.join("generated.json");
        let generated = Command::new(crate::PYTHON)
            .arg(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../../examples/motor-workspace/generate.py"),
            )
            .args([
                "--workspace",
                temp.to_str().unwrap(),
                "--output",
                path.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            generated.status.success(),
            "{}",
            String::from_utf8_lossy(&generated.stderr)
        );
        let document = include_str!("../../../../examples/servo-workbench/servo.bench.json");
        let native = NativeVirtualMotorWorkspace::default();
        let preview = crate::servo_workbench::prepare_servo_workbench(
            document.into(),
            Some(fs::read_to_string(path).unwrap()),
        )
        .unwrap();
        assert!(
            native.current().is_err(),
            "preview cannot create a native run"
        );
        let json = serde_json::to_value(preview).unwrap();
        let imported = json["document"].as_str().unwrap();
        let ready = native.load_bench(imported, "0").unwrap();
        assert_eq!(ready.name, "Python import bench");
        assert_eq!(ready.phase, "ready");
        let panel = serde_json::to_value(&ready.panel).unwrap();
        assert_eq!(panel["title"], "Python controls");
        assert_eq!(panel["widgets"][0]["label"], "Move from Python");
        native.control(&ready.token, Control::Start {}).unwrap();
        assert!(
            native
                .load_bench(imported, &native.current().unwrap().revision)
                .is_err()
        );
        native
            .control(
                &ready.token,
                Control::Target {
                    action_id: "custom-high".into(),
                },
            )
            .unwrap();
        native
            .control(&ready.token, Control::Advance { delta_ms: 50 })
            .unwrap();
        let observed = native.current().unwrap();
        assert_eq!(observed.latest_status.as_ref().unwrap().target_ticks, 550);
        assert_eq!(observed.latest_status.as_ref().unwrap().actual_ticks, 5);
        assert!(!observed.observations.is_empty());
        fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn servo_workbench_load_copies_edited_panel_and_uses_the_real_owner() {
        let native = NativeVirtualMotorWorkspace::default();
        let mut document: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../examples/servo-workbench/servo.bench.json"
        ))
        .unwrap();
        document["name"] = "Edited servo bench".into();
        document["workspace"]["actions"][1]["target_ticks"] = 550.into();
        let ready = native.load_bench(&document.to_string(), "0").unwrap();
        assert_eq!(ready.name, "Edited servo bench");
        assert!(ready.cyclic_command.is_none());
        assert!(ready.panel.is_some());
        assert!(native.load_bench(&document.to_string(), "0").is_err());
        native.control(&ready.token, Control::Start {}).unwrap();
        document["workspace"]["actions"][1]["target_ticks"] = 600.into();
        assert!(
            native
                .load_bench(&document.to_string(), &native.current().unwrap().revision)
                .is_err()
        );
        native
            .control(
                &ready.token,
                Control::Target {
                    action_id: "high".into(),
                },
            )
            .unwrap();
        native
            .control(&ready.token, Control::Advance { delta_ms: 100 })
            .unwrap();
        let observed = native.current().unwrap();
        assert_eq!(observed.latest_status.as_ref().unwrap().target_ticks, 550);
        assert_eq!(observed.latest_status.as_ref().unwrap().actual_ticks, 10);
    }

    #[test]
    fn rich_panel_input_native_dto_uses_the_frozen_owner_and_original_status() {
        let native = NativeVirtualMotorWorkspace::default();
        let mut document: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../examples/servo-workbench/servo.bench.json"
        ))
        .unwrap();
        document["workspace"] = serde_json::from_str(include_str!(
            "../../../../examples/motor-workspace/rich-servo.workspace.json"
        ))
        .unwrap();
        let ready = native.load_bench(&document.to_string(), "0").unwrap();
        let panel = serde_json::to_value(&ready.panel).unwrap();
        assert_eq!(panel["widgets"][0]["kind"], "targetInput");
        assert_eq!(panel["widgets"][0]["step"], 5);
        assert!(panel["widgets"][3]["value"].is_null());
        let mut running = native.control(&ready.token, Control::Start {}).unwrap();
        for value in [399, 552, 601] {
            assert!(
                native
                    .control_at(
                        &running.token,
                        &running.revision,
                        Control::Input {
                            input_id: "target".into(),
                            value
                        }
                    )
                    .is_err()
            );
            // Refusals keep an operation receipt/revision, but no engine command or time.
            running = native.current().unwrap();
            assert!(running.requested_target_ticks.is_none());
            assert_eq!(running.virtual_time_ns, "0");
            assert!(running.observations.is_empty());
        }
        native
            .control_at(
                &running.token,
                &running.revision,
                Control::Input {
                    input_id: "target".into(),
                    value: 550,
                },
            )
            .unwrap();
        assert!(
            native
                .control_at(
                    &running.token,
                    &running.revision,
                    Control::Input {
                        input_id: "target".into(),
                        value: 500
                    }
                )
                .is_err(),
            "old input revision cannot issue another command"
        );
        let observed = native
            .control(&ready.token, Control::Advance { delta_ms: 100 })
            .unwrap();
        let panel = serde_json::to_value(&observed.panel).unwrap();
        assert_eq!(panel["widgets"][0]["value"], 550);
        assert_eq!(panel["widgets"][3]["kind"], "gauge");
        assert_eq!(panel["widgets"][3]["value"], 10);
        assert_eq!(observed.latest_status.as_ref().unwrap().target_ticks, 550);
        assert_eq!(observed.latest_status.as_ref().unwrap().actual_ticks, 10);
    }

    #[test]
    fn bundled_servo_example_opens_ready_and_respects_owner_guards() {
        let native = NativeVirtualMotorWorkspace::default();
        let ready = native.load_servo_at("0").unwrap();
        assert_eq!(ready.name, "Servo panel bench");
        assert_eq!(ready.phase, "ready");
        assert_eq!(ready.virtual_time_ns, "0");
        assert!(ready.panel.is_some());
        assert!(ready.latest_status.is_none());
        assert!(
            native.load_servo_at("0").is_err(),
            "stale revision cannot replace owner"
        );
        let running = native
            .control_at(&ready.token, &ready.revision, Control::Start {})
            .unwrap();
        assert!(
            native.load_servo_at(&running.revision).is_err(),
            "running owner cannot be replaced"
        );
        assert_eq!(native.current().unwrap().token, ready.token);
    }

    #[test]
    fn one_shot_servo_history_is_raw_linked_in_the_native_snapshot() {
        use cansim_automation::{McpServer, serve};
        use serde_json::json;
        let native = NativeVirtualMotorWorkspace::default();
        let ready = native.load_servo_at("0").unwrap();
        native.control(&ready.token, Control::Start {}).unwrap();
        native
            .control(
                &ready.token,
                Control::Target {
                    action_id: "high".into(),
                },
            )
            .unwrap();
        native
            .control(&ready.token, Control::Advance { delta_ms: 100 })
            .unwrap();
        let observed = native
            .control(&ready.token, Control::Advance { delta_ms: 100 })
            .unwrap();
        let serialized = serde_json::to_value(&observed).unwrap();
        let samples = serialized["statusSamples"]
            .as_array()
            .expect("all workspaces expose bounded status samples");
        assert_eq!(samples.len(), 2);
        assert_eq!(samples[0]["actualTicks"], 10);
        assert_eq!(samples[1]["actualTicks"], 20);
        assert_eq!(samples[0]["atNs"], "100000000");
        assert_eq!(samples[1]["atNs"], "200000000");
        for sample in samples {
            assert!(serialized["observations"].as_array().unwrap().iter().any(
                |raw| raw["sequence"] == sample["rawSequence"]
                    && raw["atNs"] == sample["atNs"]
                    && raw["identifier"] == 0x101
            ));
        }
        let mut bridge = DesktopBridge::start(native.0.clone(), false).unwrap();
        let mut mcp = McpServer::attach(&bridge.endpoint(), bridge.token(), false).unwrap();
        let messages = [
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"servo-history","version":"1"}}}),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_session_inspect","arguments":{}}}),
        ];
        let input = messages
            .iter()
            .map(|message| format!("{message}\n"))
            .collect::<String>();
        let mut output = Vec::new();
        serve(&mut mcp, std::io::Cursor::new(input), &mut output).unwrap();
        let replies: Vec<serde_json::Value> = String::from_utf8(output)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let api = &replies[1]["result"]["structuredContent"];
        assert_eq!(api["session_token"], observed.session_ref);
        for (desktop, api_sample) in samples
            .iter()
            .zip(api["status_samples"].as_array().unwrap())
        {
            assert_eq!(desktop["rawSequence"], api_sample["raw_sequence"]);
            assert_eq!(desktop["atNs"], api_sample["at_ns"]);
            assert_eq!(desktop["actualTicks"], api_sample["actual_ticks"]);
            assert_eq!(desktop["targetTicks"], api_sample["target_ticks"]);
            assert_eq!(desktop["moving"], api_sample["moving"]);
        }
        assert_eq!(
            samples.len(),
            api["status_samples"].as_array().unwrap().len()
        );
        bridge.close().unwrap();

        // The real DTO is also consumed by the frontend test, so the chart
        // assertion cannot accidentally agree with an independently hand-built fake.
        let produced = fixture(&observed);
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../target/cansim/servo-history-native-produced.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, serde_json::to_vec_pretty(&produced).unwrap()).unwrap();
        let golden: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/servo-history-native.json"
        ))
        .unwrap();
        assert_eq!(produced, golden);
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
        let result = Command::new(crate::PYTHON)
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
