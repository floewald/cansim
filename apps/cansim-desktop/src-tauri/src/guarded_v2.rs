//! Explicit native binding of the existing audited worker and optional trace.

use crate::gateway_lease::GatewayLeases;
use crate::guarded_diagnostics::{DiagnosticReport, NativeDiagnostics};
use crate::guarded_recording::{
    NativeFrame, NativeMotorSample, NativeSavedRecordingPage, frame, motor_sample, read_page,
};
use crate::workspace_panel::{PanelValues, ProjectedWorkspacePanel};
use cansim_application::*;
use cansim_physical::{
    gateway_capture_admission_v2::CaptureAdmissionKindV2, gateway_tx_payload_v2::TxScopeV2,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    hash::{BuildHasher, Hasher},
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::Manager;
#[path = "guarded_servo.rs"]
mod servo;
use servo::{NativeServoDemoSnapshot, NativeServoPreflight};

struct NativePort(Box<dyn RxSessionV2Port + Send>);
impl RxSessionV2Port for NativePort {
    fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        self.0.read(b)
    }
    fn write_frame(&mut self, b: &[u8]) -> Result<(), String> {
        self.0.write_frame(b)
    }
    fn inspect_first_fault(&mut self, original: &RxSessionV2Receipt) {
        self.0.inspect_first_fault(original)
    }
}
type Clock = Box<dyn FnMut() -> u64 + Send>;
const REQUIRED_AUDIT_BYTES: usize = 64 * 1024 * 1024;
fn observed_port<P: std::io::Read + Write + Send + 'static>(
    port: cansim_esp32_serial::SessionV2GuardedSerial<P>,
    capture: Option<cansim_esp32_serial::DiagnosticCapture>,
) -> NativePort {
    match capture {
        Some(c) => NativePort(Box::new(port.with_diagnostics(c))),
        None => NativePort(Box::new(port)),
    }
}
type Worker = BackgroundGuardedMotorSessionV2Owner<NativePort, Clock>;
struct PreparedSession {
    worker: Worker,
    origin_device_us: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeGuardedRequest {
    #[serde(skip)]
    rust_first_fault: Option<cansim_esp32_serial::FirstFaultCapture>,
    port: String,
    #[serde(skip)]
    configured_network: Option<String>,
    profile: String,
    isolated_bench: bool,
    servo_disconnected: bool,
    #[serde(default)]
    servo_preflight: Option<NativeServoPreflight>,
    #[serde(default)]
    record_traffic: bool,
    #[serde(default)]
    serial_diagnostics: bool,
}
impl NativeGuardedRequest {
    fn validate(&self) -> Result<(), String> {
        if self.rust_first_fault.is_some() && !self.serial_diagnostics {
            return Err("Rust first-fault collection requires bounded serial diagnostics".into());
        }
        if self.profile != "session-v2-guarded"
            || !self.isolated_bench
            || self.port.is_empty()
            || self.port.len() > 256
            || self.port.trim() != self.port
            || self.port.chars().any(char::is_control)
        {
            return Err("explicit guarded-v2 endpoint and isolated bench required".into());
        }
        match (&self.servo_preflight, self.servo_disconnected) {
            (None, true) => (),
            (Some(preflight), false) => {
                preflight.validate()?;
            }
            _ => return Err(
                "choose either disconnected servo or complete powered-servo preflight, never both"
                    .into(),
            ),
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeGuardedSnapshot {
    #[serde(skip_serializing_if = "Option::is_none")]
    servo_demo: Option<NativeServoDemoSnapshot>,
    attempt_id: String,
    port: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    configured_network: Option<String>,
    destination: String,
    operation: &'static str,
    connected: bool,
    joined: bool,
    releasable: bool,
    source_state: Option<String>,
    capture_stop_confirmed: Option<bool>,
    source_omitted_records: Option<String>,
    source_omitted_bytes: Option<String>,
    receipt_kind: &'static str,
    armed: bool,
    disarm_confirmed: bool,
    audit_finished: bool,
    error: Option<String>,
    total_records: String,
    display_omitted: String,
    observations: Vec<NativeFrame>,
    recording: Option<NativeRecording>,
    audit_finish_attempted: bool,
    selection_token: Option<String>,
    command_waiting: bool,
    command_uncertain: Option<String>,
    commands: Vec<NativeCommandProgress>,
    last_staging: Option<NativeStaging>,
    can_arm: bool,
    can_target: bool,
    can_disarm: bool,
    can_cancel: bool,
    capture_origin_device_us: Option<String>,
    motor_samples: Vec<NativeMotorSample>,
    serial_diagnostics: Option<DiagnosticReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    workspace_actions: Option<NativeWorkspaceActions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    command_cycles: Option<NativeCommandCycles>,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativeCommandCycles {
    started: usize,
    limit: Option<usize>,
    history_omitted: String,
    budget_reached: bool,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativeWorkspaceActions {
    name: String,
    actions: Vec<NativeWorkspaceAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    panel: Option<ProjectedWorkspacePanel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    panel_evidence: Option<NativePanelEvidence>,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativePanelEvidence {
    requested: Option<NativePanelIntent>,
    reported: Option<NativePanelStatus>,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativePanelIntent {
    request_id: String,
    prepared_at_us: String,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativePanelStatus {
    raw_record_index: String,
    device_time_us: String,
    host_receipt_us: String,
    boot: String,
    capture_epoch: String,
    nonce: String,
    configuration: String,
    stream_sequence: String,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativeWorkspaceAction {
    id: String,
    target_ticks: u16,
}
impl NativeWorkspaceActions {
    fn from_binding(
        value: &GuardedWorkspaceActions,
        evidence: Option<&GuardedMotorPanelEvidence>,
    ) -> Self {
        let evidence = evidence.cloned().unwrap_or_default();
        let values = PanelValues {
            requested: evidence
                .requested
                .as_ref()
                .map(|intent| intent.target_ticks),
            reported_target: evidence.reported.as_ref().map(|status| status.target_ticks),
            reported_actual: evidence.reported.as_ref().map(|status| status.actual_ticks),
            status_available: evidence.reported.is_some(),
        };
        Self {
            panel: value
                .panel()
                .map(|panel| ProjectedWorkspacePanel::new(panel, &values)),
            panel_evidence: value.panel().map(|_| NativePanelEvidence {
                requested: evidence.requested.map(|intent| NativePanelIntent {
                    request_id: intent.request_id.value().to_string(),
                    prepared_at_us: intent.prepared_at.value().to_string(),
                }),
                reported: evidence.reported.map(|status| NativePanelStatus {
                    raw_record_index: status.raw_record_index.to_string(),
                    device_time_us: status.device_time_us.to_string(),
                    host_receipt_us: status.received_at.value().to_string(),
                    boot: status.scope.identity.boot.to_string(),
                    capture_epoch: status.scope.identity.capture_epoch.to_string(),
                    nonce: status
                        .scope
                        .identity
                        .nonce
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect(),
                    configuration: status.scope.configuration.to_string(),
                    stream_sequence: status.stream_sequence.to_string(),
                }),
            }),
            name: value.name().into(),
            actions: value
                .actions()
                .iter()
                .map(|a| NativeWorkspaceAction {
                    id: a.id.clone(),
                    target_ticks: a.target_ticks,
                })
                .collect(),
        }
    }
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativeRecording {
    submitted: String,
    acknowledged: String,
    accepting: bool,
    finished: bool,
    closed: bool,
    failure: Option<String>,
    limit_reason: Option<String>,
    admission_closed: bool,
    finish_attempted: bool,
}
fn recording_view(s: RxSessionV2RecorderSnapshot, admission_closed: bool) -> NativeRecording {
    NativeRecording {
        submitted: s.submitted.to_string(),
        acknowledged: s.acknowledged.to_string(),
        accepting: s.accepting,
        finished: s.finished,
        closed: s.closed,
        failure: s.first_failure,
        limit_reason: s.limit_reason.map(|r| format!("{r:?}")),
        admission_closed,
        finish_attempted: false,
    }
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativeCommandProgress {
    request_id: String,
    action: &'static str,
    phase: &'static str,
    prepared_at_us: String,
    dispatch_finished_at_us: Option<String>,
    controller_tx_id: Option<String>,
    controller_outcome: Option<String>,
    last_device_time_us: Option<String>,
    last_host_receipt_us: Option<String>,
    fault: Option<String>,
}
fn command_view(c: &GuardedCommandSnapshotV2) -> NativeCommandProgress {
    use cansim_physical::gateway_tx_payload_v2::TxControlV2;
    let (phase, tx, outcome) = match c.phase {
        GuardedCommandPhaseV2::Prepared => ("prepared", None, None),
        GuardedCommandPhaseV2::AwaitingGateway => ("awaitingGateway", None, None),
        GuardedCommandPhaseV2::DispatchUncertain => ("dispatchUncertain", None, None),
        GuardedCommandPhaseV2::GrantObserved { .. } => ("grantObserved", None, None),
        GuardedCommandPhaseV2::AwaitingController { tx_id } => {
            ("awaitingController", Some(tx_id.to_string()), None)
        }
        GuardedCommandPhaseV2::TerminalObserved { tx_id, outcome } => (
            "terminalObserved",
            Some(tx_id.to_string()),
            Some(format!("{outcome:?}")),
        ),
        GuardedCommandPhaseV2::ControllerUnknown { tx_id } => {
            ("controllerUnknown", Some(tx_id.to_string()), None)
        }
        GuardedCommandPhaseV2::DisableObserved => ("disarmObserved", None, None),
        GuardedCommandPhaseV2::Rejected { reason } => {
            ("rejected", None, Some(format!("{reason:?}")))
        }
    };
    NativeCommandProgress {
        request_id: c.request_id.value().to_string(),
        action: match c.request.control {
            TxControlV2::Arm => "arm",
            TxControlV2::MoveTo { .. } => "target",
            TxControlV2::Disarm { .. } => "disarm",
        },
        phase,
        prepared_at_us: c.prepared_at.value().to_string(),
        dispatch_finished_at_us: c.dispatch_finished_at.map(|t| t.value().to_string()),
        controller_tx_id: tx,
        controller_outcome: outcome,
        last_device_time_us: c
            .last_result
            .map(|r| r.result.metadata.device_time_us.to_string()),
        last_host_receipt_us: c.last_result.map(|r| r.received_at.value().to_string()),
        fault: c.first_fault.map(|f| f.to_string()),
    }
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativeStaging {
    outcome: &'static str,
    request_id: Option<String>,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum NativeAction {
    Arm,
    // Empty struct, not a unit variant: serde must reject ignored extra fields.
    Neutral {},
    Target {
        #[serde(rename = "targetTicks")]
        target_ticks: u16,
    },
    WorkspaceInput {
        #[serde(rename = "inputId")]
        input_id: String,
        value: u16,
    },
    WorkspaceTarget {
        #[serde(rename = "actionId")]
        action_id: String,
    },
    Disarm,
    CancelPending,
}
impl NativeAction {
    fn action(&self) -> Result<GuardedMotorSessionV2Action, String> {
        Ok(match *self {
            Self::Arm => GuardedMotorSessionV2Action::Arm,
            Self::Target { target_ticks } if target_ticks <= 1000 => {
                GuardedMotorSessionV2Action::Target(target_ticks)
            }
            Self::Target { .. } => return Err("target must be 0..1000 ticks".into()),
            Self::WorkspaceTarget { .. } | Self::WorkspaceInput { .. } => {
                return Err("named target requires a bound workspace".into());
            }
            Self::Neutral {} => {
                return Err("neutral requires the explicit servo demo profile".into());
            }
            Self::Disarm => GuardedMotorSessionV2Action::Disarm,
            Self::CancelPending => GuardedMotorSessionV2Action::CancelPending,
        })
    }
    fn resolve(
        &self,
        binding: Option<&GuardedWorkspaceActions>,
        servo_policy: Option<GuardedMotorTargetPolicyV2>,
    ) -> Result<GuardedMotorSessionV2Action, String> {
        match self {
            Self::Neutral {}
                if matches!(servo_policy, Some(
                    GuardedMotorTargetPolicyV2::ServoNeutralRequired
                    | GuardedMotorTargetPolicyV2::ServoReducedRange
                )) => { Ok(GuardedMotorSessionV2Action::Target(500)) }
            Self::Target { .. } if servo_policy.is_some() => {
                Err("powered servo uses explicit neutral500 or bound reduced-range names, not numeric targets".into())
            }
            Self::WorkspaceTarget { .. } | Self::WorkspaceInput { .. }
                if servo_policy.is_some_and(|p| p != GuardedMotorTargetPolicyV2::ServoReducedRange) => {
                    Err("send the separate neutral500 action before any named servo target".into())
                }
            Self::WorkspaceInput { input_id, value } => Ok(GuardedMotorSessionV2Action::Target(
                binding.ok_or("no workspace inputs bound to this attempt")?.input_target_for(input_id, *value).map_err(|e|e.to_string())?
            )),
            Self::WorkspaceTarget { action_id } => Ok(GuardedMotorSessionV2Action::Target(
                binding
                    .ok_or("no workspace actions bound to this attempt")?
                    .target_for(action_id)
                    .map_err(|e| e.to_string())?,
            )),
            Self::Target { .. } if binding.is_some() => {
                Err("use a named workspace action on this bound attempt".into())
            }
            _ => self.action(),
        }
    }
}
struct Attempt {
    servo_preflight: Option<NativeServoPreflight>,
    workspace_actions: Option<GuardedWorkspaceActions>,
    port: String,
    configured_network: Option<String>,
    destination: PathBuf,
    operation: &'static str,
    worker: Option<Worker>,
    handle: Option<GuardedMotorSessionV2Handle>,
    setup_records: Vec<RxSessionV2Record>,
    setup_receipt: Option<Box<RxSessionV2Receipt>>,
    joined: bool,
    audit_finished: bool,
    audit_finish_attempted: bool,
    recording: Option<RxSessionV2RecorderHandle>,
    failed_setup_recording: Option<RxSessionV2RecorderSnapshot>,
    trace_admission_closed: bool,
    trace_finish_attempted: bool,
    trace_finish_error: Option<String>,
    selection: Option<(String, GuardedMotorSessionV2Selection)>,
    command_waiting: bool,
    command_uncertain: Option<String>,
    last_staging: Option<NativeStaging>,
    origin_device_us: Option<u64>,
    diagnostics: Option<Arc<NativeDiagnostics>>,
    error: Option<String>,
}
#[derive(Default)]
pub struct NativeGuardedV2(Mutex<BTreeMap<String, Attempt>>);
fn nonce() -> [u8; 16] {
    // Correlation, not authentication or reusable transmit authority.
    let mut b = [0; 16];
    for half in b.chunks_exact_mut(8) {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write(b"native-guarded-v2");
        half.copy_from_slice(&h.finish().to_le_bytes());
    }
    if b == [0; 16] {
        b[0] = 1;
    }
    b
}
fn hex_nonce() -> String {
    nonce().iter().map(|b| format!("{b:02x}")).collect()
}
impl Attempt {
    fn releasable(&self) -> bool {
        // An unconfirmed write remains an unresolved lifecycle fact, even
        // after source join; releasing the row must not hide it.
        let unresolved = |records: &[RxSessionV2Record]| {
            records.iter().any(|r| {
                matches!(
                    r,
                    RxSessionV2Record::Write {
                        outcome: cansim_physical::session_v2_recording::RxSessionV2WriteOutcome::Pending
                            | cansim_physical::session_v2_recording::RxSessionV2WriteOutcome::Uncertain(_),
                        ..
                    }
                )
            })
        };
        if unresolved(&self.setup_records)
            || self
                .setup_receipt
                .as_ref()
                .is_some_and(|r| unresolved(&r.records))
            || self
                .worker
                .as_ref()
                .and_then(|w| w.receipt())
                .is_some_and(|r| unresolved(&r.records))
        {
            return false;
        }
        if self.joined
            && self.operation == "setupFailed"
            && self.worker.is_none()
            && !self.command_waiting
            && self.command_uncertain.is_none()
            && self
                .failed_setup_recording
                .as_ref()
                .is_none_or(|s| s.finished || s.closed)
        {
            return true;
        }
        if !self.joined
            || self.operation != "idle"
            || self.command_waiting
            || self.command_uncertain.is_some()
            || self.error.is_some()
            || !self.audit_finished
            || self.worker.as_ref().and_then(|w| w.receipt()).is_none()
        {
            return false;
        }
        // Faults and setup receipts can exist only in memory. Keep the row
        // until a durable, reviewable fault archive is available.
        let Some(handle) = self.handle.as_ref() else {
            return false;
        };
        let Ok(view) = handle.snapshot() else {
            return false;
        };
        if view.worker_failure.is_some()
            || view.control.first_fault.is_some()
            || view.control.audit_failure.is_some()
            || self
                .worker
                .as_ref()
                .and_then(|w| w.receipt())
                .is_some_and(|r| r.first_fault.is_some())
        {
            return false;
        }
        // The background owner drains source records into its bounded view.
        // Inspect the retained writes too before discarding the live handle.
        let mut cursor = None;
        loop {
            let Ok(page) = handle.page(cursor, 256) else {
                return false;
            };
            if page
                .records
                .iter()
                .any(|r| unresolved(std::slice::from_ref(r.as_ref())))
            {
                return false;
            }
            if page.records.is_empty() {
                break;
            }
            cursor = Some(page.next);
        }
        // A joined source can still own an unfinished traffic writer.
        self.recording
            .as_ref()
            .is_none_or(|r| r.snapshot().is_ok_and(|s| s.finished || s.closed))
            && self
                .failed_setup_recording
                .as_ref()
                .is_none_or(|s| s.finished || s.closed)
    }
    fn snapshot(&mut self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        let page = self
            .handle
            .as_ref()
            .map(|h| h.page(None, 128))
            .transpose()?;
        let view = self.handle.as_ref().map(|h| h.snapshot()).transpose()?;
        match view.as_ref().and_then(|v| v.selection) {
            Some(s) if self.selection.as_ref().map(|(_, old)| *old) != Some(s) => {
                self.selection = Some((hex_nonce(), s))
            }
            None => self.selection = None,
            _ => (),
        }
        let commands: Vec<_> = view
            .as_ref()
            .map(|v| v.control.commands.iter().map(command_view).collect())
            .unwrap_or_default();
        let live = view.as_ref().is_some_and(|v| !v.closed)
            && !self.joined
            && self.operation == "idle"
            && !self.command_waiting;
        let pending = view.as_ref().is_some_and(|v| v.control.pending.is_some());
        let healthy = live
            && self.command_uncertain.is_none()
            && view.as_ref().is_some_and(|v| {
                v.worker_failure.is_none()
                    && v.control.first_fault.is_none()
                    && v.control.audit_failure.is_none()
            });
        let receipt = self
            .setup_receipt
            .as_deref()
            .or_else(|| self.worker.as_ref().and_then(|w| w.receipt()));
        let setup_records = receipt
            .map(|r| r.records.as_slice())
            .unwrap_or(&self.setup_records);
        let (total, omitted, observations, motor_samples) = if let Some(p) = page {
            let samples = project_session_v2_motor_samples(p.omitted_before_page, &p.records)?;
            (
                view.as_ref().unwrap().total_records,
                p.omitted_before_page,
                p.records
                    .iter()
                    .enumerate()
                    .filter_map(|(i, r)| frame(r, p.omitted_before_page + i as u64))
                    .collect(),
                samples.into_iter().map(motor_sample).collect(),
            )
        } else {
            let n = setup_records.len().saturating_sub(128);
            (
                setup_records.len() as u64,
                n as u64,
                setup_records
                    .iter()
                    .enumerate()
                    .skip(n)
                    .filter_map(|(i, r)| frame(r, i as u64))
                    .collect(),
                project_session_v2_motor_samples(
                    n as u64,
                    &setup_records
                        .iter()
                        .skip(n)
                        .cloned()
                        .map(std::sync::Arc::new)
                        .collect::<Vec<_>>(),
                )?
                .into_iter()
                .map(motor_sample)
                .collect(),
            )
        };
        Ok(NativeGuardedSnapshot {
            servo_demo: self
                .servo_preflight
                .as_ref()
                .map(|p| NativeServoDemoSnapshot {
                    preflight: p.clone(),
                    neutral_required: view.as_ref().is_none_or(|v| {
                        v.control.target_policy != GuardedMotorTargetPolicyV2::ServoReducedRange
                    }),
                }),
            command_cycles: view.as_ref().map(|v| NativeCommandCycles {
                started: v.control.cycles_started,
                limit: (!v.control.audit_growing).then_some(v.control.cycle_limit),
                history_omitted: v.control.commands_omitted.to_string(),
                budget_reached: v.control.control_budget_reached,
            }),
            workspace_actions: self.workspace_actions.as_ref().map(|binding| {
                NativeWorkspaceActions::from_binding(binding, view.as_ref().map(|v| &v.motor_panel))
            }),
            attempt_id: id.into(),
            port: self.port.clone(),
            configured_network: self.configured_network.clone(),
            destination: self.destination.to_string_lossy().into_owned(),
            operation: self.operation,
            connected: view.as_ref().is_some_and(|v| !v.closed),
            joined: self.joined,
            releasable: self.releasable(),
            source_state: view
                .as_ref()
                .and_then(|v| v.control.source_state.map(|s| format!("{s:?}")))
                .or_else(|| receipt.map(|r| format!("{:?}", r.state))),
            capture_stop_confirmed: receipt.map(|r| r.stop_confirmed),
            source_omitted_records: receipt.map(|r| r.omitted_records.to_string()),
            source_omitted_bytes: receipt.map(|r| r.omitted_bytes.to_string()),
            receipt_kind: if receipt.is_some() {
                "closedSourceReceipt"
            } else if view.is_some() {
                "backgroundView"
            } else {
                "setupPrefixOnly"
            },
            // A closed snapshot is historical and must never expose live permission.
            armed: view.as_ref().is_some_and(|v| !v.closed && v.control.armed),
            disarm_confirmed: view.as_ref().is_some_and(|v| v.control.disarm_confirmed),
            audit_finished: self.audit_finished,
            error: self.error.clone().or_else(|| {
                view.as_ref().and_then(|v| {
                    v.worker_failure
                        .clone()
                        .or(v.control.first_fault.clone())
                        .or(v.control.audit_failure.clone())
                })
            }),
            total_records: total.to_string(),
            display_omitted: omitted.to_string(),
            observations,
            motor_samples,
            capture_origin_device_us: self.origin_device_us.map(|t| t.to_string()),
            serial_diagnostics: self.diagnostics.as_ref().map(|d| d.view()),
            audit_finish_attempted: self.audit_finish_attempted,
            selection_token: self.selection.as_ref().map(|(t, _)| t.clone()),
            command_waiting: self.command_waiting,
            command_uncertain: self.command_uncertain.clone(),
            can_arm: healthy && view.as_ref().is_some_and(|v| v.control.can_arm),
            can_target: healthy && view.as_ref().is_some_and(|v| v.control.can_target),
            can_disarm: live && view.as_ref().is_some_and(|v| v.control.can_disarm),
            can_cancel: live && pending,
            commands,
            last_staging: self.last_staging.clone(),
            recording: self
                .recording
                .as_ref()
                .map(|r| r.snapshot())
                .transpose()?
                .or(self.failed_setup_recording.clone())
                .map(|s| {
                    let mut v = recording_view(s, self.trace_admission_closed);
                    v.finish_attempted = self.trace_finish_attempted;
                    if v.failure.is_none() {
                        v.failure = self.trace_finish_error.clone();
                    }
                    v
                }),
        })
    }
}
struct SetupFailure {
    message: String,
    records: Vec<RxSessionV2Record>,
    receipt: Option<Box<RxSessionV2Receipt>>,
    recording: Option<RxSessionV2RecorderSnapshot>,
}
impl From<String> for SetupFailure {
    fn from(message: String) -> Self {
        Self {
            message,
            records: vec![],
            receipt: None,
            recording: None,
        }
    }
}
fn failed(rx: RxSessionV2Owner<NativePort, Clock>, message: String) -> SetupFailure {
    // This explicit STARTUP failure path alone opts into the adapter hook.
    // Ordinary close/background shutdown/Drop/panic remain no-query paths.
    let (receipt, ()) =
        rx.close_with_diagnostics(|port, original| port.inspect_first_fault(original));
    SetupFailure {
        message: receipt
            .first_fault
            .clone()
            .map_or_else(|| message.clone(), |f| format!("{message}: {f}")),
        records: vec![],
        receipt: Some(Box::new(receipt)),
        recording: None,
    }
}
fn preserve_trace(
    recording: Option<RxSessionV2RecorderWorker>,
    mut failure: SetupFailure,
) -> SetupFailure {
    // Every caller has already consumed/closed the source. Sink joins must
    // never delay releasing its port/reservation, even on constructor failure.
    if let Some(mut recording) = recording {
        let records = failure
            .receipt
            .as_ref()
            .map(|r| r.records.as_slice())
            .unwrap_or(&failure.records);
        for r in records {
            if recording.submit(std::sync::Arc::new(r.clone())).is_err() {
                break;
            }
        }
        let handle = recording.handle();
        match recording.close() {
            Ok(s) => failure.recording = Some(s),
            Err(e) => {
                failure
                    .message
                    .push_str(&format!("; optional prefix close: {e}"));
                failure.recording = handle.snapshot().ok();
            }
        }
    }
    failure
}
fn setup(
    registry: &ConnectionReservationRegistry,
    destination: &Path,
    nonce: [u8; 16],
    request: &NativeGuardedRequest,
    size_policy: cansim_physical::recording_size::RecordingSizePolicy,
    diagnostics: &mut Option<Arc<NativeDiagnostics>>,
    opener: impl FnOnce(Option<cansim_esp32_serial::DiagnosticCapture>) -> Result<NativePort, String>,
) -> Result<PreparedSession, SetupFailure> {
    // Preflight actual create-new storage BEFORE opening serial; successful
    // preflight is not a guarantee against later disk failure. Leave evidence.
    std::fs::create_dir_all(destination.parent().ok_or("missing parent".to_owned())?)
        .map_err(|e| e.to_string())?;
    std::fs::create_dir(destination).map_err(|e| e.to_string())?;
    let mut probe = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination.join("storage-preflight"))
        .map_err(|e| e.to_string())?;
    probe
        .write_all(b"guarded-v2 native setup; not command audit\n")
        .and_then(|_| probe.sync_all())
        .map_err(|e| e.to_string())?;
    drop(probe);
    if let Some(preflight) = &request.servo_preflight {
        preflight.validate()?;
        // Persist operator declarations before the opener, without any native
        // owner lock. This is separate from immutable command audit evidence.
        let bytes = serde_json::to_vec_pretty(&serde_json::json!({
            "version":1, "kind":"operatorDeclarationNotHardwareProof",
            "profile":"session-v2-guarded-servo-demo", "port":request.port,
            "configuredNetwork":request.configured_network, "preflight":preflight
        }))
        .map_err(|e| e.to_string())?;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination.join("servo-preflight.json"))
            .map_err(|e| e.to_string())?;
        file.write_all(&bytes)
            .and_then(|_| file.sync_all())
            .map_err(|e| e.to_string())?;
    }
    // Keep this handle outside consuming owner/worker constructors so every
    // setup error can export after those constructors have released the source.
    if request.serial_diagnostics {
        *diagnostics = Some(Arc::new(NativeDiagnostics::create_with_first_fault(
            destination,
            request.rust_first_fault.clone(),
        )?));
    }
    let source = RxSessionV2ArchiveSource {
        origin: RxSessionV2ArchiveOrigin::LiveEsp32Gateway,
        adapter: 1,
        channel: 0,
    };
    let recording = if request.record_traffic {
        Some(RxSessionV2RecorderWorker::start_growing(
            256,
            GrowingRxSessionV2Recording::create(
                destination.join("capture.csrs"),
                crate::guarded_v2::nonce(),
                source,
                size_policy,
            )
            .map_err(|e| e.to_string())?,
        )?)
    } else {
        None
    };
    let started = Instant::now();
    let clock: Clock =
        Box::new(move || u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX));
    let mut rx = match RxSessionV2Owner::open_guarded_observer(
        registry,
        nonce,
        500000,
        RxSessionV2Limits::default(),
        || match diagnostics.as_ref() {
            Some(d) => d
                .observe_open(|| opener(Some(d.capture())))
                .map(|p| NativePort(Box::new(p))),
            None => opener(None),
        },
        clock,
    ) {
        Ok(rx) => rx,
        Err(e) => return Err(preserve_trace(recording, e.into())),
    };
    while rx.state() != RxSessionV2State::Capturing {
        if rx.state() == RxSessionV2State::Failed || started.elapsed() >= Duration::from_secs(3) {
            return Err(preserve_trace(
                recording,
                failed(
                    rx,
                    "capture handshake failed/deadline; no control requested".into(),
                ),
            ));
        }
        rx.poll();
        std::thread::sleep(Duration::from_millis(1));
    }
    let ready = rx.records().iter().find_map(|r| match r {
        RxSessionV2Record::Admission(a) => match a.classification {
            CaptureAdmissionKindV2::Ready {
                value,
                duplicate: false,
            } => Some(value),
            _ => None,
        },
        _ => None,
    });
    let Some(ready) = ready else {
        return Err(preserve_trace(
            recording,
            failed(rx, "matching Ready unavailable".into()),
        ));
    };
    let context = GuardedAuditContextV1 {
        run_id: crate::guarded_v2::nonce(),
        source,
        scope: TxScopeV2 {
            identity: cansim_physical::gateway_session_payload_v2::CaptureIdentityV2 {
                boot: ready.proposal.boot,
                capture_epoch: ready.capture_epoch,
                nonce: ready.proposal.nonce,
            },
            configuration: ready.configuration,
        },
    };
    let sink = match GuardedAuditRecordingV1::create_growing(
        destination.join("commands.audit"),
        context,
        REQUIRED_AUDIT_BYTES,
    ) {
        Ok(s) => s,
        Err(e) => {
            return Err(preserve_trace(
                recording,
                failed(rx, format!("required audit create: {e}")),
            ));
        }
    };
    let audit = match GuardedAuditWorkerV1::start(64, sink) {
        Ok(a) => a,
        Err(e) => return Err(preserve_trace(recording, failed(rx, e))),
    };
    // Consuming attachment/spawn APIs return no receipt on failure. Preserve
    // the original handshake prefix, without inventing a closed whole receipt.
    let prefix = rx.records().to_vec();
    let attached = if request.servo_preflight.is_some() {
        GuardedMotorSessionV2Owner::attach_growing_servo_demo(rx, audit)
    } else {
        GuardedMotorSessionV2Owner::attach_growing(rx, audit)
    };
    let owner = match attached {
        Ok(o) => o,
        Err(message) => {
            return Err(preserve_trace(
                recording,
                SetupFailure {
                    message,
                    records: prefix,
                    receipt: None,
                    recording: None,
                },
            ));
        }
    };
    let recording_handle = recording.as_ref().map(|r| r.handle());
    let started = if let Some(recording) = recording {
        BackgroundGuardedMotorSessionV2Owner::start_recorded(owner, 128, recording)
    } else {
        BackgroundGuardedMotorSessionV2Owner::start_monitor(owner, 128)
    };
    started
        .map(|worker| PreparedSession {
            worker,
            origin_device_us: ready.device_time_us,
        })
        .map_err(|message| SetupFailure {
            message,
            records: prefix,
            receipt: None,
            recording: recording_handle.and_then(|h| h.snapshot().ok()),
        })
}
impl NativeGuardedV2 {
    pub(crate) fn support_source(
        &self,
        id: &str,
    ) -> Result<crate::support_report::ReportSource, String> {
        use crate::support_report::{AttemptSummary, ErrorDetails, RecordingSummary, ReportSource};
        let rows = self.lock()?;
        let row = rows.get(id).ok_or("unknown guarded attempt")?;
        if !row.joined || !matches!(row.operation, "idle" | "setupFailed") {
            return Err(
                "support export requires a closed, non-busy attempt; it never closes the source"
                    .into(),
            );
        }
        // No original byte pages, selection refresh, transport call or filesystem
        // operation here. Return a bounded owned copy before the exporter does I/O.
        let view = row.handle.as_ref().map(|h| h.snapshot()).transpose();
        let status_unavailable = view.is_err();
        let view = view.ok().flatten();
        let receipt = row
            .setup_receipt
            .as_deref()
            .or_else(|| row.worker.as_ref().and_then(|w| w.receipt()));
        let recording = row.recording.as_ref().map(|r| r.snapshot()).transpose();
        let status_unavailable = status_unavailable || recording.is_err();
        let recording = recording
            .ok()
            .flatten()
            .or_else(|| row.failed_setup_recording.clone());
        let primary = row.error.as_deref().or_else(|| {
            view.as_ref().and_then(|v| {
                v.worker_failure
                    .as_deref()
                    .or(v.control.first_fault.as_deref())
            })
        });
        let storage = row
            .trace_finish_error
            .as_deref()
            .or_else(|| recording.as_ref().and_then(|r| r.first_failure.as_deref()))
            .or_else(|| {
                view.as_ref()
                    .and_then(|v| v.control.audit_failure.as_deref())
            });
        let errors = ErrorDetails::copy(primary, storage, row.command_uncertain.as_deref());
        let diagnostic = row.diagnostics.as_ref().map(|d| d.view());
        Ok(ReportSource {
            attempt: AttemptSummary {
                id: id.into(),
                phase: row.operation,
                source_state: receipt.map(|r| format!("{:?}", r.state)).or_else(|| {
                    view.as_ref()
                        .and_then(|v| v.control.source_state.map(|s| format!("{s:?}")))
                }),
                capture_stop_confirmed: receipt.map(|r| r.stop_confirmed),
                omitted_records: receipt.map(|r| r.omitted_records.to_string()),
                omitted_bytes: receipt.map(|r| r.omitted_bytes.to_string()),
                error_present: primary.is_some()
                    || storage.is_some()
                    || row.command_uncertain.is_some(),
                status_unavailable,
                audit_finished: row.audit_finished,
                audit_finish_attempted: row.audit_finish_attempted,
                recording: recording.map(|r| RecordingSummary {
                    submitted: r.submitted.to_string(),
                    acknowledged: r.acknowledged.to_string(),
                    finished: r.finished,
                    closed: r.closed,
                    admission_closed: row.trace_admission_closed,
                    finish_attempted: row.trace_finish_attempted,
                    failure_present: r.first_failure.is_some() || row.trace_finish_error.is_some(),
                    limit_reason: r.limit_reason.map(|r| format!("{r:?}")),
                }),
            },
            diagnostics: diagnostic.as_ref().map(|d| d.support_summary()),
            connection: row.diagnostics.as_ref().map(|d| d.connection_snapshot()),
            serial_path: diagnostic
                .filter(|d| d.status == "exported")
                .map(|_| row.destination.join("serial.diag")),
            errors,
        })
    }
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, BTreeMap<String, Attempt>>, String> {
        self.0
            .lock()
            .map_err(|_| "native guarded workspace poisoned".into())
    }
    fn start_observed(
        &self,
        leases: &GatewayLeases,
        settings: &RecordingStorageSettings,
        request: NativeGuardedRequest,
        opener: impl FnOnce(
            Option<cansim_esp32_serial::DiagnosticCapture>,
        ) -> Result<NativePort, String>,
        nonce: [u8; 16],
    ) -> Result<NativeGuardedSnapshot, String> {
        request.validate()?;
        let id;
        let destination = settings
            .effective_directory()
            .join(format!("guarded-v2-{}", hex_nonce()));
        {
            let mut rows = self.lock()?;
            if rows.len() == 8 || rows.values().any(|r| !r.joined) {
                return Err(
                    "join the existing source first; maximum eight retained attempts".into(),
                );
            }
            static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            let sequence = NEXT_ID
                .fetch_update(
                    std::sync::atomic::Ordering::Relaxed,
                    std::sync::atomic::Ordering::Relaxed,
                    |n| n.checked_add(1),
                )
                .map_err(|_| "guarded attempt ID space exhausted")?;
            id = format!("guarded-v2-{sequence}");
            rows.insert(
                id.clone(),
                Attempt {
                    servo_preflight: request.servo_preflight.clone(),
                    workspace_actions: None,
                    port: request.port.clone(),
                    configured_network: request.configured_network.clone(),
                    destination: destination.clone(),
                    operation: "starting",
                    worker: None,
                    handle: None,
                    setup_records: vec![],
                    setup_receipt: None,
                    joined: false,
                    audit_finished: false,
                    audit_finish_attempted: false,
                    recording: None,
                    failed_setup_recording: None,
                    trace_admission_closed: false,
                    trace_finish_attempted: false,
                    trace_finish_error: None,
                    selection: None,
                    command_waiting: false,
                    command_uncertain: None,
                    last_staging: None,
                    origin_device_us: None,
                    diagnostics: None,
                    error: None,
                },
            );
        }
        // The slot remains visibly Starting, but no workspace lock spans I/O.
        let mut diagnostics = None;
        let opened = setup(
            &leases.registry(),
            &destination,
            nonce,
            &request,
            settings.size_policy(),
            &mut diagnostics,
            opener,
        );
        // An error consumes/closes the source before this observational export.
        // Never hold the workspace lock during disk I/O or replace its error.
        if opened.is_err()
            && let Some(d) = &diagnostics
        {
            d.finish();
        }
        let mut rows = self.lock()?;
        let row = rows.get_mut(&id).ok_or("native attempt missing")?;
        row.diagnostics = diagnostics;
        match opened {
            Ok(PreparedSession {
                worker,
                origin_device_us,
            }) => {
                row.origin_device_us = Some(origin_device_us);
                row.handle = Some(worker.handle());
                row.recording = worker.recording_handle();
                row.worker = Some(worker);
                row.operation = "idle";
            }
            Err(f) => {
                row.error = Some(f.message);
                row.setup_records = f.records;
                row.setup_receipt = f.receipt;
                row.failed_setup_recording = f.recording;
                row.joined = true;
                row.operation = "setupFailed";
            }
        }
        row.snapshot(&id)
    }
    #[cfg(test)]
    fn start_with(
        &self,
        leases: &GatewayLeases,
        settings: &RecordingStorageSettings,
        request: NativeGuardedRequest,
        opener: impl FnOnce() -> Result<NativePort, String>,
        nonce: [u8; 16],
    ) -> Result<NativeGuardedSnapshot, String> {
        // Existing tests deliberately leave the raw observer disabled. New
        // observer composition tests supply the real raw seam to start_observed.
        assert!(!request.serial_diagnostics);
        self.start_observed(leases, settings, request, |_| opener(), nonce)
    }
    fn status(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        self.lock()?
            .get_mut(id)
            .ok_or("unknown guarded attempt")?
            .snapshot(id)
    }
    fn inspect_recording(
        &self,
        id: &str,
        offset: &str,
    ) -> Result<NativeSavedRecordingPage, String> {
        let path = {
            let rows = self.lock()?;
            let row = rows.get(id).ok_or("unknown guarded attempt")?;
            if !row.joined || !matches!(row.operation, "idle" | "setupFailed") {
                return Err(
                    "saved inspection requires closed resources and an idle attempt".into(),
                );
            }
            let writer = row
                .recording
                .as_ref()
                .map(|r| r.snapshot())
                .transpose()?
                .or_else(|| row.failed_setup_recording.clone())
                .ok_or("this attempt has no traffic recording")?;
            if !writer.finished && !writer.closed {
                return Err("traffic writer must be finished or closed before inspection".into());
            }
            row.destination.join("capture.csrs")
        };
        // Never hold source/registry locks across the verified prefix scan. This
        // immutable closed writer cannot resume, even after a failed finish.
        read_page(id, &path, offset)
    }
    fn list(&self) -> Result<Vec<NativeGuardedSnapshot>, String> {
        self.lock()?
            .iter_mut()
            .map(|(id, r)| r.snapshot(id))
            .collect()
    }
    fn release(&self, id: &str, archive_root: &Path) -> Result<Option<String>, String> {
        let (archive, original_operation) = {
            let mut rows = self.lock()?;
            let row = rows.get_mut(id).ok_or("unknown guarded attempt")?;
            if !row.releasable() {
                return Err("release requires joined, idle resources and completed writers without uncertain commands".into());
            }
            // Receipt debug contains all bounded raw record values and the exact
            // source state/fault; no synthetic Stop or successful receipt is made.
            let view = row.snapshot(id)?;
            let mut retained = Vec::new();
            let mut omitted = 0;
            if let Some(handle) = &row.handle {
                let mut cursor = None;
                loop {
                    let page = handle.page(cursor, 256)?;
                    omitted += page.omitted_before_page;
                    if page.records.is_empty() {
                        break;
                    }
                    retained.extend(page.records);
                    cursor = Some(page.next);
                }
            }
            let evidence = serde_json::json!({
                "schema": "cansim-guarded-release-v1", "attemptId": id,
                "snapshot": view, "retainedRecordsDebug": format!("{:#?}", retained),
                "retainedRecordsOmitted": omitted, "setupRecordsDebug": format!("{:#?}", row.setup_records),
                "setupReceiptDebug": format!("{:#?}", row.setup_receipt),
                "sourceReceiptDebug": format!("{:#?}", row.worker.as_ref().and_then(|w| w.receipt())),
                "recordingDebug": format!("{:#?}", row.failed_setup_recording),
            });
            let bytes = serde_json::to_vec_pretty(&evidence).map_err(|e| e.to_string())?;
            let operation = row.operation;
            row.operation = "archivingRelease";
            (Some(bytes), operation)
        };
        let saved = if let Some(bytes) = archive {
            let result = (|| -> Result<PathBuf, String> {
                std::fs::create_dir_all(archive_root).map_err(|e| e.to_string())?;
                let stem = format!("{}-{}", id, hex_nonce());
                let pending = archive_root.join(format!(".{stem}.pending"));
                let final_path = archive_root.join(format!("{stem}.json"));
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                let mut file = options.open(&pending).map_err(|e| e.to_string())?;
                file.write_all(&bytes)
                    .and_then(|()| file.sync_all())
                    .map_err(|e| e.to_string())?;
                if std::fs::read(&pending).map_err(|e| e.to_string())? != bytes {
                    return Err("archive read-back mismatch".into());
                }
                // Hard-link publication is atomic and cannot replace existing evidence.
                std::fs::hard_link(&pending, &final_path).map_err(|e| e.to_string())?;
                std::fs::remove_file(&pending).map_err(|e| e.to_string())?;
                std::fs::File::open(archive_root)
                    .and_then(|f| f.sync_all())
                    .map_err(|e| e.to_string())?;
                Ok(final_path)
            })();
            match result {
                Ok(path) => Some(path.to_string_lossy().into_owned()),
                Err(e) => {
                    if let Some(row) = self.lock()?.get_mut(id) {
                        row.operation = original_operation;
                    }
                    return Err(format!("release archive failed; attempt retained: {e}"));
                }
            }
        } else {
            None
        };
        let removed = self.lock()?.remove(id).ok_or("unknown guarded attempt")?;
        drop(removed);
        Ok(saved)
    }
    fn stop(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        if r.operation != "idle" || r.joined {
            return Err("capture is busy or joined".into());
        }
        r.handle.as_ref().ok_or("no source")?.request_capture_stop();
        r.snapshot(id)
    }
    fn stop_measurement(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        self.stop_measurement_with_wait(id, Duration::from_secs(2))
    }
    fn stop_measurement_with_wait(
        &self,
        id: &str,
        wait: Duration,
    ) -> Result<NativeGuardedSnapshot, String> {
        // Take the worker and mark this attempt busy atomically. Other windows
        // can still read snapshots, but cannot stage commands or join/finish it.
        let (mut worker, handle, diagnostics) = {
            let mut rows = self.lock()?;
            let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
            if r.operation != "idle" || r.joined || r.command_waiting {
                return Err("measurement is busy or already closed".into());
            }
            let handle = r.handle.clone().ok_or("no source")?;
            let worker = r.worker.take().ok_or("no guarded worker")?;
            r.operation = "stoppingMeasurement";
            // The worker's stop flag rejects queued and newly submitted work.
            // This is capture Stop, not a fabricated Disarm/actuator-stop receipt.
            handle.request_capture_stop();
            (worker, handle, r.diagnostics.clone())
        };
        let deadline = Instant::now() + wait;
        while Instant::now() < deadline {
            match handle.snapshot() {
                Ok(s) if s.closed => break,
                Err(_) => break,
                _ => std::thread::sleep(Duration::from_millis(2)),
            }
        }
        // A missing Stop reply does not prevent resource release. close retains
        // the actual failed/unconfirmed receipt, without a second UI Stop action.
        let close_error = worker.close().err();
        if let Some(d) = diagnostics {
            d.finish();
        }
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        r.joined = true;
        r.error = r.error.clone().or(close_error);
        // Keep this busy across file joins too, with no registry lock over I/O.
        r.audit_finish_attempted = true;
        let has_recording = r.recording.is_some();
        let finish_trace =
            r.recording.is_some() && !r.trace_admission_closed && !r.trace_finish_attempted;
        if finish_trace {
            r.trace_finish_attempted = true;
        }
        drop(rows);
        let audit = worker.finish_audit();
        let trace = if finish_trace {
            let result = worker.finish_recording();
            if result.is_err() {
                // Release the failed writer too, retaining an unfinalized prefix.
                // Do not retry finish or convert optional failure into Stop truth.
                let _ = worker.close_recording();
            }
            Some(result)
        } else if has_recording {
            Some(worker.close_recording())
        } else {
            None
        };
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        match audit {
            Ok(s) => r.audit_finished = s.finished,
            Err(e) => {
                r.error.get_or_insert(e);
            }
        }
        if let Some(Err(e)) = trace {
            r.trace_finish_error = Some(e);
        }
        r.worker = Some(worker);
        r.operation = "idle";
        r.snapshot(id)
    }
    fn take_worker(
        &self,
        id: &str,
        operation: &'static str,
        require_join: bool,
    ) -> Result<Worker, String> {
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        if r.operation != "idle"
            || r.joined != require_join
            || (operation == "finishingAudit" && r.audit_finish_attempted)
            || (operation == "finishingTrace"
                && (r.trace_finish_attempted || r.recording.is_none() || r.trace_admission_closed))
        {
            return Err("guarded lifecycle action refused: busy, wrong order or repeated".into());
        }
        let w = r.worker.take().ok_or("no guarded worker")?;
        if operation == "finishingAudit" {
            r.audit_finish_attempted = true;
        }
        if operation == "finishingTrace" {
            r.trace_finish_attempted = true;
        }
        r.operation = operation;
        Ok(w)
    }
    fn close(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        self.close_with_export(id, |d| d.finish())
    }
    fn close_with_export(
        &self,
        id: &str,
        export: impl FnOnce(&NativeDiagnostics),
    ) -> Result<NativeGuardedSnapshot, String> {
        let mut worker = self.take_worker(id, "joining", false)?;
        let result = worker.close(); // Resource release only: never hidden Stop/Disarm.
        let diagnostic = self.lock()?.get(id).and_then(|r| r.diagnostics.clone());
        if let Some(d) = diagnostic {
            export(&d);
        }
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        r.joined = true;
        r.operation = "idle";
        r.error = r.error.clone().or(result.err());
        r.worker = Some(worker);
        r.snapshot(id)
    }
    fn finish(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        let mut worker = self.take_worker(id, "finishingAudit", true)?;
        let result = worker.finish_audit();
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        r.operation = "idle";
        match result {
            Ok(s) => r.audit_finished = s.finished,
            Err(e) => {
                r.error.get_or_insert(e);
            }
        }
        r.worker = Some(worker);
        r.snapshot(id)
    }
    fn close_trace_admission(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        if r.joined || r.recording.is_none() || r.trace_admission_closed || r.operation != "idle" {
            return Err("no open optional trace admission".into());
        }
        r.handle
            .as_ref()
            .ok_or("no source")?
            .request_recording_close();
        r.trace_admission_closed = true;
        r.snapshot(id)
    }
    fn finish_trace(&self, id: &str) -> Result<NativeGuardedSnapshot, String> {
        let mut worker = self.take_worker(id, "finishingTrace", true)?;
        let result = worker.finish_recording();
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        r.operation = "idle";
        // Optional failure is a recorder diagnostic, never a required-audit or
        // source failure. Keep its own handle/snapshot even on finish error.
        if let Err(e) = result {
            r.trace_finish_error = Some(e);
        }
        r.worker = Some(worker);
        r.snapshot(id)
    }
    fn check_workspace_binding(&self, id: &str, token: &str) -> Result<(), String> {
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        let current = r.snapshot(id)?;
        if r.workspace_actions.is_some()
            || !current.can_arm
            || !current.commands.is_empty()
            || current.selection_token.as_deref() != Some(token)
        {
            return Err("workspace binding requires the exact healthy pre-Arm selection and an unbound attempt".into());
        }
        Ok(())
    }
    fn bind_workspace(
        &self,
        id: &str,
        token: &str,
        path: &Path,
    ) -> Result<NativeGuardedSnapshot, String> {
        self.check_workspace_binding(id, token)?;
        if !path.is_absolute() || path.as_os_str().len() > 4096 {
            return Err(
                "workspace requires an absolute local JSON path of at most4096 bytes".into(),
            );
        }
        // File I/O never holds the source/attempt lock. The map is copied once;
        // later file edits or a virtual run cannot retarget admitted actions.
        let definition = cansim_workspace_local::read_motor_workspace(path)?;
        self.install_workspace(
            id,
            token,
            GuardedWorkspaceActions::from_definition(&definition)
                .map_err(|error| error.to_string())?,
        )
    }
    fn bind_bench(
        &self,
        id: &str,
        token: &str,
        document: &str,
    ) -> Result<NativeGuardedSnapshot, String> {
        self.check_workspace_binding(id, token)?;
        let bench = cansim_workspace_local::parse_servo_workbench_json(document.as_bytes())?;
        let gateway = bench
            .spec()
            .gateway
            .as_ref()
            .ok_or("bench has no gateway")?;
        cansim_application::CanSetupProvider::validate_intent(
            &cansim_esp32_serial::Esp32GuardedSetupProvider,
            gateway,
        )
        .map_err(|e| e.to_string())?;
        {
            let rows = self.lock()?;
            let r = rows.get(id).ok_or("unknown guarded attempt")?;
            if r.port != gateway.endpoint()
                || r.configured_network.as_ref() != Some(&bench.spec().network)
            {
                return Err("bench gateway does not match this attempt".into());
            }
        }
        // Only the explicitly panel-driven physical definition is copied. The
        // separately named virtual rehearsal schedule never enters this owner.
        let binding = GuardedWorkspaceActions::from_definition(&bench.spec().workspace)
            .map_err(|e| e.to_string())?;
        self.install_workspace(id, token, binding)
    }
    fn install_workspace(
        &self,
        id: &str,
        token: &str,
        binding: GuardedWorkspaceActions,
    ) -> Result<NativeGuardedSnapshot, String> {
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        let current = r.snapshot(id)?;
        // Revalidate atomically after I/O. Do not obtain a fresh token to make
        // a stale binding pass, including if Arm won the race while reading.
        if r.workspace_actions.is_some()
            || !current.can_arm
            || !current.commands.is_empty()
            || current.selection_token.as_deref() != Some(token)
        {
            return Err(
                "workspace binding selection changed or attempt is no longer unbound/pre-Arm"
                    .into(),
            );
        }
        if let Some(preflight) = &r.servo_preflight {
            preflight.validate()?.validate_actions(&binding)?;
        }
        r.workspace_actions = Some(binding);
        r.snapshot(id)
    }
    fn command(
        &self,
        id: &str,
        token: &str,
        action: NativeAction,
    ) -> Result<NativeGuardedSnapshot, String> {
        let receive = {
            let mut rows = self.lock()?;
            let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
            if r.joined || r.operation != "idle" || r.command_waiting || token.len() > 64 {
                return Err("guarded source busy, closed or invalid selection".into());
            }
            let servo_policy = if r.servo_preflight.is_some() {
                Some(
                    r.handle
                        .as_ref()
                        .ok_or("no guarded servo source")?
                        .snapshot()?
                        .control
                        .target_policy,
                )
            } else {
                None
            };
            let action = action.resolve(r.workspace_actions.as_ref(), servo_policy)?;
            if r.command_uncertain.is_some()
                && matches!(
                    action,
                    GuardedMotorSessionV2Action::Arm | GuardedMotorSessionV2Action::Target(_)
                )
            {
                return Err("prior staging completion uncertain; no new Arm/target".into());
            }
            let (_, selection) = r
                .selection
                .as_ref()
                .filter(|(t, _)| t == token)
                .ok_or("stale or foreign displayed control selection")?;
            // Use exactly the displayed selection. Never fetch a fresh worker
            // token to make a stale UI intent pass. Worker revalidates again.
            let receive = r
                .handle
                .as_ref()
                .ok_or("no guarded source")?
                .submit(*selection, action)?;
            r.command_waiting = true;
            receive
        };
        // No native/session lock while awaiting the bounded staging receipt.
        let result = receive.recv_timeout(Duration::from_secs(2));
        let mut rows = self.lock()?;
        let r = rows.get_mut(id).ok_or("unknown guarded attempt")?;
        r.command_waiting = false;
        match result {
            Ok(Ok(GuardedMotorSessionV2ActionResult::IntentStaged { request_id })) => {
                r.last_staging = Some(NativeStaging {
                    outcome: "intentStaged",
                    request_id: Some(request_id.value().to_string()),
                })
            }
            Ok(Ok(GuardedMotorSessionV2ActionResult::PendingCanceled)) => {
                r.last_staging = Some(NativeStaging {
                    outcome: "pendingCanceled",
                    request_id: None,
                })
            }
            Ok(Err(e)) => return Err(e),
            Err(_) => {
                let e =
                    "staging completion unavailable; outcome uncertain, do not retry".to_owned();
                r.command_uncertain = Some(e.clone());
                return Err(e);
            }
        }
        r.snapshot(id)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConfiguredGuardedRequest {
    setup_revision: String,
    network: String,
    isolated_bench: bool,
    servo_disconnected: bool,
    #[serde(default)]
    servo_preflight: Option<NativeServoPreflight>,
    #[serde(default)]
    record_traffic: bool,
    #[serde(default)]
    serial_diagnostics: bool,
}
fn configured_request(
    setup: &crate::hardware_setup::NativeCanSetup,
    request: ConfiguredGuardedRequest,
) -> Result<NativeGuardedRequest, String> {
    // Resolve a revision-exact immutable copy, dropping the setup lock before
    // storage or serial I/O. Later edits cannot silently retarget this attempt.
    let binding = setup.resolve(&request.setup_revision, &request.network)?;
    if binding.provider_key() != cansim_esp32_serial::ESP32_GUARDED_SETUP_PROVIDER {
        return Err("no operational binding for this CAN provider".into());
    }
    let resolved = NativeGuardedRequest {
        rust_first_fault: None,
        port: binding.endpoint().into(),
        profile: "session-v2-guarded".into(),
        configured_network: Some(binding.network().into()),
        isolated_bench: request.isolated_bench,
        servo_disconnected: request.servo_disconnected,
        servo_preflight: request.servo_preflight,
        record_traffic: request.record_traffic,
        serial_diagnostics: request.serial_diagnostics,
    };
    resolved.validate()?;
    Ok(resolved)
}
#[tauri::command]
pub async fn start_configured_guarded_v2_monitor(
    app: tauri::AppHandle,
    request: ConfiguredGuardedRequest,
) -> Result<NativeGuardedSnapshot, String> {
    let resolved = configured_request(
        &app.state::<crate::hardware_setup::NativeCanSetup>(),
        request,
    )?;
    start_guarded_v2_monitor(app, resolved).await
}

#[tauri::command]
pub async fn start_guarded_v2_monitor(
    app: tauri::AppHandle,
    mut request: NativeGuardedRequest,
) -> Result<NativeGuardedSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        request.validate()?;
        request.rust_first_fault =
            native_first_fault_selection(std::env::var("CANSIM_RUST_FIRST_FAULT").ok().as_deref())?;
        request.validate()?;
        let settings = crate::recording_settings::resolve_for_start(&app)?;
        let port = request.port.clone();
        let fault_probe = request.rust_first_fault.clone();
        app.state::<NativeGuardedV2>().start_observed(
            &app.state::<crate::DesktopState>().gateway_leases,
            &settings,
            request,
            |capture| {
                cansim_esp32_serial::open_session_v2_guarded_explicit(&port).map(|p| {
                    observed_port(
                        match fault_probe {
                            Some(probe) => p.with_first_fault_diagnostics(probe),
                            None => p,
                        },
                        capture,
                    )
                })
            },
            nonce(),
        )
    })
    .await
    .map_err(|e| format!("native guarded setup unavailable: {e}"))?
}
fn native_first_fault_selection(
    value: Option<&str>,
) -> Result<Option<cansim_esp32_serial::FirstFaultCapture>, String> {
    match value {
        None | Some("0") => Ok(None),
        Some("1" | "2") => {
            let probe = cansim_esp32_serial::FirstFaultCapture::new(
                cansim_physical::GatewayRequestId::new(
                    u32::from_le_bytes(nonce()[..4].try_into().unwrap()) | 0x8000_0000,
                ),
            )?;
            Ok(Some(if value == Some("2") {
                probe.with_restart()
            } else {
                probe
            }))
        }
        _ => Err(
            "CANSIM_RUST_FIRST_FAULT must be unset,0,1(R4) or2(R5); firmware selection is explicit"
                .into(),
        ),
    }
}
#[tauri::command]
pub fn list_guarded_v2_monitors(
    state: tauri::State<'_, NativeGuardedV2>,
) -> Result<Vec<NativeGuardedSnapshot>, String> {
    state.list()
}
#[tauri::command]
pub async fn release_guarded_v2_monitor(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<Option<String>, String> {
    let root = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("guarded-release-archives");
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<NativeGuardedV2>().release(&attempt_id, &root)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub fn get_guarded_v2_monitor(
    state: tauri::State<'_, NativeGuardedV2>,
    attempt_id: String,
) -> Result<NativeGuardedSnapshot, String> {
    state.status(&attempt_id)
}
#[tauri::command]
pub fn stop_guarded_v2_capture(
    state: tauri::State<'_, NativeGuardedV2>,
    attempt_id: String,
) -> Result<NativeGuardedSnapshot, String> {
    state.stop(&attempt_id)
}
#[tauri::command]
pub async fn stop_guarded_v2_measurement(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeGuardedSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<NativeGuardedV2>().stop_measurement(&attempt_id)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn close_guarded_v2_monitor(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeGuardedSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<NativeGuardedV2>().close(&attempt_id))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn finish_guarded_v2_audit(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeGuardedSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<NativeGuardedV2>().finish(&attempt_id))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn bind_guarded_v2_workspace_actions(
    app: tauri::AppHandle,
    attempt_id: String,
    selection_token: String,
    path: String,
) -> Result<NativeGuardedSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<NativeGuardedV2>().bind_workspace(
            &attempt_id,
            &selection_token,
            Path::new(&path),
        )
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn bind_guarded_v2_servo_workbench(
    app: tauri::AppHandle,
    attempt_id: String,
    selection_token: String,
    document: String,
) -> Result<NativeGuardedSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<NativeGuardedV2>()
            .bind_bench(&attempt_id, &selection_token, &document)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn command_guarded_v2(
    app: tauri::AppHandle,
    attempt_id: String,
    selection_token: String,
    action: NativeAction,
) -> Result<NativeGuardedSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<NativeGuardedV2>()
            .command(&attempt_id, &selection_token, action)
    })
    .await
    .map_err(|e| format!("native staging worker unavailable; outcome uncertain: {e}"))?
}
#[tauri::command]
pub fn close_guarded_v2_trace_admission(
    state: tauri::State<'_, NativeGuardedV2>,
    attempt_id: String,
) -> Result<NativeGuardedSnapshot, String> {
    state.close_trace_admission(&attempt_id)
}
#[tauri::command]
pub async fn finish_guarded_v2_trace(
    app: tauri::AppHandle,
    attempt_id: String,
) -> Result<NativeGuardedSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<NativeGuardedV2>().finish_trace(&attempt_id)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn inspect_guarded_v2_recording(
    app: tauri::AppHandle,
    attempt_id: String,
    start_record: String,
) -> Result<NativeSavedRecordingPage, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<NativeGuardedV2>()
            .inspect_recording(&attempt_id, &start_record)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_esp32_serial::SessionV2GuardedSerial;
    use cansim_physical::{
        gateway_packet_v2::GatewayPacketV2Codec, gateway_session_payload_v2::SessionPayloadV2,
    };
    use std::{
        collections::VecDeque,
        io::{self, Read, Write},
        sync::{Arc, Mutex},
        time::Duration,
    };

    fn vector(text: &str, key: &str) -> Vec<u8> {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{key} ")))
            .unwrap()
            .as_bytes()
            .chunks_exact(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect()
    }
    #[derive(Default)]
    struct Peer {
        writes: Vec<SessionPayloadV2>,
        closed: bool,
        incoming: VecDeque<u8>,
        fail_read: bool,
        fault_queries: usize,
        fault_reply: Vec<u8>,
        silent: bool,
        allow_control: bool,
        repeat_control: bool,
        servo_targets: bool,
        cycle: u64,
        controls: Vec<cansim_physical::gateway_tx_payload_v2::TxControlV2>,
        audit: Option<PathBuf>,
        block: Option<(
            std::sync::mpsc::SyncSender<()>,
            std::sync::mpsc::Receiver<()>,
        )>,
    }
    struct Wire {
        peer: Arc<Mutex<Peer>>,
        queued: VecDeque<u8>,
        output: Vec<u8>,
    }
    impl Read for Wire {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            let block = self.peer.lock().unwrap().block.take();
            if let Some((entered, release)) = block {
                entered.send(()).unwrap();
                release.recv_timeout(Duration::from_secs(5)).unwrap();
            }
            {
                let mut p = self.peer.lock().unwrap();
                if p.fail_read {
                    return Err(io::ErrorKind::BrokenPipe.into());
                }
                if self.queued.is_empty() {
                    self.queued.extend(p.incoming.drain(..));
                }
            }
            let n = b.len().min(self.queued.len());
            for v in &mut b[..n] {
                *v = self.queued.pop_front().unwrap();
            }
            if n == 0 {
                Err(io::ErrorKind::TimedOut.into())
            } else {
                Ok(n)
            }
        }
    }
    impl Write for Wire {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.output.extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            let packet =
                GatewayPacketV2Codec::decode_framed(&std::mem::take(&mut self.output)).unwrap();
            if packet.packet_type()
                == cansim_physical::gateway_packet_v2::GatewayPacketV2Type::FaultQuery
            {
                let mut peer = self.peer.lock().unwrap();
                peer.fault_queries += 1;
                self.queued.extend(peer.fault_reply.iter().copied());
                return Ok(());
            }
            use cansim_physical::gateway_tx_payload_v2::{TxControlV2, TxRequestPayloadV2};
            let text = include_str!("../../../../hil/fixtures/gateway-guarded-runtime-v2.hex");
            if let Ok(request) = TxRequestPayloadV2::decode(&packet) {
                let mut peer = self.peer.lock().unwrap();
                assert!(
                    peer.allow_control,
                    "observation-only peer cannot receive controls"
                );
                let path = peer.audit.as_ref().unwrap();
                let total = open_guarded_audit_page(path, 0, 1).unwrap().total_entries;
                let audit = open_guarded_audit_page(path, total.saturating_sub(128), 128).unwrap();
                let bytes = GatewayPacketV2Codec::encode(&packet);
                assert!(audit.entries.iter().any(|e|matches!(e,GuardedAuditEntryV1::Intent{write:RxSessionV2Record::Write{bytes:b,..}} if *b==bytes)),"actual persisted intent required at actual transport dispatch");
                peer.controls.push(request.control);
                let reply = match request.control {
                    TxControlV2::Arm => vector(text, "mixed.1"),
                    TxControlV2::MoveTo { target_ticks, .. } => {
                        if peer.servo_targets {
                            assert!((400..=600).contains(&target_ticks));
                        } else {
                            assert_eq!(target_ticks, 725);
                        }
                        (2..6)
                            .flat_map(|i| vector(text, &format!("mixed.{i}")))
                            .collect()
                    }
                    TxControlV2::Disarm { .. } => vector(text, "mixed.6"),
                };
                if peer.repeat_control {
                    use cansim_physical::gateway_evidence_payload_v2::EvidencePayloadV2;
                    use cansim_physical::gateway_tx_payload_v2::{
                        TxResultBodyV2, TxResultPayloadV2,
                    };
                    if request.control == TxControlV2::Arm {
                        peer.cycle += 1;
                    }
                    let cycle = peer.cycle;
                    let offset = (cycle - 1) * 6;
                    // Actual C body templates, re-encoded for subsequent
                    // synthetic cycles. First cycle keeps its original golden.
                    let fresh = reply.split_inclusive(|b| *b == 0).flat_map(|frame| {
                        let p = GatewayPacketV2Codec::decode_framed(frame).unwrap();
                        let p = if let Ok(mut v) = TxResultPayloadV2::decode(&p) {
                            v.metadata.stream_sequence += offset;
                            v.metadata.device_time_us += offset * 100;
                            match &mut v.body {
                                TxResultBodyV2::Grant {
                                    grant_id,
                                    expires_at_us,
                                } => {
                                    grant_id[0] = cycle as u8;
                                    *expires_at_us += offset * 100;
                                }
                                TxResultBodyV2::Disarmed { grant_id } => grant_id[0] = cycle as u8,
                                TxResultBodyV2::Accepted { tx_id }
                                | TxResultBodyV2::Terminal { tx_id, .. } => *tx_id = cycle,
                                _ => (),
                            }
                            v.to_packet(packet.request_id()).unwrap()
                        } else {
                            let mut v = EvidencePayloadV2::decode(&p).unwrap();
                            v.metadata.stream_sequence += offset;
                            v.metadata.device_time_us += offset * 100;
                            v.to_packet().unwrap()
                        };
                        GatewayPacketV2Codec::encode(&p)
                    });
                    self.queued.extend(fresh);
                    return Ok(());
                }
                self.queued.extend(reply);
                return Ok(());
            }
            // This peer deliberately cannot answer Arm/target/Disarm. Any such
            // write makes the native observation-only composition test fail.
            let control = SessionPayloadV2::decode(&packet).expect("capture control only");
            {
                let mut peer = self.peer.lock().unwrap();
                if peer.silent {
                    peer.writes.push(control);
                    return Ok(());
                }
            }
            let reply = match control {
                SessionPayloadV2::Discover => vector(
                    include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
                    "read.0",
                ),
                SessionPayloadV2::Start(_) => vector(text, "mixed.0"),
                // Only one RX frame was emitted; the guarded-cycle Stop vector
                // follows TX results too and would contain the wrong horizon.
                SessionPayloadV2::Stop(_) if self.peer.lock().unwrap().allow_control => {
                    let bytes = vector(text, "mixed.7");
                    let peer = self.peer.lock().unwrap();
                    if peer.repeat_control {
                        let packet = GatewayPacketV2Codec::decode_framed(&bytes).unwrap();
                        let SessionPayloadV2::Stopped { identity, .. } =
                            SessionPayloadV2::decode(&packet).unwrap()
                        else {
                            panic!()
                        };
                        GatewayPacketV2Codec::encode(&SessionPayloadV2::Stopped {
                            identity,
                            next_sequence: peer.cycle * 6,
                            device_time_us: 170 + (peer.cycle - 1) * 600,
                            disposition: cansim_physical::gateway_session_payload_v2::TxDispositionV2::Terminal {
                                tx_id: peer.cycle,
                                outcome: cansim_physical::gateway_session_payload_v2::SessionTerminalV2::ControllerSuccess,
                            },
                        }.to_packet(packet.request_id()).unwrap())
                    } else {
                        bytes
                    }
                }
                SessionPayloadV2::Stop(_) => vector(
                    include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
                    "read.3",
                ),
                _ => panic!("unexpected native write"),
            };
            self.peer.lock().unwrap().writes.push(control);
            self.queued.extend(reply);
            Ok(())
        }
    }
    impl Drop for Wire {
        fn drop(&mut self) {
            self.peer.lock().unwrap().closed = true;
        }
    }
    fn request() -> NativeGuardedRequest {
        NativeGuardedRequest {
            rust_first_fault: None,
            port: "fake-endpoint".into(),
            configured_network: None,
            profile: "session-v2-guarded".into(),
            isolated_bench: true,
            servo_disconnected: true,
            servo_preflight: None,
            record_traffic: false,
            serial_diagnostics: false,
        }
    }
    fn servo_preflight() -> NativeServoPreflight {
        serde_json::from_value(serde_json::json!({
            "pwmGpio":25,"ecuImageSha256":"ab".repeat(32),
            "externalPowerVerified":true,"connectorPinoutVerified":true,
            "commonGroundVerified":true,"independentPowerOffVerified":true,
            "mechanicalClearanceVerified":true,"ecuServoConfigVerified":true
        }))
        .unwrap()
    }
    #[test]
    fn guarded_v2_servo_preflight_refuses_before_attempt_storage_or_open() {
        let (dir, settings) = fixture();
        for invalid in 0..4 {
            let state = NativeGuardedV2::default();
            let mut req = request();
            req.servo_preflight = Some(servo_preflight());
            req.servo_disconnected = false;
            match invalid {
                0 => req.servo_disconnected = true,
                1 => {
                    req.servo_preflight
                        .as_mut()
                        .unwrap()
                        .independent_power_off_verified = false
                }
                2 => req.servo_preflight.as_mut().unwrap().pwm_gpio = 21,
                _ => req
                    .servo_preflight
                    .as_mut()
                    .unwrap()
                    .ecu_image_sha256
                    .clear(),
            }
            assert!(
                state
                    .start_with(
                        &GatewayLeases::default(),
                        &settings,
                        req,
                        || panic!("invalid preflight must not open"),
                        [0x11; 16]
                    )
                    .is_err()
            );
            assert!(state.lock().unwrap().is_empty());
        }
        assert!(!settings.effective_directory().exists());
        let mut missing = serde_json::to_value(servo_preflight()).unwrap();
        missing
            .as_object_mut()
            .unwrap()
            .remove("commonGroundVerified");
        assert!(serde_json::from_value::<NativeServoPreflight>(missing).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn declared_input_cannot_alias_neutral_or_escape_frozen_bounds() {
        let definition = cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
            "../../../../examples/motor-workspace/rich-servo.workspace.json"
        ))
        .unwrap();
        let map = GuardedWorkspaceActions::from_definition(&definition).unwrap();
        let preflight = servo_preflight().validate().unwrap();
        preflight.validate_actions(&map).unwrap();
        let mut wide: serde_json::Value = serde_json::from_slice(include_bytes!(
            "../../../../examples/motor-workspace/rich-servo.workspace.json"
        ))
        .unwrap();
        wide["panel"]["widgets"][0]["maximum"] = 1000.into();
        let wide =
            cansim_workspace_local::parse_motor_workspace_json(&serde_json::to_vec(&wide).unwrap())
                .unwrap();
        let wide_map = GuardedWorkspaceActions::from_definition(&wide).unwrap();
        assert!(
            preflight.validate_actions(&wide_map).is_err(),
            "a valid virtual input must not widen powered authority"
        );
        let action = NativeAction::WorkspaceInput {
            input_id: "target".into(),
            value: 550,
        };
        assert!(action.resolve(None, None).is_err());
        assert!(
            action
                .resolve(
                    Some(&map),
                    Some(GuardedMotorTargetPolicyV2::ServoNeutralRequired)
                )
                .is_err()
        );
        assert_eq!(
            action
                .resolve(
                    Some(&map),
                    Some(GuardedMotorTargetPolicyV2::ServoReducedRange)
                )
                .unwrap(),
            GuardedMotorSessionV2Action::Target(550)
        );
        for value in [399, 552, 601] {
            assert!(
                NativeAction::WorkspaceInput {
                    input_id: "target".into(),
                    value
                }
                .resolve(Some(&map), None)
                .is_err()
            );
        }
    }

    #[test]
    fn guarded_v2_servo_neutral_is_canonical_not_numeric_or_named_alias() {
        assert!(
            serde_json::from_str::<NativeAction>(r#"{"kind":"neutral","targetTicks":600}"#)
                .is_err(),
            "canonical neutral accepts no caller target fields"
        );
        let definition = MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
            panel: None,
            cyclic_command: None,
            version: 1,
            profile: "motor-target-v1".into(),
            mode: "virtual".into(),
            name: "Neutral aliases".into(),
            status_period_ms: 100,
            actions: vec![
                MotorWorkspaceAction {
                    id: "neutral".into(),
                    target_ticks: 500,
                },
                MotorWorkspaceAction {
                    id: "other".into(),
                    target_ticks: 500,
                },
            ],
        })
        .unwrap();
        let map = GuardedWorkspaceActions::from_definition(&definition).unwrap();
        let required = Some(GuardedMotorTargetPolicyV2::ServoNeutralRequired);
        assert!(
            NativeAction::WorkspaceTarget {
                action_id: "neutral".into()
            }
            .resolve(Some(&map), required)
            .is_err()
        );
        assert!(
            NativeAction::Target { target_ticks: 500 }
                .resolve(None, required)
                .is_err()
        );
        assert!(NativeAction::Neutral {}.resolve(None, None).is_err());
        assert_eq!(
            NativeAction::Neutral {}
                .resolve(Some(&map), required)
                .unwrap(),
            GuardedMotorSessionV2Action::Target(500)
        );
    }

    #[test]
    fn guarded_v2_servo_neutral_and_named_targets_share_one_restricted_audited_owner() {
        servo_workspace_cycle(false, false);
    }

    #[test]
    fn guarded_v2_defined_panel_uses_the_same_restricted_owner_and_retains_staged_intent() {
        servo_workspace_cycle(true, false);
    }

    fn generated_panel(directory: &Path) -> PathBuf {
        generated_workspace(directory, "servo")
    }

    fn generated_workspace(directory: &Path, example: &str) -> PathBuf {
        let path = directory.join(format!("{example}-panel.json"));
        let examples =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/motor-workspace");
        let result = std::process::Command::new(crate::PYTHON)
            .arg(examples.join("generate.py"))
            .arg("--workspace")
            .arg(examples.join(example))
            .arg("--output")
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        path
    }

    #[test]
    fn guarded_v2_servo_workbench_binds_exact_endpoint_then_uses_the_same_neutral_cycle() {
        servo_workspace_cycle(true, true);
    }

    fn servo_workspace_cycle(defined_panel: bool, bench_document: bool) {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer {
            allow_control: true,
            repeat_control: true,
            servo_targets: true,
            ..Peer::default()
        }));
        let mut req = request();
        req.servo_disconnected = false;
        req.servo_preflight = Some(servo_preflight());
        if bench_document {
            req.configured_network = Some("Motor CAN".into());
        }
        let live = state
            .start_with(
                &leases,
                &settings,
                req,
                || {
                    let destination = state
                        .lock()
                        .unwrap()
                        .values()
                        .next()
                        .unwrap()
                        .destination
                        .clone();
                    let saved: serde_json::Value = serde_json::from_slice(
                        &std::fs::read(destination.join("servo-preflight.json")).unwrap(),
                    )
                    .unwrap();
                    assert_eq!(saved["kind"], "operatorDeclarationNotHardwareProof");
                    assert_eq!(
                        saved["preflight"],
                        serde_json::to_value(servo_preflight()).unwrap()
                    );
                    Ok(open(peer.clone()))
                },
                [0x11; 16],
            )
            .unwrap();
        peer.lock().unwrap().audit = Some(Path::new(&live.destination).join("commands.audit"));
        let token = live.selection_token.as_deref().unwrap();
        let unsafe_path = dir.join("unsafe-actions.json");
        std::fs::write(
            &unsafe_path,
            include_bytes!("../../../../examples/motor-workspace/bench.workspace.json"),
        )
        .unwrap();
        assert!(
            state
                .bind_workspace(&live.attempt_id, token, &unsafe_path)
                .is_err()
        );
        let safe_path = dir.join("servo-actions.json");
        let generated = std::process::Command::new(crate::PYTHON)
            .arg(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../../examples/motor-workspace/define_servo.py"),
            )
            .arg("--output")
            .arg(&safe_path)
            .output()
            .expect("explicit generation check requires Python 3");
        assert!(
            generated.status.success(),
            "{}",
            String::from_utf8_lossy(&generated.stderr)
        );
        let safe_path = if defined_panel {
            generated_panel(&dir)
        } else {
            safe_path
        };
        let bound = if bench_document {
            let mut document: serde_json::Value = serde_json::from_str(include_str!(
                "../../../../examples/servo-workbench/servo.bench.json"
            ))
            .unwrap();
            document["gateway"] = serde_json::json!({"provider":"esp32-guarded-v2","endpoint":"wrong-endpoint","channel":0,"nominal_bitrate_bps":500000});
            assert!(
                state
                    .bind_bench(&live.attempt_id, token, &document.to_string())
                    .is_err()
            );
            document["gateway"]["endpoint"] = "fake-endpoint".into();
            state
                .lock()
                .unwrap()
                .get_mut(&live.attempt_id)
                .unwrap()
                .configured_network = None;
            assert!(
                state
                    .bind_bench(&live.attempt_id, token, &document.to_string())
                    .is_err()
            );
            state
                .lock()
                .unwrap()
                .get_mut(&live.attempt_id)
                .unwrap()
                .configured_network = Some("Motor CAN".into());
            for (field, bad) in [
                ("provider", serde_json::json!("other")),
                ("channel", serde_json::json!(1)),
                ("nominal_bitrate_bps", serde_json::json!(250000)),
            ] {
                let original = document["gateway"][field].clone();
                document["gateway"][field] = bad;
                assert!(
                    state
                        .bind_bench(&live.attempt_id, token, &document.to_string())
                        .is_err()
                );
                document["gateway"][field] = original;
            }

            document["workspace"]["actions"][0]["target_ticks"] = 399.into();
            assert!(
                state
                    .bind_bench(&live.attempt_id, token, &document.to_string())
                    .is_err()
            );
            document["workspace"]["actions"][0]["target_ticks"] = 400.into();
            assert!(
                state
                    .bind_bench(&live.attempt_id, "stale", &document.to_string())
                    .is_err()
            );
            let bound = state
                .bind_bench(&live.attempt_id, token, &document.to_string())
                .unwrap();
            assert!(
                state
                    .bind_bench(&live.attempt_id, token, &document.to_string())
                    .is_err()
            );
            assert!(
                peer.lock().unwrap().controls.is_empty(),
                "binding sends no control"
            );
            bound
        } else {
            state
                .bind_workspace(&live.attempt_id, token, &safe_path)
                .unwrap()
        };
        let ready_binding =
            serde_json::to_value(bound.workspace_actions.as_ref().unwrap()).unwrap();
        // Subsequent edits are not executable input, nor a new binding.
        if defined_panel {
            std::fs::write(&safe_path, b"not JSON any more").unwrap();
            assert!(
                state
                    .bind_workspace(&live.attempt_id, token, &safe_path)
                    .is_err()
            );
        }
        let (high, low) = if defined_panel {
            ("high", "low")
        } else {
            ("direction_1", "direction_2")
        };
        let mut neutral_binding = None;
        for (index, action) in [
            NativeAction::Neutral {},
            NativeAction::WorkspaceTarget {
                action_id: high.into(),
            },
            NativeAction::WorkspaceTarget {
                action_id: low.into(),
            },
        ]
        .into_iter()
        .enumerate()
        {
            let ready = wait_view(&state, &live.attempt_id, |s| s.can_arm);
            if index == 0 {
                let servo = ready.servo_demo.as_ref().unwrap();
                assert!(servo.neutral_required);
                assert_eq!(
                    serde_json::to_value(servo).unwrap(),
                    serde_json::from_str::<serde_json::Value>(include_str!(
                        "../../tests/fixtures/guarded-servo-demo.json"
                    ))
                    .unwrap()
                );
            }
            state
                .command(
                    &live.attempt_id,
                    ready.selection_token.as_deref().unwrap(),
                    NativeAction::Arm,
                )
                .unwrap();
            let armed = wait_view(&state, &live.attempt_id, |s| s.can_target);
            let grant = armed.selection_token.as_deref().unwrap();
            if index == 0 {
                assert!(
                    state
                        .command(
                            &live.attempt_id,
                            grant,
                            NativeAction::WorkspaceTarget {
                                action_id: high.into()
                            }
                        )
                        .is_err()
                );
            }
            assert!(
                state
                    .command(
                        &live.attempt_id,
                        grant,
                        NativeAction::Target { target_ticks: 500 }
                    )
                    .is_err()
            );
            state.command(&live.attempt_id, grant, action).unwrap();
            assert!(
                state
                    .command(&live.attempt_id, grant, NativeAction::Neutral {})
                    .is_err(),
                "one use/stale selection"
            );
            let terminal = wait_view(&state, &live.attempt_id, |s| {
                s.commands
                    .last()
                    .is_some_and(|c| c.phase == "terminalObserved")
            });
            assert!(!terminal.servo_demo.as_ref().unwrap().neutral_required);
            if defined_panel && index == 0 {
                let mut projection = serde_json::to_value(&terminal.workspace_actions).unwrap();
                projection["panelEvidence"]["requested"]["preparedAtUs"] = serde_json::json!("0");
                neutral_binding = Some(projection);
            }
            state
                .command(
                    &live.attempt_id,
                    terminal.selection_token.as_deref().unwrap(),
                    NativeAction::Disarm,
                )
                .unwrap();
        }
        wait_view(&state, &live.attempt_id, |s| s.can_arm);
        let controls = peer.lock().unwrap().controls.clone();
        let targets: Vec<_> = controls
            .iter()
            .filter_map(|c| match c {
                cansim_physical::gateway_tx_payload_v2::TxControlV2::MoveTo {
                    target_ticks,
                    ..
                } => Some(*target_ticks),
                _ => None,
            })
            .collect();
        assert_eq!(targets, vec![500, 600, 400]);
        assert_eq!(controls.len(), 9);
        if defined_panel {
            let mut after = serde_json::to_value(
                state
                    .status(&live.attempt_id)
                    .unwrap()
                    .workspace_actions
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(after["panel"]["widgets"][2]["value"], 400);
            assert!(
                after["panel"]["widgets"][4]["value"].is_null(),
                "arbitrary C traffic cannot fabricate motor status"
            );
            after["panelEvidence"]["requested"]["preparedAtUs"] = serde_json::json!("0");
            assert_eq!(
                serde_json::json!({"ready":ready_binding,"neutral":neutral_binding.unwrap(),"after":after}),
                serde_json::from_str::<serde_json::Value>(include_str!(
                    "../../tests/fixtures/guarded-defined-panel.json"
                ))
                .unwrap()
            );
        }
        state.stop(&live.attempt_id).unwrap();
        wait_view(&state, &live.attempt_id, |s| !s.connected);
        state.close(&live.attempt_id).unwrap();
        state.finish(&live.attempt_id).unwrap();
        let audit =
            open_guarded_audit_page(Path::new(&live.destination).join("commands.audit"), 0, 128)
                .unwrap();
        assert_eq!(audit.recovery, GuardedAuditRecoveryV1::Finalized);
        assert_eq!(
            peer.lock()
                .unwrap()
                .writes
                .iter()
                .filter(|s| matches!(s, SessionPayloadV2::Start(_)))
                .count(),
            1
        );
        let _ = std::fs::remove_dir_all(dir);
    }
    fn fixture() -> (std::path::PathBuf, RecordingStorageSettings) {
        let dir = std::env::temp_dir().join(format!("cansim-native-v2-{}", hex_nonce()));
        let settings = RecordingStorageSettings::resolve(&dir, None).unwrap();
        (dir, settings)
    }
    // Only short fixture traces; production inspection always pages at128.
    fn open_trace(path: impl AsRef<Path>) -> RxSessionV2Archive {
        let p = open_growing_rx_session_v2_page(path, 0, 256).unwrap();
        assert!(p.verified_records <= 256);
        RxSessionV2Archive {
            source: p.source,
            records: p.records,
            summary: p.summary,
            recovery: match p.recovery {
                SegmentedPrefixRecovery::Finalized => RxSessionV2ArchiveRecovery::Finalized,
                SegmentedPrefixRecovery::Incomplete => RxSessionV2ArchiveRecovery::Incomplete,
                SegmentedPrefixRecovery::Damaged => RxSessionV2ArchiveRecovery::Damaged,
            },
        }
    }
    fn trace_bytes(path: &Path) -> BTreeMap<String, Vec<u8>> {
        std::fs::read_dir(path)
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                (
                    e.file_name().to_string_lossy().to_string(),
                    std::fs::read(e.path()).unwrap(),
                )
            })
            .collect()
    }
    fn open(peer: Arc<Mutex<Peer>>) -> NativePort {
        open_observed(peer, None)
    }
    fn open_observed(
        peer: Arc<Mutex<Peer>>,
        capture: Option<cansim_esp32_serial::DiagnosticCapture>,
    ) -> NativePort {
        observed_port(
            SessionV2GuardedSerial::new(Wire {
                peer,
                queued: VecDeque::new(),
                output: vec![],
            }),
            capture,
        )
    }
    #[test]
    fn guarded_v2_release_closed_attempts_preserves_evidence_and_ids() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (_dir, settings) = fixture();
        let mut ids = Vec::new();
        for n in 0..8 {
            let s = if n == 1 {
                let peer = Arc::new(Mutex::new(Peer {
                    fail_read: true,
                    ..Peer::default()
                }));
                state
                    .start_with(&leases, &settings, request(), || Ok(open(peer)), [0x11; 16])
                    .unwrap()
            } else {
                state
                    .start_with(
                        &leases,
                        &settings,
                        request(),
                        || Err("synthetic open failure".into()),
                        [0x11; 16],
                    )
                    .unwrap()
            };
            assert!(s.joined && s.error.is_some());
            ids.push(s.attempt_id);
        }
        assert!(
            state
                .start_with(
                    &leases,
                    &settings,
                    request(),
                    || Err("must not open".into()),
                    [1; 16]
                )
                .is_err()
        );
        let original_handshake = state.lock().unwrap()[&ids[1]]
            .setup_receipt
            .clone()
            .unwrap();
        {
            let mut rows = state.lock().unwrap();
            let receipt = rows
                .get_mut(&ids[1])
                .unwrap()
                .setup_receipt
                .as_mut()
                .unwrap();
            let write = receipt
                .records
                .iter_mut()
                .find_map(|r| match r {
                    RxSessionV2Record::Write { outcome, .. } => Some(outcome),
                    _ => None,
                })
                .unwrap();
            *write = cansim_physical::session_v2_recording::RxSessionV2WriteOutcome::Uncertain(
                "lost write".into(),
            );
        }
        assert!(state.release(&ids[1], &_dir.join("release")).is_err());
        state
            .lock()
            .unwrap()
            .get_mut(&ids[1])
            .unwrap()
            .setup_receipt = Some(original_handshake.clone());
        let archive = state
            .release(&ids[0], &_dir.join("release"))
            .unwrap()
            .unwrap();
        let evidence = std::fs::read_to_string(archive).unwrap();
        assert!(evidence.contains("synthetic open failure"));
        assert!(evidence.contains(&ids[0]));
        let archived_handshake = state
            .release(&ids[1], &_dir.join("release"))
            .unwrap()
            .unwrap();
        let saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(archived_handshake).unwrap()).unwrap();
        assert_eq!(
            saved["setupReceiptDebug"],
            format!("{:#?}", Some(original_handshake))
        );
        assert!(state.status(&ids[1]).is_err());
        assert!(state.status(&ids[0]).is_err());
        let ninth = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Err("synthetic failure".into()),
                [1; 16],
            )
            .unwrap();
        assert!(!ids.contains(&ninth.attempt_id));
        assert!(state.release(&ids[0], &_dir.join("release")).is_err());
        let mut rows = state.lock().unwrap();
        let row = rows.get_mut(&ids[2]).unwrap();
        row.joined = false;
        drop(rows);
        assert!(state.release(&ids[2], &_dir.join("release")).is_err());
        let mut rows = state.lock().unwrap();
        let row = rows.get_mut(&ids[2]).unwrap();
        row.joined = true;
        row.operation = "joining";
        drop(rows);
        assert!(state.release(&ids[2], &_dir.join("release")).is_err());
        let mut rows = state.lock().unwrap();
        let row = rows.get_mut(&ids[2]).unwrap();
        row.operation = "setupFailed";
        row.command_uncertain = Some("unknown".into());
        drop(rows);
        assert!(state.release(&ids[2], &_dir.join("release")).is_err());
    }

    #[test]
    fn guarded_v2_connection_receipt_preserves_failed_open_without_fictitious_drop() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (_dir, settings) = fixture();
        let mut req = request();
        req.serial_diagnostics = true;
        let failed = state
            .start_observed(
                &leases,
                &settings,
                req,
                |_| Err("original opener failure".into()),
                [0x11; 16],
            )
            .unwrap();
        assert!(failed.error.unwrap().contains("original opener failure"));
        let bytes = std::fs::read(Path::new(&failed.destination).join("connection.diag")).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["events"][0]["kind"], "openerEnter");
        assert_eq!(v["events"][1]["outcome"], "error");
        assert_eq!(v["events"].as_array().unwrap().len(), 2);
        assert_eq!(v["process"]["pid"], std::process::id());
        assert!(!v["process"]["instanceToken"].as_str().unwrap().is_empty());
        assert!(v["build"]["sourceRevision"].is_string());
        assert!(leases.claim("failed open released").is_ok());
    }

    #[test]
    fn guarded_v2_support_report_composes_real_failed_receipt_without_private_default_or_retry() {
        use crate::support_report::{ReportOptions, write_report};
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let mut req = request();
        req.serial_diagnostics = true;
        let failed = state
            .start_observed(
                &leases,
                &settings,
                req,
                |_| Err("original failure /private/user SECRET".into()),
                [1; 16],
            )
            .unwrap();
        let before = serde_json::to_value(state.status(&failed.attempt_id).unwrap()).unwrap();
        let source = state.support_source(&failed.attempt_id).unwrap();
        let export = crate::support_report::export_owned(
            &state,
            &failed.attempt_id,
            &dir.join("reports"),
            ReportOptions::default(),
        )
        .unwrap();
        let output = PathBuf::from(&export.path);
        let mut contract = serde_json::to_value(&export).unwrap();
        contract["path"] = serde_json::json!("<private-report>/support.json");
        contract["attemptId"] = serde_json::json!("guarded-v2-1");
        assert_eq!(
            contract,
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../tests/fixtures/support-report-export.json"
            ))
            .unwrap()
        );
        let text = std::fs::read_to_string(output).unwrap();
        assert!(
            !text.contains("SECRET")
                && !text.contains("/private/user")
                && !text.contains("fake-endpoint")
        );
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["attempt"]["phase"], "setupFailed");
        assert_eq!(v["attempt"]["errorPresent"], true);
        assert_eq!(v["connectionLifecycle"]["events"][1]["outcome"], "error");
        assert_eq!(v["diagnosticStatus"]["status"], "exported");
        write_report(
            &source,
            &dir.join("details.json"),
            ReportOptions {
                include_serial_log: true,
                include_error_details: true,
            },
        )
        .unwrap();
        assert!(
            std::fs::read_to_string(dir.join("details.json"))
                .unwrap()
                .contains("SECRET")
        );
        let details: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("details.json")).unwrap()).unwrap();
        assert_eq!(
            details["serialLog"]["text"],
            std::fs::read_to_string(Path::new(&failed.destination).join("serial.diag")).unwrap()
        );
        assert_eq!(
            serde_json::to_value(state.status(&failed.attempt_id).unwrap()).unwrap(),
            before
        );
        assert!(leases.claim("export cannot acquire hardware").is_ok());
        assert!(state.support_source("../../arbitrary-path").is_err());
        assert!(
            crate::support_report::export_owned(
                &state,
                "unknown",
                &dir.join("no-export"),
                Default::default()
            )
            .is_err()
        );
        assert!(!dir.join("no-export").exists());
        state
            .lock()
            .unwrap()
            .get_mut(&failed.attempt_id)
            .unwrap()
            .operation = "finishingAudit";
        assert!(state.support_source(&failed.attempt_id).is_err());
    }
    #[test]
    fn guarded_v2_support_report_refuses_live_and_does_not_stop_or_control_closed_source() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let live = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        assert!(live.connected);
        assert!(state.support_source(&live.attempt_id).is_err());
        assert!(
            crate::support_report::export_owned(
                &state,
                &live.attempt_id,
                &dir.join("not-closed"),
                Default::default()
            )
            .is_err()
        );
        assert!(!dir.join("not-closed").exists());
        let closed = state.close(&live.attempt_id).unwrap();
        let writes = peer.lock().unwrap().writes.len();
        let source = state.support_source(&closed.attempt_id).unwrap();
        crate::support_report::write_report(&source, &dir.join("support.json"), Default::default())
            .unwrap();
        assert_eq!(peer.lock().unwrap().writes.len(), writes);
        assert!(peer.lock().unwrap().controls.is_empty());
        assert_eq!(
            state
                .status(&closed.attempt_id)
                .unwrap()
                .capture_stop_confirmed,
            closed.capture_stop_confirmed
        );
        assert!(!state.status(&closed.attempt_id).unwrap().can_arm);
    }

    #[test]
    fn guarded_v2_connection_receipt_tracks_real_source_close_before_export() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (_dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let mut req = request();
        req.serial_diagnostics = true;
        let live = state
            .start_observed(
                &leases,
                &settings,
                req,
                |c| Ok(open_observed(peer.clone(), c)),
                [0x11; 16],
            )
            .unwrap();
        let path = Path::new(&live.destination).join("connection.diag");
        assert_eq!(
            std::fs::metadata(&path).unwrap().len(),
            0,
            "no disk work from open/read/write"
        );
        let closed = state.close(&live.attempt_id).unwrap();
        assert!(peer.lock().unwrap().closed);
        assert!(closed.error.is_none() && !closed.can_arm && !closed.connected);
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            v["events"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| e["kind"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "openerEnter",
                "openerReturned",
                "portDropEnter",
                "portDropReturned"
            ]
        );
        assert_eq!(v["portDropReturnObserved"], true);
        assert_eq!(
            peer.lock().unwrap().writes.len(),
            2,
            "observer close sends no Stop or control"
        );
        assert!(leases.claim("diagnostic close released").is_ok());
    }

    #[test]
    fn guarded_v2_silent_peer_preserves_original_idle_io_without_opening_control() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer {
            silent: true,
            ..Peer::default()
        }));
        let mut req = request();
        req.serial_diagnostics = true;
        req.record_traffic = true;
        let failed = state
            .start_observed(
                &leases,
                &settings,
                req,
                |c| Ok(open_observed(peer.clone(), c)),
                [0x11; 16],
            )
            .unwrap();
        assert!(failed.joined && failed.error.as_ref().unwrap().contains("reply deadline"));
        assert!(!failed.armed && !failed.can_arm && failed.commands.is_empty());
        assert!(failed.capture_origin_device_us.is_none());
        assert!(
            !Path::new(&failed.destination)
                .join("commands.audit")
                .exists()
        );
        assert_eq!(failed.serial_diagnostics.unwrap().status, "exported");
        let text =
            std::fs::read_to_string(Path::new(&failed.destination).join("serial.diag")).unwrap();
        assert_eq!(
            text.lines().filter(|l| l.contains("write ok:16 ")).count(),
            3
        );
        assert_eq!(
            text.lines().filter(|l| l.contains("flush ok:0 -")).count(),
            3
        );
        assert!(text.contains("read error:TimedOut:None -"));
        assert!(!text.contains("truncation=Some"));
        let recording = open_trace(Path::new(&failed.destination).join("capture.csrs"));
        assert_eq!(recording.records.len(), 3);
        assert!(recording.summary.is_none());
        assert_eq!(recording.recovery, RxSessionV2ArchiveRecovery::Incomplete);
        assert!(peer.lock().unwrap().closed);
        assert_eq!(
            peer.lock().unwrap().writes,
            vec![SessionPayloadV2::Discover; 3]
        );
        assert!(leases.claim("diagnostic setup released").is_ok());
        assert!(dir.exists());
    }

    #[test]
    fn guarded_v2_diagnostic_export_cannot_hold_workspace_or_change_source_result() {
        let state = Arc::new(NativeGuardedV2::default());
        let leases = GatewayLeases::default();
        let (_dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let mut req = request();
        req.serial_diagnostics = true;
        let live = state
            .start_observed(
                &leases,
                &settings,
                req,
                |c| Ok(open_observed(peer.clone(), c)),
                [0x11; 16],
            )
            .unwrap();
        assert_eq!(
            live.serial_diagnostics.as_ref().unwrap().status,
            "collecting"
        );
        let (entered_tx, entered_rx) = std::sync::mpsc::sync_channel(0);
        let (release_tx, release_rx) = std::sync::mpsc::sync_channel(0);
        let cloned = state.clone();
        let id = live.attempt_id.clone();
        let join = std::thread::spawn(move || {
            cloned
                .close_with_export(&id, |d| {
                    d.finish_with(|_, _| {
                        entered_tx.send(()).unwrap();
                        release_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                        Err(io::Error::from(io::ErrorKind::StorageFull))
                    })
                })
                .unwrap()
        });
        entered_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(
            peer.lock().unwrap().closed,
            "port must close before diagnostic disk work"
        );
        assert!(
            leases
                .claim("diagnostic export does not own serial")
                .is_ok()
        );
        let pending = state.status(&live.attempt_id).unwrap();
        assert_eq!(pending.serial_diagnostics.unwrap().status, "exporting");
        assert!(!pending.connected && !pending.can_arm);
        release_tx.send(()).unwrap();
        let closed = join.join().unwrap();
        assert!(
            closed.joined && closed.error.is_none(),
            "optional diagnostic failure cannot replace source result"
        );
        assert_eq!(closed.serial_diagnostics.unwrap().status, "exportFailed");
        assert_eq!(
            peer.lock().unwrap().writes.len(),
            2,
            "resource close/export sends no Stop/control"
        );
    }

    #[test]
    fn guarded_v2_preflight_and_shared_lease_refuse_before_opener() {
        let state = NativeGuardedV2::default();
        let leases = crate::gateway_lease::GatewayLeases::default();
        let (dir, settings) = fixture();
        let mut bad = request();
        bad.profile = "legacy-h2".into();
        assert!(
            state
                .start_with(
                    &leases,
                    &settings,
                    bad,
                    || panic!("must not open"),
                    [0x11; 16]
                )
                .is_err()
        );
        assert!(!dir.exists());
        let lease = leases.claim("legacy H2").unwrap();
        assert!(
            state
                .start_with(
                    &leases,
                    &settings,
                    request(),
                    || panic!("occupied"),
                    [0x11; 16]
                )
                .is_ok()
        );
        let rows = state.list().unwrap();
        assert!(rows[0].error.is_some());
        assert!(!rows[0].connected);
        drop(lease);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_configured_request_cannot_open_an_fd_binding() {
        let setup = crate::hardware_setup::NativeCanSetup::default();
        setup
            .save(
                "0",
                serde_json::from_value(serde_json::json!({
                    "network":"C5 FD","providerKey":"esp32-c5-wire3-rx","endpoint":"never-open",
                    "channel":0,"nominalBitrateBps":500000,"dataBitrateBps":2000000
                }))
                .unwrap(),
            )
            .unwrap();
        let request = ConfiguredGuardedRequest {
            setup_revision: "1".into(),
            network: "C5 FD".into(),
            isolated_bench: true,
            servo_disconnected: true,
            servo_preflight: None,
            record_traffic: false,
            serial_diagnostics: false,
        };
        assert!(configured_request(&setup, request).is_err());
    }

    #[test]
    fn guarded_v2_configured_binding_resolves_before_open_and_attempt_keeps_its_intent() {
        use crate::hardware_setup::{NativeCanSetup, SetupBinding};
        let setup = NativeCanSetup::default();
        let row = SetupBinding {
            network: "Bench CAN".into(),
            provider_key: cansim_esp32_serial::ESP32_GUARDED_SETUP_PROVIDER.into(),
            endpoint: "fake-endpoint".into(),
            channel: 0,
            nominal_bitrate_bps: 500_000,
            data_bitrate_bps: None,
        };
        let saved = setup.save("0", row.clone()).unwrap();
        let request = |revision: &str, network: &str| ConfiguredGuardedRequest {
            setup_revision: revision.into(),
            network: network.into(),
            isolated_bench: true,
            servo_disconnected: true,
            servo_preflight: None,
            record_traffic: false,
            serial_diagnostics: false,
        };
        assert!(configured_request(&setup, request("0", "Bench CAN")).is_err());
        let mut unconfirmed = request(&saved.revision, "Bench CAN");
        unconfirmed.isolated_bench = false;
        assert!(configured_request(&setup, unconfirmed).is_err());
        assert!(
            serde_json::from_value::<ConfiguredGuardedRequest>(serde_json::json!({
                "setupRevision": saved.revision, "network": "Bench CAN", "isolatedBench": true,
                "servoDisconnected": true, "port": "caller-override"
            }))
            .is_err(),
            "configured Connect cannot override the owned endpoint"
        );
        assert!(configured_request(&setup, request(&saved.revision, "missing")).is_err());
        let mut powered = request(&saved.revision, "Bench CAN");
        powered.servo_disconnected = false;
        powered.servo_preflight = Some(servo_preflight());
        let resolved_servo = configured_request(&setup, powered).unwrap();
        assert_eq!(resolved_servo.port, "fake-endpoint");
        assert_eq!(
            serde_json::to_value(resolved_servo.servo_preflight).unwrap(),
            serde_json::to_value(servo_preflight()).unwrap()
        );
        let native = configured_request(
            &setup,
            serde_json::from_str(include_str!(
                "../../tests/fixtures/can-configured-connect.json"
            ))
            .unwrap(),
        )
        .unwrap();
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let live = state
            .start_observed(
                &leases,
                &settings,
                native,
                |capture| Ok(open_observed(peer.clone(), capture)),
                [0x11; 16],
            )
            .unwrap();
        assert_eq!(live.configured_network.as_deref(), Some("Bench CAN"));
        assert_eq!(live.port, "fake-endpoint");
        setup
            .save(
                &saved.revision,
                SetupBinding {
                    endpoint: "replacement-endpoint".into(),
                    ..row
                },
            )
            .unwrap();
        assert_eq!(
            state.status(&live.attempt_id).unwrap().port,
            "fake-endpoint",
            "setup editing never retargets a running owner"
        );
        assert!(configured_request(&setup, request(&saved.revision, "Bench CAN")).is_err());
        assert_eq!(
            peer.lock().unwrap().writes.len(),
            2,
            "setup calls have no source I/O"
        );
        state.close(&live.attempt_id).unwrap();
        state.finish(&live.attempt_id).unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_diagnostics_wait_for_resource_join_not_capture_stop() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (_dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let mut req = request();
        req.serial_diagnostics = true;
        let live = state
            .start_observed(
                &leases,
                &settings,
                req,
                |c| Ok(open_observed(peer.clone(), c)),
                [0x11; 16],
            )
            .unwrap();
        peer.lock().unwrap().incoming.extend(vector(
            include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
            "read.2",
        ));
        wait_view(&state, &live.attempt_id, |s| !s.observations.is_empty());
        state.stop(&live.attempt_id).unwrap();
        let stopped = wait_view(&state, &live.attempt_id, |s| !s.connected);
        assert_eq!(stopped.serial_diagnostics.unwrap().status, "collecting");
        let path = Path::new(&live.destination).join("serial.diag");
        assert_eq!(std::fs::metadata(&path).unwrap().len(), 0);
        let closed = state.close(&live.attempt_id).unwrap();
        assert!(closed.error.is_none() && closed.capture_stop_confirmed == Some(true));
        assert_eq!(closed.serial_diagnostics.unwrap().status, "exported");
        let text = std::fs::read_to_string(path).unwrap();
        assert!(
            text.contains("read ok:")
                && text.contains("write ok:")
                && text.contains("flush ok:0 -")
        );
        assert!(peer.lock().unwrap().closed);
    }

    #[test]
    fn guarded_v2_diagnostic_storage_preflight_fails_before_opener() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (root, settings) = fixture();
        std::fs::write(&root, b"occupied storage root").unwrap();
        let mut req = request();
        req.serial_diagnostics = true;
        let failed = state
            .start_observed(
                &leases,
                &settings,
                req,
                |_| panic!("storage failure cannot open serial"),
                [0x11; 16],
            )
            .unwrap();
        assert!(failed.joined && failed.error.is_some() && failed.serial_diagnostics.is_none());
        let original_error = failed.error.clone();
        assert!(
            state
                .release(&failed.attempt_id, &root.join("release"))
                .is_err()
        );
        let retained = state.status(&failed.attempt_id).unwrap();
        assert_eq!(retained.error, original_error);
        assert_eq!(retained.source_state, failed.source_state);
        assert_eq!(retained.observations.len(), failed.observations.len());
        assert_eq!(std::fs::read(&root).unwrap(), b"occupied storage root");
        assert!(leases.claim("preflight did not reserve serial").is_ok());
    }
    #[test]
    fn guarded_v2_real_transport_owner_and_audit_lifecycle_without_tx() {
        let state = NativeGuardedV2::default();
        let leases = crate::gateway_lease::GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let first = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        assert!(first.connected);
        assert!(
            state
                .release(&first.attempt_id, &dir.join("release"))
                .is_err()
        );
        assert!(!first.armed);
        assert_eq!(first.source_state.as_deref(), Some("Capturing"));
        assert!(leases.claim("H1 recording").is_err());
        assert!(
            state
                .start_with(
                    &leases,
                    &settings,
                    request(),
                    || panic!("second opener"),
                    [0x11; 16]
                )
                .is_err()
        );
        assert!(state.close("foreign").is_err());
        for _ in 0..3 {
            assert!(state.status(&first.attempt_id).unwrap().connected);
        }
        assert_eq!(
            peer.lock().unwrap().writes.len(),
            2,
            "passive reads cannot write/poll serial"
        );
        peer.lock().unwrap().incoming.extend(vector(
            include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
            "read.2",
        ));
        let mut observed = None;
        for _ in 0..1000 {
            let value = state.status(&first.attempt_id).unwrap();
            if !value.observations.is_empty() {
                observed = Some(value);
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let mut value =
            serde_json::to_value(observed.expect("native background admits C-produced CAN"))
                .unwrap();
        value["attemptId"] = serde_json::json!("guarded-v2-1");
        value["destination"] = serde_json::json!("/test-owned/guarded-v2-attempt");
        value["selectionToken"] = serde_json::json!("fixture-selection-not-live");
        // Normalize only random process-local values. Status, original record
        // identity, payload and device-time fields come from the producer.
        assert_eq!(
            value,
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../tests/fixtures/guarded-v2-native.json"
            ))
            .unwrap()
        );
        assert!(state.finish(&first.attempt_id).is_err());
        state.stop(&first.attempt_id).unwrap();
        for _ in 0..1000 {
            if !state.status(&first.attempt_id).unwrap().connected {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(leases.claim("still awaiting explicit join").is_err());
        let closed = state.close(&first.attempt_id).unwrap();
        assert!(closed.joined && !closed.connected);
        assert!(
            state
                .release(&first.attempt_id, &dir.join("release"))
                .is_err(),
            "joined audit is still unfinished"
        );
        assert_eq!(closed.capture_stop_confirmed, Some(true));
        assert!(
            closed.error.is_none(),
            "clean source Stop must not be confused with resource-only closure: {:?}",
            closed.error
        );
        assert!(peer.lock().unwrap().closed);
        assert!(leases.claim("released after join").is_ok());
        assert!(state.close(&first.attempt_id).is_err());
        let finished = state.finish(&first.attempt_id).unwrap();
        assert!(finished.audit_finished);
        let reopened = open_guarded_audit_page(
            std::path::Path::new(&finished.destination).join("commands.audit"),
            0,
            128,
        )
        .unwrap();
        assert!(
            !reopened
                .entries
                .iter()
                .any(|e| matches!(e, GuardedAuditEntryV1::Intent { .. })),
            "no intent or implicit Disarm"
        );
        assert_eq!(peer.lock().unwrap().writes.len(), 3);
        let audit_path = std::path::Path::new(&finished.destination).join("commands.audit");
        let audit_bytes = std::fs::read(&audit_path).unwrap();
        let receipt = state.lock().unwrap()[&first.attempt_id]
            .worker
            .as_ref()
            .unwrap()
            .receipt()
            .unwrap()
            .clone();
        let retained = state.lock().unwrap()[&first.attempt_id]
            .handle
            .as_ref()
            .unwrap()
            .page(None, 256)
            .unwrap()
            .records;
        assert!(!retained.is_empty());
        let archive = state
            .release(&first.attempt_id, &dir.join("release"))
            .unwrap()
            .unwrap();
        let saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(archive).unwrap()).unwrap();
        assert_eq!(
            saved["sourceReceiptDebug"],
            format!("{:#?}", Some(&receipt))
        );
        assert_eq!(saved["retainedRecordsDebug"], format!("{:#?}", retained));
        assert_eq!(std::fs::read(&audit_path).unwrap(), audit_bytes);
        assert!(state.status(&first.attempt_id).is_err());
        assert_eq!(peer.lock().unwrap().writes.len(), 3);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_storage_failure_and_source_fault_retain_honest_state() {
        let state = NativeGuardedV2::default();
        let leases = crate::gateway_lease::GatewayLeases::default();
        let (dir, settings) = fixture();
        std::fs::write(&dir, b"not a directory").unwrap();
        let failed = state
            .start_with(
                &leases,
                &settings,
                request(),
                || panic!("storage must precede open"),
                [0x11; 16],
            )
            .unwrap();
        assert!(failed.joined && failed.error.is_some() && !failed.connected);
        assert!(!failed.audit_finished);
        assert!(state.finish(&failed.attempt_id).is_err());
        std::fs::remove_file(&dir).unwrap();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let live = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        peer.lock().unwrap().fail_read = true;
        for _ in 0..1000 {
            if !state.status(&live.attempt_id).unwrap().connected {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let fault = state.status(&live.attempt_id).unwrap();
        assert!(!fault.connected && fault.error.is_some() && !fault.joined);
        assert!(!fault.disarm_confirmed && !fault.armed);
        assert!(leases.claim("source failed but not joined").is_err());
        assert!(
            state.close(&failed.attempt_id).is_err(),
            "old failed attempt cannot join replacement"
        );
        state.close(&live.attempt_id).unwrap();
        assert!(leases.claim("source joined").is_ok());
        assert_eq!(
            peer.lock().unwrap().writes.len(),
            2,
            "fault/close cannot issue hidden Stop or Disarm"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_failed_handshake_retains_complete_receipt_not_just_prefix() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer {
            fail_read: true,
            ..Peer::default()
        }));
        let result = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        assert_eq!(result.receipt_kind, "closedSourceReceipt");
        assert_eq!(result.source_state.as_deref(), Some("Failed"));
        assert_eq!(result.capture_stop_confirmed, Some(false));
        assert_eq!(result.source_omitted_records.as_deref(), Some("0"));
        assert_eq!(result.source_omitted_bytes.as_deref(), Some("0"));
        let rows = state.lock().unwrap();
        let receipt = rows[&result.attempt_id].setup_receipt.as_ref().unwrap();
        assert!(!receipt.records.is_empty() && receipt.first_fault.is_some());
        let original_receipt = receipt.clone();
        assert!(peer.lock().unwrap().closed);
        assert!(leases.claim("failed setup source released").is_ok());
        drop(rows);
        let archive = state
            .release(&result.attempt_id, &dir.join("release"))
            .unwrap()
            .unwrap();
        let evidence = std::fs::read_to_string(archive).unwrap();
        assert!(evidence.contains(&format!("{:?}", original_receipt.state)));
        assert!(evidence.contains(original_receipt.first_fault.as_ref().unwrap()));
        assert!(evidence.contains("setupReceiptDebug"));
        assert!(state.status(&result.attempt_id).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_optional_trace_is_precreated_and_finished_only_after_join() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let mut req = request();
        req.record_traffic = true;
        let live = state
            .start_with(
                &leases,
                &settings,
                req,
                || {
                    let attempt = std::fs::read_dir(&dir)
                        .unwrap()
                        .next()
                        .unwrap()
                        .unwrap()
                        .path();
                    assert!(
                        attempt.join("capture.csrs").is_dir(),
                        "trace preflight precedes serial open"
                    );
                    Ok(open(peer.clone()))
                },
                [0x11; 16],
            )
            .unwrap();
        assert!(live.recording.is_some());
        assert!(state.inspect_recording("foreign", "0").is_err());
        assert!(state.inspect_recording(&live.attempt_id, "0").is_err());
        assert!(state.finish_trace(&live.attempt_id).is_err());
        peer.lock().unwrap().incoming.extend(vector(
            include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
            "read.2",
        ));
        for _ in 0..1000 {
            if !state
                .status(&live.attempt_id)
                .unwrap()
                .observations
                .is_empty()
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        state.stop(&live.attempt_id).unwrap();
        for _ in 0..1000 {
            if !state.status(&live.attempt_id).unwrap().connected {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let closed = state.close(&live.attempt_id).unwrap();
        assert_eq!(closed.capture_stop_confirmed, Some(true));
        // Joining the source does not join the independent storage writer.
        assert!(state.inspect_recording(&live.attempt_id, "0").is_err());
        state.finish(&live.attempt_id).unwrap();
        assert!(
            state
                .release(&live.attempt_id, &dir.join("release"))
                .is_err(),
            "traffic writer remains unfinished"
        );
        let finished = state.finish_trace(&live.attempt_id).unwrap();
        assert!(finished.recording.unwrap().finished);
        let recorded = open_trace(std::path::Path::new(&live.destination).join("capture.csrs"));
        let rows = state.lock().unwrap();
        let receipt = rows[&live.attempt_id]
            .worker
            .as_ref()
            .unwrap()
            .receipt()
            .unwrap();
        assert!(
            receipt.records.is_empty(),
            "growing closure does not clone history"
        );
        assert_eq!(recorded.summary, Some(receipt.summary()));
        drop(rows);
        saved_page_contract(&recorded.records);
        let path = Path::new(&live.destination).join("capture.csrs");
        let bytes = trace_bytes(&path);
        let writes = peer.lock().unwrap().writes.len();
        let saved = state.inspect_recording(&live.attempt_id, "0").unwrap();
        let saved = serde_json::to_value(saved).unwrap();
        assert_eq!(saved["recovery"], "Finalized");
        assert_eq!(saved["summary"]["stopConfirmed"], true);
        assert!(
            saved["records"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["frame"]["identifier"] == "0x101")
        );
        assert_eq!(trace_bytes(&path), bytes, "inspection is read-only");
        assert_eq!(
            peer.lock().unwrap().writes.len(),
            writes,
            "inspection cannot use transport"
        );
        let beyond =
            serde_json::to_value(state.inspect_recording(&live.attempt_id, "8193").unwrap())
                .unwrap();
        assert_eq!(beyond["records"].as_array().unwrap().len(), 0);
        assert_eq!(beyond["nextRecord"], serde_json::Value::Null);
        for offset in ["-1", "00", " 0", "184467440737095516160"] {
            assert!(state.inspect_recording(&live.attempt_id, offset).is_err());
        }
        state
            .lock()
            .unwrap()
            .get_mut(&live.attempt_id)
            .unwrap()
            .operation = "finishingAudit";
        assert!(state.inspect_recording(&live.attempt_id, "0").is_err());
        state
            .lock()
            .unwrap()
            .get_mut(&live.attempt_id)
            .unwrap()
            .operation = "idle";
        state
            .lock()
            .unwrap()
            .get_mut(&live.attempt_id)
            .unwrap()
            .recording = None;
        assert!(state.inspect_recording(&live.attempt_id, "0").is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_native_consumes_saved_policy_rotates_and_reports_total_budget_without_source_stop()
     {
        // Actual preference save/read -> native start -> writer -> owned inspector.
        // Empty delimiters are raw journal growth, not simulated CAN frames.
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, defaults) = fixture();
        let preference = dir.with_extension("preferences");
        let sizes = serde_json::from_value(
            serde_json::json!({"maxTraceMiB":"1","maxRunMiB":"3","atTraceLimit":"continueLinked"}),
        )
        .unwrap();
        crate::recording_settings::save_preferences(&dir, &preference, None, sizes, |a, b| {
            std::fs::rename(a, b)
        })
        .unwrap();
        let settings = crate::recording_settings::load_policy(&dir, &preference).unwrap();
        assert_ne!(settings.size_policy(), defaults.size_policy());
        let peer = Arc::new(Mutex::new(Peer::default()));
        let mut req = request();
        req.record_traffic = true;
        let live = state
            .start_with(
                &leases,
                &settings,
                req,
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        // Save a different policy after Connect; it cannot enlarge this writer.
        let changed = serde_json::from_value(
            serde_json::json!({"maxTraceMiB":"64","maxRunMiB":"1024","atTraceLimit":"stop"}),
        )
        .unwrap();
        crate::recording_settings::save_preferences(&dir, &preference, None, changed, |a, b| {
            std::fs::rename(a, b)
        })
        .unwrap();
        for _ in 0..1100 {
            let before = state
                .status(&live.attempt_id)
                .unwrap()
                .total_records
                .parse::<u64>()
                .unwrap();
            peer.lock().unwrap().incoming.extend(vec![0; 4096]);
            wait_view(&state, &live.attempt_id, |s| {
                s.total_records.parse::<u64>().unwrap() >= before + 16
            });
            let saved = state.status(&live.attempt_id).unwrap().recording.unwrap();
            assert!(
                saved.failure.is_none(),
                "unexpected queue/I/O failure: {saved:?}"
            );
            if saved.limit_reason.is_some() {
                break;
            }
            // Pace this correctness fixture to storage rather than claiming load.
            wait_view(&state, &live.attempt_id, |s| {
                s.recording
                    .as_ref()
                    .is_some_and(|r| r.acknowledged == s.total_records || r.limit_reason.is_some())
            });
        }
        let limited = wait_view(&state, &live.attempt_id, |s| {
            s.recording
                .as_ref()
                .is_some_and(|r| r.limit_reason.as_deref() == Some("TotalRunBudget"))
        });
        assert!(limited.connected && limited.can_arm && limited.error.is_none());
        assert!(limited.total_records.parse::<u64>().unwrap() > 8192);
        let path = Path::new(&live.destination).join("capture.csrs");
        assert!(
            std::fs::read_dir(&path).unwrap().count() >= 3,
            "multiple linked segments plus pending marker"
        );
        let closed = state.close(&live.attempt_id).unwrap();
        assert_eq!(closed.capture_stop_confirmed, Some(false));
        assert!(state.finish(&live.attempt_id).unwrap().audit_finished);
        let finished = state.finish_trace(&live.attempt_id).unwrap();
        assert!(!finished.recording.unwrap().finished);
        let page = serde_json::to_value(state.inspect_recording(&live.attempt_id, "8200").unwrap())
            .unwrap();
        assert_eq!(page["recovery"], "Incomplete");
        assert!(page["summary"].is_null());
        assert!(!page["records"].as_array().unwrap().is_empty());
        assert!(peer.lock().unwrap().controls.is_empty());
        let report = state.support_source(&live.attempt_id).unwrap();
        assert_eq!(
            report.attempt.recording.unwrap().limit_reason.as_deref(),
            Some("TotalRunBudget")
        );
        let _ = std::fs::remove_dir_all(dir);
        let _ = std::fs::remove_file(preference);
    }

    #[test]
    fn guarded_v2_trace_size_limit_is_not_source_or_audit_failure() {
        use cansim_physical::recording_size::{RecordingSizePolicy, TraceLimitBehavior};
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let settings = settings.with_size_policy(
            RecordingSizePolicy::new(1024, 100000, TraceLimitBehavior::StopRecording).unwrap(),
        );
        let peer = Arc::new(Mutex::new(Peer::default()));
        let mut req = request();
        req.record_traffic = true;
        let live = state
            .start_with(
                &leases,
                &settings,
                req,
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        let limited = wait_view(&state, &live.attempt_id, |s| {
            s.recording
                .as_ref()
                .is_some_and(|r| r.limit_reason.is_some())
        });
        assert!(limited.connected && limited.can_arm && limited.error.is_none());
        assert!(limited.recording.as_ref().unwrap().failure.is_none());
        assert_eq!(
            serde_json::to_value(limited).unwrap()["recording"]["limitReason"],
            "TraceSizeLimit"
        );
        state.close(&live.attempt_id).unwrap();
        state.finish(&live.attempt_id).unwrap();
        let finished = state.finish_trace(&live.attempt_id).unwrap();
        assert!(finished.audit_finished && !finished.recording.unwrap().finished);
        assert!(peer.lock().unwrap().controls.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_unrecorded_monitor_outlives_old_caps_without_inventing_saved_history() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let live = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        let initial = live.total_records.parse::<u64>().unwrap();
        // Synthetic empty delimiters grow raw reads without inventing CAN
        // sequence advancement. There is deliberately no optional trace sink.
        for batch in 0..520 {
            peer.lock().unwrap().incoming.extend(vec![0; 4096]);
            wait_view(&state, &live.attempt_id, |s| {
                assert!(
                    s.connected && s.error.is_none(),
                    "history limit stopped monitor: {s:?}"
                );
                s.total_records.parse::<u64>().unwrap() >= initial + (batch + 1) * 16
            });
        }
        peer.lock().unwrap().incoming.extend(vector(
            include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
            "read.2",
        ));
        let observed = wait_view(&state, &live.attempt_id, |s| !s.observations.is_empty());
        assert!(observed.can_arm && observed.recording.is_none());
        assert!(observed.display_omitted.parse::<u64>().unwrap() > 8192);
        assert!(!Path::new(&live.destination).join("capture.csrs").exists());
        state.stop(&live.attempt_id).unwrap();
        wait_view(&state, &live.attempt_id, |s| !s.connected);
        let closed = state.close(&live.attempt_id).unwrap();
        assert_eq!(closed.capture_stop_confirmed, Some(true));
        assert_eq!(closed.source_omitted_records.as_deref(), Some("0"));
        assert_eq!(closed.source_omitted_bytes.as_deref(), Some("0"));
        assert!(state.finish(&live.attempt_id).unwrap().audit_finished);
        assert!(state.inspect_recording(&live.attempt_id, "0").is_err());
        let rows = state.lock().unwrap();
        let receipt = rows[&live.attempt_id]
            .worker
            .as_ref()
            .unwrap()
            .receipt()
            .unwrap();
        assert_eq!(receipt.frames, 1);
        assert!(receipt.records.is_empty() && receipt.first_fault.is_none());
        assert!(peer.lock().unwrap().controls.is_empty());
        drop(rows);
        let _ = std::fs::remove_dir_all(dir);
    }

    fn saved_page_contract(original: &[RxSessionV2Record]) {
        use cansim_core::{CanCapturePoint, CanFrame, CanIdentifier};
        use cansim_physical::HostReceiptTimeUs;
        use cansim_physical::gateway_evidence_payload_v2::EvidenceBodyV2;
        let original = original.iter().find(|r| frame(r, 0).is_some()).unwrap();
        let (dir, _) = fixture();
        std::fs::create_dir_all(&dir).unwrap();
        let source = RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        };
        let mut contract = serde_json::Map::new();
        for (name, count, offset) in [
            ("empty", 0, "0"),
            ("small", 3, "0"),
            ("lastPage", 130, "128"),
        ] {
            let path = dir.join(name);
            let mut writer = RxSessionV2Recording::create(&path, source).unwrap();
            let mut records = Vec::new();
            for i in 0..count {
                let mut record = original.clone();
                if let RxSessionV2Record::Admission(a) = &mut record {
                    a.received_at = HostReceiptTimeUs::new(9_007_199_254_740_993 + i);
                    if let CaptureAdmissionKindV2::Evidence { value, .. } = &mut a.classification {
                        // C-produced scope template, real Rust packet producer,
                        // synthetic valid codec plus extended-ID near miss.
                        value.metadata.stream_sequence = i;
                        value.metadata.device_time_us = 100 + i * 100_000;
                        value.body = EvidenceBodyV2::Frame {
                            capture_point: CanCapturePoint::AdapterBusCapture,
                            frame: CanFrame::classic_data(
                                if i == 1 {
                                    CanIdentifier::extended(0x101).unwrap()
                                } else {
                                    CanIdentifier::standard(0x101).unwrap()
                                },
                                &[10, 0, 0xd5, 2, 3, 0, 100, 0],
                            )
                            .unwrap(),
                        };
                        a.packet = value.to_packet().unwrap();
                    }
                }
                writer.append(&record).unwrap();
                records.push(record);
            }
            // Finishing storage must not rewrite a faulted source as clean.
            writer
                .finish(&RxSessionV2Receipt {
                    state: RxSessionV2State::Failed,
                    stop_confirmed: false,
                    frames: count,
                    records,
                    first_fault: Some("synthetic terminal source fault".into()),
                    omitted_records: 3,
                    omitted_bytes: 7,
                })
                .unwrap();
            let value =
                serde_json::to_value(read_page("saved-fixture", &path, offset).unwrap()).unwrap();
            assert_eq!(value["recovery"], "Finalized");
            assert_eq!(value["summary"]["stopConfirmed"], false);
            if count == 3 {
                assert_eq!(
                    value["motorSamples"].as_array().unwrap().len(),
                    2,
                    "extended numeric ID is raw evidence, not motor status"
                );
            }
            if count == 130 {
                let first =
                    serde_json::to_value(read_page("saved-fixture", &path, "0").unwrap()).unwrap();
                assert_eq!(first["records"].as_array().unwrap().len(), 128);
                assert_eq!(first["nextRecord"], "128");
                assert_eq!(value["records"].as_array().unwrap().len(), 2);
                assert_eq!(value["motorSamples"][0]["rawSequence"], "128");
                assert_eq!(value["records"][0]["hostTimeUs"], "9007199254741121");
                assert_eq!(value["nextRecord"], serde_json::Value::Null);
                // Corrupt only the terminal entry, outside the requested page.
                // Full-prefix integrity still changes recovery for page zero.
                let len = std::fs::metadata(&path).unwrap().len();
                std::fs::OpenOptions::new()
                    .write(true)
                    .open(&path)
                    .unwrap()
                    .set_len(len - 1)
                    .unwrap();
                let damaged =
                    serde_json::to_value(read_page("saved-fixture", &path, "0").unwrap()).unwrap();
                assert_eq!(damaged["recovery"], "Damaged");
                assert_eq!(damaged["summary"], serde_json::Value::Null);
                assert_eq!(damaged["records"].as_array().unwrap().len(), 128);
            }
            contract.insert(name.into(), value);
        }
        let path = dir.join("incomplete");
        {
            let mut writer = RxSessionV2Recording::create(&path, source).unwrap();
            writer.append(original).unwrap();
        }
        let prefix = serde_json::to_value(read_page("saved-fixture", &path, "0").unwrap()).unwrap();
        assert_eq!(prefix["recovery"], "Incomplete");
        assert_eq!(prefix["summary"], serde_json::Value::Null);
        let contract = serde_json::Value::Object(contract);
        if std::env::var_os("CANSIM_PRINT_SAVED_FIXTURE").is_some() {
            println!("SAVED_FIXTURE={contract}");
        } else {
            assert_eq!(
                contract,
                serde_json::from_str::<serde_json::Value>(include_str!(
                    "../../tests/fixtures/guarded-v2-saved-pages.json"
                ))
                .unwrap()
            );
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    fn wait_view(
        state: &NativeGuardedV2,
        id: &str,
        ready: impl Fn(&NativeGuardedSnapshot) -> bool,
    ) -> NativeGuardedSnapshot {
        for _ in 0..2000 {
            let s = state.status(id).unwrap();
            if ready(&s) {
                return s;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!(
            "test owner did not reach expected state: {:?}",
            state.status(id).unwrap()
        );
    }
    #[test]
    fn measurement_stop_joins_and_finishes_independent_files_without_control_or_retry() {
        for fail_read in [false, true] {
            let state = NativeGuardedV2::default();
            let leases = GatewayLeases::default();
            let (dir, settings) = fixture();
            let peer = Arc::new(Mutex::new(Peer::default()));
            let mut req = request();
            req.record_traffic = true;
            req.serial_diagnostics = true;
            let live = state
                .start_observed(
                    &leases,
                    &settings,
                    req,
                    |c| Ok(open_observed(peer.clone(), c)),
                    [0x11; 16],
                )
                .unwrap();
            peer.lock().unwrap().incoming.extend(vector(
                include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
                "read.2",
            ));
            wait_view(&state, &live.attempt_id, |s| !s.observations.is_empty());
            peer.lock().unwrap().fail_read = fail_read;
            if fail_read {
                wait_view(&state, &live.attempt_id, |s| !s.connected);
            }
            let stopped = state.stop_measurement(&live.attempt_id).unwrap();
            assert!(stopped.joined && stopped.audit_finished);
            assert_eq!(stopped.capture_stop_confirmed, Some(!fail_read));
            assert_eq!(
                stopped.disarm_confirmed, live.disarm_confirmed,
                "capture Stop cannot manufacture Disarm evidence"
            );
            assert!(stopped.recording.as_ref().unwrap().finished);
            assert_eq!(
                stopped.serial_diagnostics.as_ref().unwrap().status,
                "exported"
            );
            let saved = state.inspect_recording(&live.attempt_id, "0").unwrap();
            assert_eq!(
                serde_json::to_value(saved).unwrap()["summary"]["stopConfirmed"],
                !fail_read
            );
            let before = peer.lock().unwrap().writes.len();
            assert!(state.stop_measurement(&live.attempt_id).is_err());
            assert_eq!(
                peer.lock().unwrap().writes.len(),
                before,
                "no repeated stop or reopen"
            );
            assert!(peer.lock().unwrap().controls.is_empty());
            assert!(peer.lock().unwrap().closed);
            assert!(leases.claim("released before files finish").is_ok());
            let _ = std::fs::remove_dir_all(dir);
        }
    }
    #[test]
    fn measurement_stop_preserves_missing_reply_and_independent_trace_close() {
        for close_trace in [false, true] {
            let state = NativeGuardedV2::default();
            let leases = GatewayLeases::default();
            let (dir, settings) = fixture();
            let peer = Arc::new(Mutex::new(Peer::default()));
            let mut req = request();
            req.record_traffic = true;
            let live = state
                .start_with(
                    &leases,
                    &settings,
                    req,
                    || Ok(open(peer.clone())),
                    [0x11; 16],
                )
                .unwrap();
            if close_trace {
                state.close_trace_admission(&live.attempt_id).unwrap();
            }
            // Silence only after a valid Ready. Expiring the orchestration wait
            // closes resources; it must not invent a Stopped or Disarmed reply.
            peer.lock().unwrap().silent = true;
            let stopped = state
                .stop_measurement_with_wait(&live.attempt_id, Duration::from_millis(10))
                .unwrap();
            assert!(stopped.joined && stopped.audit_finished);
            assert_eq!(stopped.capture_stop_confirmed, Some(false));
            assert_eq!(stopped.disarm_confirmed, live.disarm_confirmed);
            assert_eq!(stopped.recording.as_ref().unwrap().finished, !close_trace);
            let saved =
                serde_json::to_value(state.inspect_recording(&live.attempt_id, "0").unwrap())
                    .unwrap();
            if close_trace {
                assert_eq!(saved["recovery"], "Incomplete");
                assert!(saved["summary"].is_null());
            } else {
                assert_eq!(saved["summary"]["stopConfirmed"], false);
            }
            assert!(peer.lock().unwrap().controls.is_empty());
            assert!(leases.claim("stop timeout released source").is_ok());
            let _ = std::fs::remove_dir_all(dir);
        }
    }
    #[test]
    fn guarded_v2_workspace_install_revalidates_an_unbound_attempt_after_arm_or_close() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer {
            allow_control: true,
            ..Peer::default()
        }));
        let live = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        peer.lock().unwrap().audit = Some(Path::new(&live.destination).join("commands.audit"));
        let token = live.selection_token.as_deref().unwrap();
        state
            .check_workspace_binding(&live.attempt_id, token)
            .unwrap();
        let definition =
            cansim_workspace_local::read_motor_workspace(&generated_panel(&dir)).unwrap();
        let prepared = GuardedWorkspaceActions::from_definition(&definition).unwrap();
        // Simulate file reading finishing only after an independent Arm wins.
        // No prior binding exists, so this proves phase/selection revalidation,
        // not merely the easy bind-once branch exercised by the full cycle.
        state
            .command(&live.attempt_id, token, NativeAction::Arm)
            .unwrap();
        let armed = wait_view(&state, &live.attempt_id, |s| s.armed);
        assert!(
            state
                .install_workspace(&live.attempt_id, token, prepared.clone())
                .is_err()
        );
        assert!(
            state
                .install_workspace(
                    &live.attempt_id,
                    armed.selection_token.as_deref().unwrap(),
                    prepared.clone()
                )
                .is_err()
        );
        assert!(
            state
                .status(&live.attempt_id)
                .unwrap()
                .workspace_actions
                .is_none()
        );
        state
            .command(
                &live.attempt_id,
                armed.selection_token.as_deref().unwrap(),
                NativeAction::Target { target_ticks: 725 },
            )
            .unwrap();
        let terminal = wait_view(&state, &live.attempt_id, |s| {
            s.commands
                .last()
                .is_some_and(|c| c.phase == "terminalObserved")
        });
        state
            .command(
                &live.attempt_id,
                terminal.selection_token.as_deref().unwrap(),
                NativeAction::Disarm,
            )
            .unwrap();
        let ready_again = wait_view(&state, &live.attempt_id, |s| s.can_arm);
        // New-cycle eligibility must not reopen the pre-FIRST-Arm binding
        // window, even on this still-unbound owner with a fresh selection.
        let fresh = ready_again.selection_token.as_deref().unwrap();
        assert!(
            state
                .check_workspace_binding(&live.attempt_id, fresh)
                .is_err()
        );
        assert!(
            state
                .install_workspace(&live.attempt_id, fresh, prepared.clone())
                .is_err()
        );
        state.close(&live.attempt_id).unwrap();
        assert!(
            state
                .install_workspace(&live.attempt_id, token, prepared)
                .is_err()
        );
        assert_eq!(
            peer.lock().unwrap().controls.len(),
            3,
            "binding/closure never invent target or Disarm"
        );
        state.finish(&live.attempt_id).unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_native_displayed_selection_drives_audited_recorded_cycle() {
        recorded_native_cycles(TraceInterruption::None);
    }

    #[test]
    fn guarded_v2_trace_close_after_history_compaction_keeps_cycles_and_audit() {
        recorded_native_cycles(TraceInterruption::ExplicitClose);
    }

    #[test]
    fn guarded_v2_trace_limit_after_history_compaction_keeps_cycles_and_audit() {
        recorded_native_cycles(TraceInterruption::SizeLimit);
    }

    #[derive(Clone, Copy)]
    enum TraceInterruption {
        None,
        ExplicitClose,
        SizeLimit,
    }

    fn recorded_native_cycles(interruption: TraceInterruption) {
        use cansim_physical::recording_size::{RecordingSizePolicy, TraceLimitBehavior};
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let settings = settings.with_size_policy(
            RecordingSizePolicy::new(256 * 1024, 1024 * 1024, TraceLimitBehavior::StopRecording)
                .unwrap(),
        );
        let peer = Arc::new(Mutex::new(Peer {
            allow_control: true,
            repeat_control: true,
            ..Peer::default()
        }));
        let mut req = request();
        req.record_traffic = true;
        let live = state
            .start_with(
                &leases,
                &settings,
                req,
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        peer.lock().unwrap().audit = Some(Path::new(&live.destination).join("commands.audit"));
        let token = live.selection_token.clone().unwrap();
        let cyclic_path = generated_workspace(&dir, "cyclic");
        let before_binding = peer.lock().unwrap().controls.len();
        let refused = state
            .bind_workspace(&live.attempt_id, &token, &cyclic_path)
            .unwrap_err();
        assert!(refused.contains("virtual-only"));
        assert!(
            state
                .status(&live.attempt_id)
                .unwrap()
                .workspace_actions
                .is_none()
        );
        assert_eq!(peer.lock().unwrap().controls.len(), before_binding);
        // Real saved definition -> immutable named map -> the same audited
        // owner/actual-C target cycle below. Binding itself must send nothing.
        let path = dir.join("actions.json");
        let document = include_str!("../../../../examples/motor-workspace/bench.workspace.json")
            .replace("750", "725");
        std::fs::write(&path, &document).unwrap();
        assert!(
            state
                .bind_workspace(&live.attempt_id, "foreign", &path)
                .is_err()
        );
        let bound = state
            .bind_workspace(&live.attempt_id, &token, &path)
            .unwrap();
        assert_eq!(
            bound.workspace_actions.as_ref().unwrap().actions[0].target_ticks,
            725
        );
        assert_eq!(peer.lock().unwrap().controls.len(), 0);
        let golden: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/guarded-workspace-actions.json"
        ))
        .unwrap();
        assert_eq!(
            serde_json::to_value(bound.workspace_actions.as_ref().unwrap()).unwrap(),
            golden
        );
        std::fs::write(&path, document.replace("725", "750")).unwrap();
        assert!(
            state
                .bind_workspace(&live.attempt_id, &token, &path)
                .is_err()
        );
        assert!(
            state
                .command(
                    &live.attempt_id,
                    &token,
                    NativeAction::Target { target_ticks: 1001 }
                )
                .is_err()
        );
        assert!(
            state
                .command(&live.attempt_id, "foreign", NativeAction::Arm)
                .is_err()
        );
        let staged = state
            .command(&live.attempt_id, &token, NativeAction::Arm)
            .unwrap();
        assert_eq!(staged.last_staging.unwrap().outcome, "intentStaged");
        assert!(
            state
                .command(&live.attempt_id, &token, NativeAction::Arm)
                .is_err(),
            "displayed selection cannot be silently refreshed"
        );
        let armed = wait_view(&state, &live.attempt_id, |s| s.armed);
        assert!(armed.can_target && armed.can_disarm);
        assert!(
            state
                .bind_workspace(
                    &live.attempt_id,
                    armed.selection_token.as_deref().unwrap(),
                    &path
                )
                .is_err()
        );
        for refused in [
            NativeAction::Target { target_ticks: 725 },
            NativeAction::WorkspaceTarget {
                action_id: "unknown".into(),
            },
        ] {
            assert!(
                state
                    .command(
                        &live.attempt_id,
                        armed.selection_token.as_deref().unwrap(),
                        refused
                    )
                    .is_err()
            );
        }
        state
            .command(
                &live.attempt_id,
                armed.selection_token.as_deref().unwrap(),
                NativeAction::WorkspaceTarget {
                    action_id: "direction_1".into(),
                },
            )
            .unwrap();
        let terminal = wait_view(&state, &live.attempt_id, |s| {
            s.commands.iter().any(|c| c.phase == "terminalObserved")
        });
        assert!(
            terminal
                .commands
                .iter()
                .any(|c| c.controller_outcome.as_deref() == Some("ControllerSuccess"))
        );
        assert!(!terminal.can_target && terminal.can_disarm);
        let mut serialized = serde_json::to_value(&terminal.commands).unwrap();
        for c in serialized.as_array_mut().unwrap() {
            for key in ["preparedAtUs", "dispatchFinishedAtUs", "lastHostReceiptUs"] {
                if !c[key].is_null() {
                    c[key] = serde_json::json!("0");
                }
            }
        }
        assert_eq!(
            serialized,
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../tests/fixtures/guarded-v2-commands.json"
            ))
            .unwrap()
        );
        state
            .command(
                &live.attempt_id,
                terminal.selection_token.as_deref().unwrap(),
                NativeAction::Disarm,
            )
            .unwrap();
        wait_view(&state, &live.attempt_id, |s| s.disarm_confirmed);
        for cycle in 2..=40 {
            let ready = wait_view(&state, &live.attempt_id, |s| s.can_arm);
            assert!(ready.connected && ready.error.is_none());
            assert_eq!(ready.command_cycles.as_ref().unwrap().started, cycle - 1);
            assert!(ready.commands.len() <= 64);
            assert_eq!(
                ready.command_cycles.as_ref().unwrap().history_omitted,
                ((cycle - 1) * 3).saturating_sub(64).to_string()
            );
            if cycle == 2 {
                assert_eq!(
                    serde_json::json!({
                        "commandCycles": ready.command_cycles,
                        "canArm": ready.can_arm,
                        "canTarget": ready.can_target,
                        "canDisarm": ready.can_disarm,
                        "disarmConfirmed": ready.disarm_confirmed,
                    }),
                    serde_json::from_str::<serde_json::Value>(include_str!(
                        "../../tests/fixtures/guarded-v2-next-cycle.json"
                    ))
                    .unwrap()
                );
            }
            assert!(
                state
                    .command(&live.attempt_id, &token, NativeAction::Arm)
                    .is_err(),
                "first-cycle token is not refreshed implicitly"
            );
            if cycle == 36 {
                // Interrupt between cycles, not during an expiring grant.
                // This crosses both old finite limits before stressing the
                // independent trace lifetime. Delimiters are raw reads, not CAN.
                assert!(ready.recording.as_ref().unwrap().accepting);
                match interruption {
                    TraceInterruption::None => {}
                    TraceInterruption::ExplicitClose => {
                        state.close_trace_admission(&live.attempt_id).unwrap();
                    }
                    TraceInterruption::SizeLimit => {
                        for _ in 0..128 {
                            let before = state.status(&live.attempt_id).unwrap();
                            let recording = before.recording.as_ref().unwrap();
                            assert!(recording.failure.is_none(), "{recording:?}");
                            if recording.limit_reason.is_some() {
                                break;
                            }
                            let count = before.total_records.parse::<u64>().unwrap();
                            peer.lock().unwrap().incoming.extend(vec![0; 4096]);
                            wait_view(&state, &live.attempt_id, |s| {
                                s.total_records.parse::<u64>().unwrap() >= count + 16
                            });
                            // This is a correctness fixture, paced to actual
                            // persistence instead of relying on writer speed.
                            wait_view(&state, &live.attempt_id, |s| {
                                s.recording.as_ref().is_some_and(|r| {
                                    r.acknowledged == s.total_records || !r.accepting
                                })
                            });
                        }
                    }
                }
                if !matches!(interruption, TraceInterruption::None) {
                    let stopped = wait_view(&state, &live.attempt_id, |s| {
                        s.recording.as_ref().is_some_and(|r| !r.accepting)
                    });
                    assert!(stopped.connected && stopped.can_arm && stopped.error.is_none());
                    let recording = stopped.recording.unwrap();
                    assert!(recording.failure.is_none());
                    assert_eq!(
                        recording.limit_reason.as_deref(),
                        matches!(interruption, TraceInterruption::SizeLimit)
                            .then_some("TraceSizeLimit")
                    );
                }
            }
            state
                .command(
                    &live.attempt_id,
                    ready.selection_token.as_deref().unwrap(),
                    NativeAction::Arm,
                )
                .unwrap();
            let armed = wait_view(&state, &live.attempt_id, |s| s.armed);
            assert!(!armed.disarm_confirmed && armed.can_target);
            state
                .command(
                    &live.attempt_id,
                    armed.selection_token.as_deref().unwrap(),
                    NativeAction::WorkspaceTarget {
                        action_id: "direction_1".into(),
                    },
                )
                .unwrap();
            let terminal = wait_view(&state, &live.attempt_id, |s| {
                s.commands
                    .last()
                    .is_some_and(|c| c.phase == "terminalObserved")
            });
            assert!(!terminal.can_arm && !terminal.can_target && terminal.can_disarm);
            state
                .command(
                    &live.attempt_id,
                    terminal.selection_token.as_deref().unwrap(),
                    NativeAction::Disarm,
                )
                .unwrap();
            wait_view(&state, &live.attempt_id, |s| s.disarm_confirmed);
        }
        assert_eq!(
            peer.lock().unwrap().writes.len(),
            2,
            "one Discover/Start, no reconnect per movement"
        );
        let ready = wait_view(&state, &live.attempt_id, |s| s.can_arm);
        assert_eq!(ready.commands.len(), 64);
        assert_eq!(
            serde_json::to_value(ready.command_cycles.unwrap()).unwrap(),
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../tests/fixtures/guarded-v2-growing-history.json"
            ))
            .unwrap()
        );
        state.stop(&live.attempt_id).unwrap();
        wait_view(&state, &live.attempt_id, |s| !s.connected);
        let closed = state.close(&live.attempt_id).unwrap();
        assert_eq!(closed.capture_stop_confirmed, Some(true));
        assert!(
            state
                .command(&live.attempt_id, &token, NativeAction::Arm)
                .is_err()
        );
        state.finish(&live.attempt_id).unwrap();
        let finished = if matches!(interruption, TraceInterruption::ExplicitClose) {
            // Explicit trace Stop has already closed admission. Native refuses
            // a second finish rather than inventing a whole-source commitment.
            assert!(state.finish_trace(&live.attempt_id).is_err());
            wait_view(&state, &live.attempt_id, |s| {
                s.recording.as_ref().is_some_and(|r| r.closed)
            })
        } else {
            state.finish_trace(&live.attempt_id).unwrap()
        };
        assert!(finished.audit_finished);
        let recording = finished.recording.unwrap();
        assert_eq!(
            recording.finished,
            matches!(interruption, TraceInterruption::None)
        );
        let path = Path::new(&live.destination).join("commands.audit");
        let mut next = Some(0);
        let mut intents = 0;
        while let Some(offset) = next {
            let page = open_guarded_audit_page(&path, offset, 128).unwrap();
            assert_eq!(page.recovery, GuardedAuditRecoveryV1::Finalized);
            intents += page
                .entries
                .iter()
                .filter(|e| matches!(e, GuardedAuditEntryV1::Intent { .. }))
                .count();
            next = page.next_entry;
        }
        let trace = open_growing_rx_session_v2_page(
            Path::new(&live.destination).join("capture.csrs"),
            0,
            128,
        )
        .unwrap();
        assert!(trace.verified_records > 256 && trace.records.len() <= 128);
        assert_eq!(
            trace.verified_records.to_string(),
            recording.acknowledged,
            "reopened prefix equals actual persistence, not total source intake"
        );
        if matches!(interruption, TraceInterruption::None) {
            assert!(matches!(trace.recovery, SegmentedPrefixRecovery::Finalized));
            assert!(trace.summary.unwrap().stop_confirmed);
        } else {
            assert!(matches!(
                trace.recovery,
                SegmentedPrefixRecovery::Incomplete
            ));
            assert!(
                trace.summary.is_none(),
                "source Stop cannot seal a partial trace"
            );
        }
        let rows = state.lock().unwrap();
        assert!(
            rows[&live.attempt_id]
                .worker
                .as_ref()
                .unwrap()
                .receipt()
                .unwrap()
                .records
                .is_empty(),
            "optional trace interruption must not restore whole-history retention"
        );
        drop(rows);
        assert_eq!(intents, 120);
        assert_eq!(peer.lock().unwrap().controls.len(), 120);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_trace_close_leaves_audit_and_source_independent() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer {
            allow_control: true,
            ..Peer::default()
        }));
        let mut req = request();
        req.record_traffic = true;
        let live = state
            .start_with(
                &leases,
                &settings,
                req,
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        peer.lock().unwrap().audit = Some(Path::new(&live.destination).join("commands.audit"));
        state.close_trace_admission(&live.attempt_id).unwrap();
        let stopped = wait_view(&state, &live.attempt_id, |s| {
            s.recording.as_ref().is_some_and(|r| !r.accepting)
        });
        assert!(stopped.can_arm);
        state
            .command(
                &live.attempt_id,
                stopped.selection_token.as_deref().unwrap(),
                NativeAction::Arm,
            )
            .unwrap();
        let armed = wait_view(&state, &live.attempt_id, |s| s.armed);
        state
            .command(
                &live.attempt_id,
                armed.selection_token.as_deref().unwrap(),
                NativeAction::Target { target_ticks: 725 },
            )
            .unwrap();
        let armed = wait_view(&state, &live.attempt_id, |s| {
            s.commands.iter().any(|c| c.phase == "terminalObserved")
        });
        state
            .command(
                &live.attempt_id,
                armed.selection_token.as_deref().unwrap(),
                NativeAction::Disarm,
            )
            .unwrap();
        wait_view(&state, &live.attempt_id, |s| s.disarm_confirmed);
        state.close(&live.attempt_id).unwrap();
        assert!(state.finish_trace(&live.attempt_id).is_err());
        assert!(state.finish(&live.attempt_id).unwrap().audit_finished);
        let trace = open_trace(Path::new(&live.destination).join("capture.csrs"));
        assert_ne!(trace.recovery, RxSessionV2ArchiveRecovery::Finalized);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_blocked_source_join_does_not_block_passive_native_status() {
        use std::sync::mpsc;
        let state = Arc::new(NativeGuardedV2::default());
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let live = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        let (entered, waiting) = mpsc::sync_channel(1);
        let (release, continue_read) = mpsc::sync_channel(1);
        peer.lock().unwrap().block = Some((entered, continue_read));
        waiting.recv_timeout(Duration::from_secs(2)).unwrap();
        let other = state.clone();
        let id = live.attempt_id.clone();
        let closer = std::thread::spawn(move || other.close(&id));
        let other = state.clone();
        let id = live.attempt_id.clone();
        let (reply, received) = mpsc::sync_channel(1);
        let query = std::thread::spawn(move || {
            for _ in 0..1000 {
                let value = other.status(&id).unwrap();
                if value.operation == "joining" {
                    reply.send(value).unwrap();
                    return;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        });
        let status = received.recv_timeout(Duration::from_secs(2));
        let held = leases.claim("blocked join still owns gateway").is_err();
        let refused = state
            .release(&live.attempt_id, &dir.join("release"))
            .is_err();
        // Release before asserting, so a broken mutex implementation cannot
        // strand test threads/storage behind the deliberate external-I/O block.
        release.send(()).unwrap();
        query.join().unwrap();
        let closed = closer.join().unwrap().unwrap();
        assert_eq!(status.unwrap().operation, "joining");
        assert!(held);
        assert!(refused);
        assert!(closed.joined && peer.lock().unwrap().closed);
        assert!(leases.claim("explicit join released").is_ok());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_staging_timeout_is_uncertain_not_permission_to_retry() {
        use std::sync::mpsc;
        let state = Arc::new(NativeGuardedV2::default());
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer {
            allow_control: true,
            ..Peer::default()
        }));
        let live = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        peer.lock().unwrap().audit = Some(Path::new(&live.destination).join("commands.audit"));
        let (entered, waiting) = mpsc::sync_channel(1);
        let (release, resume) = mpsc::sync_channel(1);
        peer.lock().unwrap().block = Some((entered, resume));
        waiting.recv_timeout(Duration::from_secs(1)).unwrap();
        let token = live.selection_token.as_deref().unwrap();
        let error = state
            .command(&live.attempt_id, token, NativeAction::Arm)
            .unwrap_err();
        assert!(error.contains("uncertain"));
        assert!(
            state
                .command(&live.attempt_id, token, NativeAction::Arm)
                .is_err()
        );
        release.send(()).unwrap();
        let late = wait_view(&state, &live.attempt_id, |s| s.armed);
        assert!(late.command_uncertain.is_some() && !late.can_target && late.can_disarm);
        assert!(
            state
                .command(
                    &live.attempt_id,
                    late.selection_token.as_deref().unwrap(),
                    NativeAction::Target { target_ticks: 725 }
                )
                .is_err()
        );
        let closed = state.close(&live.attempt_id).unwrap();
        assert!(!closed.disarm_confirmed);
        assert_eq!(
            peer.lock().unwrap().controls.len(),
            1,
            "no retry or hidden cleanup after uncertain staging"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_native_action_grammar_has_no_generic_send_escape_hatch() {
        for text in [
            r#"{"kind":"send","id":256,"payload":[0]}"#,
            r#"{"kind":"target","targetTicks":-1}"#,
            r#"{"kind":"target","targetTicks":70000}"#,
            r#"{"kind":"target","targetTicks":725,"port":"other"}"#,
        ] {
            assert!(serde_json::from_str::<NativeAction>(text).is_err());
        }
        let too_far =
            serde_json::from_str::<NativeAction>(r#"{"kind":"target","targetTicks":1001}"#)
                .unwrap();
        assert!(too_far.action().is_err());
    }

    #[test]
    fn guarded_v2_chart_uses_real_admission_and_retains_ready_origin_after_eviction() {
        use cansim_core::{CanCapturePoint, CanFrame, CanIdentifier};
        use cansim_physical::gateway_evidence_payload_v2::{EvidenceBodyV2, EvidencePayloadV2};
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let live = state
            .start_with(
                &leases,
                &settings,
                request(),
                || Ok(open(peer.clone())),
                [0x11; 16],
            )
            .unwrap();
        assert_eq!(live.capture_origin_device_us.as_deref(), Some("100"));
        let bound = state
            .bind_workspace(
                &live.attempt_id,
                live.selection_token.as_deref().unwrap(),
                &generated_panel(&dir),
            )
            .unwrap();
        let seed = GatewayPacketV2Codec::decode_framed(&vector(
            include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
            "read.2",
        ))
        .unwrap();
        let mut value = EvidencePayloadV2::decode(&seed).unwrap();
        let mut incoming = Vec::new();
        for n in 0..200u16 {
            // Real Rust envelope/evidence producer, C-produced scope template;
            // synthetic exact fixture payload, not hardware measurement.
            let [lo, hi] = (n + 1).to_le_bytes();
            value.metadata.stream_sequence = u64::from(n);
            value.metadata.device_time_us = 100 + u64::from(n + 1) * 100_000;
            value.body = EvidenceBodyV2::Frame {
                capture_point: CanCapturePoint::AdapterBusCapture,
                frame: CanFrame::classic_data(
                    CanIdentifier::standard(0x101).unwrap(),
                    &[lo, hi, 0xd5, 2, 3, n as u8, 100, 0],
                )
                .unwrap(),
            };
            incoming.extend(GatewayPacketV2Codec::encode(&value.to_packet().unwrap()));
        }
        peer.lock().unwrap().incoming.extend(incoming);
        let tail = wait_view(&state, &live.attempt_id, |s| {
            s.motor_samples
                .last()
                .is_some_and(|p| p.actual_position_ticks == 200)
        });
        assert!(tail.display_omitted.parse::<u64>().unwrap() > 0);
        assert_eq!(tail.capture_origin_device_us.as_deref(), Some("100"));
        assert!(tail.motor_samples.len() <= 128);
        for sample in &tail.motor_samples {
            assert!(
                tail.observations
                    .iter()
                    .any(|r| r.record_index == sample.raw_sequence)
            );
        }
        let last = tail.motor_samples.last().unwrap();
        let contract =
            serde_json::json!({"originUs":tail.capture_origin_device_us,"samples":[last]});
        assert_eq!(
            contract,
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../tests/fixtures/guarded-v2-chart.json"
            ))
            .unwrap()
        );
        assert_eq!(
            bound.selection_token, tail.selection_token,
            "readout changes are not new authority"
        );
        let mut panel = serde_json::to_value(tail.workspace_actions.as_ref().unwrap()).unwrap();
        assert_eq!(panel["panel"]["widgets"][4]["value"], 200);
        panel["panelEvidence"]["reported"]["hostReceiptUs"] = serde_json::json!("0");
        assert_eq!(
            panel,
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../tests/fixtures/guarded-defined-status.json"
            ))
            .unwrap()
        );
        let retained = tail
            .workspace_actions
            .as_ref()
            .unwrap()
            .panel_evidence
            .as_ref()
            .unwrap()
            .reported
            .as_ref()
            .unwrap()
            .raw_record_index
            .clone();
        let mut incoming = vec![];
        for n in 0..200u16 {
            value.metadata.stream_sequence = 200 + u64::from(n);
            value.metadata.device_time_us = 20_000_100 + u64::from(n + 1) * 100;
            value.body = EvidenceBodyV2::Frame {
                capture_point: CanCapturePoint::AdapterBusCapture,
                frame: CanFrame::classic_data(CanIdentifier::standard(0x123).unwrap(), &[1, 2])
                    .unwrap(),
            };
            incoming.extend(GatewayPacketV2Codec::encode(&value.to_packet().unwrap()));
        }
        peer.lock().unwrap().incoming.extend(incoming);
        let evicted = wait_view(&state, &live.attempt_id, |s| {
            s.observations
                .last()
                .is_some_and(|raw| serde_json::to_value(raw).unwrap()["deviceTimeUs"] == "20020100")
        });
        assert!(evicted.motor_samples.is_empty());
        assert!(
            !evicted
                .observations
                .iter()
                .any(|raw| raw.record_index == retained)
        );
        assert_eq!(
            serde_json::to_value(&tail.workspace_actions).unwrap(),
            serde_json::to_value(&evicted.workspace_actions).unwrap()
        );
        peer.lock().unwrap().fail_read = true;
        let failed = wait_view(&state, &live.attempt_id, |s| !s.connected);
        assert!(failed.error.is_some() && !failed.can_arm && !failed.can_target);
        assert_eq!(
            serde_json::to_value(&evicted.workspace_actions).unwrap(),
            serde_json::to_value(&failed.workspace_actions).unwrap(),
            "fault keeps historical receipts, never permission"
        );
        state.close(&live.attempt_id).unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn guarded_v2_rust_option_skips_healthy_and_inhibits_unusable_runtime_reader() {
        for runtime_failure in [false, true] {
            let state = NativeGuardedV2::default();
            let leases = GatewayLeases::default();
            let (_dir, settings) = fixture();
            let peer = Arc::new(Mutex::new(Peer::default()));
            let probe = cansim_esp32_serial::FirstFaultCapture::new(
                cansim_physical::GatewayRequestId::new(1001),
            )
            .unwrap();
            let mut req = request();
            req.serial_diagnostics = true;
            req.rust_first_fault = Some(probe.clone());
            let live = state
                .start_observed(
                    &leases,
                    &settings,
                    req,
                    |capture| {
                        Ok(observed_port(
                            SessionV2GuardedSerial::new(Wire {
                                peer: peer.clone(),
                                queued: VecDeque::new(),
                                output: vec![],
                            })
                            .with_first_fault_diagnostics(probe.clone()),
                            capture,
                        ))
                    },
                    [0x11; 16],
                )
                .unwrap();
            assert!(live.connected);
            if runtime_failure {
                peer.lock().unwrap().fail_read = true;
                wait_view(&state, &live.attempt_id, |s| !s.connected);
            } else {
                // The recorded Stop fixture expects the preceding RX frame.
                // Without it the fixture itself produces a StopBoundary fault.
                peer.lock().unwrap().incoming.extend(vector(
                    include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex"),
                    "read.2",
                ));
                wait_view(&state, &live.attempt_id, |s| !s.observations.is_empty());
                state.stop(&live.attempt_id).unwrap();
                wait_view(&state, &live.attempt_id, |s| !s.connected);
            }
            state.close(&live.attempt_id).unwrap();
            assert_eq!(
                probe.snapshot().status,
                if runtime_failure {
                    "unavailable"
                } else {
                    "notRequested"
                }
            );
            assert_eq!(peer.lock().unwrap().fault_queries, 0);
            assert!(peer.lock().unwrap().closed);
        }
        let mut invalid = request();
        invalid.rust_first_fault = native_first_fault_selection(Some("1")).unwrap();
        assert!(
            invalid.validate().is_err(),
            "must require original raw diagnostics"
        );
    }
    #[test]
    fn runtime_fault_retrieval_uses_original_adapter_and_preserves_native_failed_receipt() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (_dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../hil/fixtures/rust-first-fault-synthetic.json"
        ))
        .unwrap();
        peer.lock().unwrap().fault_reply = fixture["fault"]
            .as_str()
            .unwrap()
            .as_bytes()
            .chunks_exact(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect();
        let probe = cansim_esp32_serial::FirstFaultCapture::new(
            cansim_physical::GatewayRequestId::new(1001),
        )
        .unwrap();
        let mut req = request();
        req.serial_diagnostics = true;
        req.rust_first_fault = Some(probe.clone());
        let live = state
            .start_observed(
                &leases,
                &settings,
                req,
                |capture| {
                    Ok(observed_port(
                        SessionV2GuardedSerial::new(Wire {
                            peer: peer.clone(),
                            queued: VecDeque::new(),
                            output: vec![],
                        })
                        .with_first_fault_diagnostics(probe.clone()),
                        capture,
                    ))
                },
                [0x11; 16],
            )
            .unwrap();
        // The original reader is usable, but receives a damaged envelope after
        // Ready. The query must use this exact stream, not a fresh opener.
        peer.lock().unwrap().incoming.extend([1, 0]);
        wait_view(&state, &live.attempt_id, |s| !s.connected);
        let closed = state.close(&live.attempt_id).unwrap();
        assert_eq!(closed.source_state.as_deref(), Some("Failed"));
        assert!(closed.error.is_some() && !closed.can_arm && !closed.can_target);
        assert_eq!(probe.snapshot().status, "report");
        assert!(peer.lock().unwrap().closed);
        assert_eq!(peer.lock().unwrap().fault_queries, 1);
        assert!(leases.claim("after query/drop").is_ok());
        let saved: serde_json::Value = serde_json::from_slice(
            &std::fs::read(Path::new(&closed.destination).join("first-fault.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(saved["report"]["firstFault"]["reason"], "CanAlert");
        state.status(&live.attempt_id).unwrap();
        assert_eq!(peer.lock().unwrap().fault_queries, 1);
    }
    struct RustFaultWire {
        queued: VecDeque<u8>,
        writes: Arc<Mutex<Vec<cansim_physical::gateway_packet_v2::GatewayPacketV2Type>>>,
        closed: Arc<std::sync::atomic::AtomicBool>,
        registry: ConnectionReservationRegistry,
        start_timeout: bool,
        no_report: bool,
        state: Arc<NativeGuardedV2>,
    }
    impl Write for RustFaultWire {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            use cansim_physical::gateway_packet_v2::GatewayPacketV2Type as Kind;
            let p = GatewayPacketV2Codec::decode_framed(bytes).unwrap();
            let kind = p.packet_type();
            self.writes.lock().unwrap().push(kind);
            assert!(
                self.registry
                    .claim(
                        ConnectionReservationTarget::ExclusiveFallback,
                        "competing opener"
                    )
                    .is_err()
            );
            assert!(
                self.state.0.try_lock().is_ok(),
                "no native workspace lock across query I/O"
            );
            let key = match kind {
                Kind::Discover => {
                    if self.start_timeout {
                        "idle"
                    } else {
                        "failed"
                    }
                }
                Kind::Start => {
                    // Synthetic incomplete old envelope exercises the production
                    // query parser's tail rule without altering producer fixtures.
                    if self.start_timeout {
                        self.queued.extend([3, 2, 3]);
                    }
                    return Ok(bytes.len());
                }
                Kind::FaultQuery => {
                    assert_eq!(p.request_id(), cansim_physical::GatewayRequestId::new(1001));
                    let rows = self.state.lock().unwrap();
                    let dir = &rows.values().next().unwrap().destination;
                    assert_eq!(
                        std::fs::metadata(dir.join("first-fault.json"))
                            .unwrap()
                            .len(),
                        0,
                        "no disk export before real source drop"
                    );
                    if self.no_report {
                        return Ok(bytes.len());
                    }
                    if self.start_timeout {
                        self.queued.push_back(0);
                    }
                    "fault"
                }
                _ => panic!("no control/Stop/recovery expected"),
            };
            let fixture: serde_json::Value = serde_json::from_str(include_str!(
                "../../../../hil/fixtures/rust-first-fault-synthetic.json"
            ))
            .unwrap();
            let hex = fixture[key].as_str().unwrap();
            self.queued.extend(
                hex.as_bytes()
                    .chunks_exact(2)
                    .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap()),
            );
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    impl Read for RustFaultWire {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            if self.queued.is_empty() {
                return Err(io::ErrorKind::TimedOut.into());
            }
            let n = b.len().min(7).min(self.queued.len());
            for b in &mut b[..n] {
                *b = self.queued.pop_front().unwrap()
            }
            Ok(n)
        }
    }
    impl Drop for RustFaultWire {
        fn drop(&mut self) {
            assert!(
                self.registry
                    .claim(
                        ConnectionReservationTarget::ExclusiveFallback,
                        "drop competitor"
                    )
                    .is_err()
            );
            self.closed.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }
    #[test]
    fn guarded_v2_rust_first_fault_native_startup_preserves_original_error_and_exports_after_drop()
    {
        use cansim_physical::gateway_packet_v2::GatewayPacketV2Type as Kind;
        for (start_timeout, no_report) in [(false, false), (true, false), (false, true)] {
            let state = Arc::new(NativeGuardedV2::default());
            let leases = GatewayLeases::default();
            let (_dir, settings) = fixture();
            let probe = cansim_esp32_serial::FirstFaultCapture::new(
                cansim_physical::GatewayRequestId::new(1001),
            )
            .unwrap();
            let writes = Arc::new(Mutex::new(vec![]));
            let closed = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let mut req = request();
            req.serial_diagnostics = true;
            req.rust_first_fault = Some(probe.clone());
            let failed = state
                .start_observed(
                    &leases,
                    &settings,
                    req,
                    |capture| {
                        Ok(observed_port(
                            SessionV2GuardedSerial::new(RustFaultWire {
                                queued: VecDeque::new(),
                                writes: writes.clone(),
                                closed: closed.clone(),
                                registry: leases.registry(),
                                start_timeout,
                                no_report,
                                state: state.clone(),
                            })
                            .with_first_fault_diagnostics(probe),
                            capture,
                        ))
                    },
                    [1; 16],
                )
                .unwrap();
            assert!(closed.load(std::sync::atomic::Ordering::SeqCst));
            assert!(leases.claim("after real close").is_ok());
            assert!(failed.joined && !failed.connected && !failed.can_arm && !failed.can_target);
            assert_eq!(failed.source_state.as_deref(), Some("Failed"));
            assert!(failed.error.as_deref().unwrap().contains(if start_timeout {
                "deadline"
            } else {
                "gateway reports Failed"
            }));
            let writes = writes.lock().unwrap();
            assert_eq!(writes.iter().filter(|k| **k == Kind::FaultQuery).count(), 1);
            assert!(!writes.contains(&Kind::TxRequest));
            assert!(!writes.contains(&Kind::Stop));
            if start_timeout {
                assert_eq!(
                    writes.iter().filter(|k| **k == Kind::Start).count(),
                    3,
                    "native retry policy unchanged"
                );
            }
            let json = serde_json::to_value(&failed).unwrap();
            let mut first = json["serialDiagnostics"]["firstFault"].clone();
            assert_eq!(
                first["status"],
                if no_report { "unavailable" } else { "report" }
            );
            assert_eq!(first["exportStatus"], "exported");
            let saved: serde_json::Value = serde_json::from_slice(
                &std::fs::read(Path::new(&failed.destination).join("first-fault.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(saved["report"], first["report"]);
            if !no_report {
                first["path"] = serde_json::json!("<private-attempt>/first-fault.json");
                assert_eq!(
                    first,
                    serde_json::from_str::<serde_json::Value>(include_str!(
                        "../../tests/fixtures/guarded-first-fault.json"
                    ))
                    .unwrap()
                );
            }
            let raw = std::fs::read_to_string(Path::new(&failed.destination).join("serial.diag"))
                .unwrap();
            assert!(raw.contains("write ok:17"));
            let count = writes.len();
            drop(writes);
            state.status(&failed.attempt_id).unwrap();
            state.list().unwrap();
            assert_eq!(
                state.status(&failed.attempt_id).unwrap().error,
                failed.error
            );
            // Passive DTO polling cannot query again, clear failure or grant TX.
            assert_eq!(state.status(&failed.attempt_id).unwrap().commands.len(), 0);
            assert!(count >= 2);
        }
        assert!(native_first_fault_selection(None).unwrap().is_none());
        assert!(native_first_fault_selection(Some("0")).unwrap().is_none());
        assert!(native_first_fault_selection(Some("1")).unwrap().is_some());
        assert!(native_first_fault_selection(Some("true")).is_err());
    }
    #[test]
    fn guarded_v2_audit_setup_failure_preserves_unfinalized_original_trace_prefix() {
        let state = NativeGuardedV2::default();
        let leases = GatewayLeases::default();
        let (dir, settings) = fixture();
        let peer = Arc::new(Mutex::new(Peer::default()));
        let mut req = request();
        req.record_traffic = true;
        req.serial_diagnostics = true;
        let failed = state
            .start_observed(
                &leases,
                &settings,
                req,
                |capture| {
                    let attempt = std::fs::read_dir(&dir)
                        .unwrap()
                        .next()
                        .unwrap()
                        .unwrap()
                        .path();
                    std::fs::write(attempt.join("commands.audit"), b"already exists").unwrap();
                    Ok(open_observed(peer.clone(), capture))
                },
                [0x11; 16],
            )
            .unwrap();
        assert!(failed.joined && !failed.connected && failed.error.is_some());
        assert_eq!(
            failed.serial_diagnostics.as_ref().unwrap().status,
            "exported"
        );
        let diagnostic =
            std::fs::read_to_string(Path::new(&failed.destination).join("serial.diag")).unwrap();
        assert!(
            diagnostic.contains("read ok:"),
            "post-Ready failure retains original response bytes too"
        );
        assert!(peer.lock().unwrap().closed);
        assert!(leases.claim("failed setup released").is_ok());
        let trace = open_trace(Path::new(&failed.destination).join("capture.csrs"));
        assert_eq!(trace.recovery, RxSessionV2ArchiveRecovery::Incomplete);
        let rows = state.lock().unwrap();
        assert_eq!(
            trace.records,
            rows[&failed.attempt_id]
                .setup_receipt
                .as_ref()
                .unwrap()
                .records
        );
        assert!(!failed.recording.unwrap().finished);
        drop(rows);
        let saved = serde_json::to_value(state.inspect_recording(&failed.attempt_id, "0").unwrap())
            .unwrap();
        assert_eq!(
            saved["recovery"], "Incomplete",
            "closed failed-setup writer is inspectable without Finish"
        );
        assert_eq!(
            saved["summary"],
            serde_json::Value::Null,
            "no invented terminal metadata"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
