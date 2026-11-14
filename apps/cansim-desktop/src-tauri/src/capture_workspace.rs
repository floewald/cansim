//! Native operator approval is separate from the client-visible capture API.
use cansim_application::{
    CaptureWorkspaceDefinition, CaptureWorkspaceHost, ConnectionReservationRegistry,
};
use cansim_automation::{CaptureApi, CaptureScopeDto, DesktopBridge};
use cansim_esp32_serial::{C5CaptureSourceProvider, C5ReceiveSetupProvider};
use cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin;
use serde_json::{Value, json, value::RawValue};
use std::{
    io::Write,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

pub(crate) struct NativeCaptureWorkspace {
    host: CaptureWorkspaceHost,
    api: CaptureApi,
    ai: Mutex<Option<(DesktopBridge, PathBuf)>>,
}
impl NativeCaptureWorkspace {
    pub(crate) fn new(
        registry: ConnectionReservationRegistry,
        root: PathBuf,
    ) -> Result<Self, String> {
        Self::from_host(
            CaptureWorkspaceHost::new(registry, Arc::new(C5CaptureSourceProvider))?,
            root,
        )
    }
    fn from_host(host: CaptureWorkspaceHost, root: PathBuf) -> Result<Self, String> {
        let api = CaptureApi::new(
            host.client(),
            root,
            RxSessionV3ArchiveOrigin::LiveEsp32Gateway,
        )?;
        Ok(Self {
            host,
            api,
            ai: Mutex::new(None),
        })
    }
    fn configure(&self, scope: CaptureScopeDto, document: &str) -> Result<Value, String> {
        self.host
            .install(scope.scope()?, Some(parse_definition(document)?))?;
        self.api.snapshot()
    }
    fn ai_snapshot(&self) -> Result<Value, String> {
        let state = self
            .ai
            .lock()
            .map_err(|_| "capture AI access unavailable")?;
        Ok(match state.as_ref() {
            None => json!({"enabled":false,"config":null}),
            Some((bridge, binary)) => {
                json!({"enabled":true,"config":serde_json::to_string_pretty(&json!({"mcpServers":{"cansim_capture":{"command":binary,"args":["--desktop-endpoint",bridge.endpoint(),"--allow-physical-capture"],"env":{"CANSIM_DESKTOP_TOKEN":bridge.token()}}}})).map_err(|e|e.to_string())?})
            }
        })
    }
}
fn parse_definition(source: &str) -> Result<CaptureWorkspaceDefinition, String> {
    cansim_workspace_local::parse_capture_workspace_json(
        source.as_bytes(),
        &[&C5ReceiveSetupProvider],
    )
}
fn ordinal(value: &str) -> Result<u64, String> {
    if value.is_empty() || value.len() > 20 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid capture attempt".into());
    }
    value.parse().map_err(|_| "invalid capture attempt".into())
}
#[tauri::command]
pub(crate) fn get_capture_workspace(
    state: tauri::State<'_, NativeCaptureWorkspace>,
) -> Result<Value, String> {
    state.api.snapshot()
}
#[tauri::command]
pub(crate) fn inspect_capture_workspace_definition(document: String) -> Result<Value, String> {
    cansim_automation::inspect_capture_workspace_json(&document)
}
#[tauri::command]
pub(crate) fn configure_capture_workspace(
    state: tauri::State<'_, NativeCaptureWorkspace>,
    scope: CaptureScopeDto,
    document: String,
) -> Result<Value, String> {
    state.configure(scope, &document)
}
#[tauri::command]
pub(crate) fn enable_capture_workspace(
    state: tauri::State<'_, NativeCaptureWorkspace>,
    scope: CaptureScopeDto,
    document: String,
    bench_ready: bool,
) -> Result<Value, String> {
    state
        .host
        .enable(scope.scope()?, &parse_definition(&document)?, bench_ready)?;
    state.api.snapshot()
}
#[tauri::command]
pub(crate) fn disable_capture_workspace(
    state: tauri::State<'_, NativeCaptureWorkspace>,
    scope: CaptureScopeDto,
) -> Result<Value, String> {
    state.host.disable(scope.scope()?)?;
    state.api.snapshot()
}
#[tauri::command]
pub(crate) fn review_capture_fault(
    state: tauri::State<'_, NativeCaptureWorkspace>,
    scope: CaptureScopeDto,
    attempt: String,
) -> Result<Value, String> {
    state
        .host
        .review_fault(scope.scope()?, ordinal(&attempt)?)?;
    state.api.snapshot()
}
#[tauri::command]
pub(crate) fn close_capture_source(
    state: tauri::State<'_, NativeCaptureWorkspace>,
    attempt: String,
) -> Result<Value, String> {
    state.host.shutdown(ordinal(&attempt)?)?;
    state.api.snapshot()
}
#[tauri::command]
pub(crate) fn capture_workspace_operation(
    state: tauri::State<'_, NativeCaptureWorkspace>,
    operation: String,
    arguments: String,
) -> Result<Value, String> {
    if arguments.len() > 65536 {
        return Err("capture request too large".into());
    }
    let raw: Box<RawValue> = serde_json::from_str(&arguments).map_err(|e| e.to_string())?;
    state.api.call(&operation, &raw)
}
#[tauri::command]
pub(crate) fn get_capture_ai_access(
    state: tauri::State<'_, NativeCaptureWorkspace>,
) -> Result<Value, String> {
    state.ai_snapshot()
}
#[tauri::command]
pub(crate) fn enable_capture_ai_access(
    state: tauri::State<'_, NativeCaptureWorkspace>,
    virtual_owner: tauri::State<'_, crate::virtual_motor_workspace::NativeVirtualMotorWorkspace>,
) -> Result<Value, String> {
    let binary = crate::virtual_motor_workspace::automation_binary()?;
    let mut ai = state
        .ai
        .lock()
        .map_err(|_| "capture AI access unavailable")?;
    if ai.is_some() {
        return Err("capture AI access already enabled".into());
    }
    let bridge = DesktopBridge::start_with_capture(
        virtual_owner.automation_owner(),
        false,
        state.api.clone(),
        true,
    )?;
    *ai = Some((bridge, binary));
    drop(ai);
    state.ai_snapshot()
}
#[tauri::command]
pub(crate) fn disable_capture_ai_access(
    state: tauri::State<'_, NativeCaptureWorkspace>,
) -> Result<Value, String> {
    let mut ai = state
        .ai
        .lock()
        .map_err(|_| "capture AI access unavailable")?;
    if let Some((bridge, _)) = ai.as_mut() {
        bridge.close()?;
    }
    ai.take();
    drop(ai);
    state.ai_snapshot()
}
fn publish_definition(source: &str, destination: Option<PathBuf>) -> Result<Value, String> {
    let definition = parse_definition(source)?;
    let bytes = cansim_workspace_local::serialize_capture_workspace_json(&definition)?;
    let Some(path) = destination else {
        return Ok(json!({"outcome":"cancelled"}));
    };
    if !path.is_absolute() || path.extension().and_then(|v| v.to_str()) != Some("json") {
        return Err("choose a new absolute .json file".into());
    }
    let mut file =
        tempfile::NamedTempFile::new_in(path.parent().ok_or("missing destination parent")?)
            .map_err(|e| e.to_string())?;
    file.write_all(&bytes)
        .and_then(|()| file.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    file.persist_noclobber(&path).map_err(|e| {
        format!("Could not save a new workspace; existing files were not replaced: {e}")
    })?;
    Ok(json!({"outcome":"saved","path":path,"bytes":bytes.len()}))
}
static SAVING: AtomicBool = AtomicBool::new(false);
struct SaveGuard;
impl Drop for SaveGuard {
    fn drop(&mut self) {
        SAVING.store(false, Ordering::Release);
    }
}
#[tauri::command]
pub(crate) async fn save_capture_workspace_definition(
    window: tauri::WebviewWindow,
    document: String,
) -> Result<Value, String> {
    if SAVING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Err("capture workspace Save dialog already open".into());
    }
    let _guard = SaveGuard;
    // Validate the immutable document before opening a dialog; save never enables it.
    parse_definition(&document)?;
    let selected = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_title("Save a new capture workspace")
        .set_file_name("capture-workspace.json")
        .add_filter("Capture workspace", &["json"])
        .save_file()
        .await;
    tauri::async_runtime::spawn_blocking(move || {
        publish_definition(&document, selected.map(|s| s.path().to_owned()))
    })
    .await
    .map_err(|e| e.to_string())?
}
#[cfg(test)]
mod tests {
    use super::*;
    use cansim_application::*;
    use std::sync::Arc;
    use std::time::Duration;
    struct Never;
    impl CaptureSourceProvider for Never {
        fn start(
            &self,
            _: &CanChannelBinding,
            _: &ConnectionReservationRegistry,
            _: Duration,
        ) -> Result<BackgroundRxSessionV3Owner, String> {
            panic!("native configuration must not open hardware")
        }
    }
    const DOCUMENT: &str = include_str!("../../../../examples/capture-workspace/c5-receive.json");
    #[test]
    fn native_configuration_and_review_use_same_disabled_application_owner() {
        let host = CaptureWorkspaceHost::new(
            ConnectionReservationRegistry::new(1).unwrap(),
            Arc::new(Never),
        )
        .unwrap();
        let native = NativeCaptureWorkspace::from_host(host, std::env::temp_dir()).unwrap();
        let before = native.api.snapshot().unwrap();
        let scope: CaptureScopeDto = serde_json::from_value(before["scope"].clone()).unwrap();
        let loaded = native.configure(scope, DOCUMENT).unwrap();
        assert_eq!(loaded["grant"], "disabled");
        assert_eq!(loaded["definition"]["policy"], "read_only");
        assert!(loaded["attempt"].is_null());
        let scope: CaptureScopeDto = serde_json::from_value(loaded["scope"].clone()).unwrap();
        let def = parse_definition(DOCUMENT).unwrap();
        assert!(
            native
                .host
                .enable(scope.scope().unwrap(), &def, true)
                .is_err()
        );
        assert!(
            native
                .configure(scope, &DOCUMENT.replace("2000000", "1000000"))
                .is_err()
        );
    }
    #[test]
    fn native_snapshot_matches_frontend_contract_fixture() {
        let host = CaptureWorkspaceHost::new(
            ConnectionReservationRegistry::new(1).unwrap(),
            Arc::new(Never),
        )
        .unwrap();
        let native = NativeCaptureWorkspace::from_host(host, std::env::temp_dir()).unwrap();
        let scope = CaptureScopeDto::from(native.host.client().snapshot().unwrap().scope);
        let mut actual = native.configure(scope, DOCUMENT).unwrap();
        actual["scope"]["instance"] = json!("1"); // Process-local identity is not a fixture constant.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/capture-workspace-native.json");
        if std::env::var_os("CANSIM_UPDATE_CAPTURE_FIXTURE").is_some() {
            std::fs::write(&path, serde_json::to_string_pretty(&actual).unwrap() + "\n").unwrap();
        }
        let expected: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn definition_save_cancel_and_existing_file_never_claim_a_save() {
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            publish_definition(DOCUMENT, None).unwrap()["outcome"],
            "cancelled"
        );
        let path = directory.path().join("capture.json");
        assert_eq!(
            publish_definition(DOCUMENT, Some(path.clone())).unwrap()["outcome"],
            "saved"
        );
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(
            cansim_workspace_local::parse_capture_workspace_json(
                &bytes,
                &[&C5ReceiveSetupProvider]
            )
            .unwrap(),
            parse_definition(DOCUMENT).unwrap()
        );
        assert!(publish_definition(DOCUMENT, Some(path.clone())).is_err());
        assert_eq!(std::fs::read(path).unwrap(), bytes);
        assert!(publish_definition(DOCUMENT, Some(directory.path().join("bad.txt"))).is_err());
    }
}
