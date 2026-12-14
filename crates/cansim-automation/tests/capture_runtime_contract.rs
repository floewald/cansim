use cansim_application::*;
use cansim_automation::{CaptureApi, DesktopBridge, McpServer};
use cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin;
use serde_json::{Value, json};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
struct Never(Arc<AtomicUsize>);
impl CaptureSourceProvider for Never {
    fn start(
        &self,
        _: &CanChannelBinding,
        _: &ConnectionReservationRegistry,
        _: Duration,
    ) -> Result<BackgroundRxSessionV3Owner, String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Err("fixture refuses physical open".into())
    }
}
fn rpc(server: &mut McpServer, id: u64, name: &str, args: Value) -> Value {
    server.handle_line(json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}}).to_string().as_bytes()).unwrap()
}
fn ready(s: &mut McpServer) {
    assert!(s.handle_line(br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#).unwrap().get("result").is_some());
    s.handle_line(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
}
#[test]
fn physical_flag_and_virtual_control_never_invent_host_capability_or_workspace_grant() {
    let virtual_owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let calls = Arc::new(AtomicUsize::new(0));
    let host = CaptureWorkspaceHost::new(
        ConnectionReservationRegistry::new(1).unwrap(),
        Arc::new(Never(calls.clone())),
    )
    .unwrap();
    let local = host.client();
    let root = std::env::temp_dir().join("cansim-capture-api-test");
    let api = CaptureApi::new(
        local.clone(),
        root,
        RxSessionV3ArchiveOrigin::SyntheticCFixture,
    )
    .unwrap();
    let mut legacy = DesktopBridge::start(virtual_owner.clone(), true).unwrap();
    let mut flags =
        McpServer::attach_with_capture(&legacy.endpoint(), legacy.token(), true, true).unwrap();
    ready(&mut flags);
    assert!(
        rpc(&mut flags, 2, "cansim_capture_start", json!({}))
            .get("error")
            .is_some()
    );
    assert!(
        rpc(&mut flags, 20, "cansim_capture_start_recorded", json!({}))
            .get("error")
            .is_some()
    );
    legacy.close().unwrap();
    // A client opt-in cannot widen an attached host's read-only capture scope.
    let mut passive =
        DesktopBridge::start_with_capture(virtual_owner.clone(), true, api.clone(), false).unwrap();
    let mut widened =
        McpServer::attach_with_capture(&passive.endpoint(), passive.token(), true, true).unwrap();
    ready(&mut widened);
    assert!(
        rpc(&mut widened, 2, "cansim_capture_status", json!({}))["result"]["structuredContent"]
            .is_object()
    );
    assert!(
        rpc(&mut widened, 3, "cansim_capture_start", json!({}))
            .get("error")
            .is_some()
    );
    assert!(
        rpc(&mut widened, 30, "cansim_capture_start_recorded", json!({}))
            .get("error")
            .is_some()
    );
    passive.close().unwrap();
    let mut bridge = DesktopBridge::start_with_capture(virtual_owner, false, api, true).unwrap();
    let mut readonly = McpServer::attach(&bridge.endpoint(), bridge.token(), true).unwrap();
    ready(&mut readonly);
    assert!(rpc(&mut readonly,2,"cansim_capture_status",json!({}))["result"]["structuredContent"]["definition"].is_null());
    assert!(
        rpc(&mut readonly, 3, "cansim_capture_start", json!({}))
            .get("error")
            .is_some()
    );
    assert!(
        rpc(
            &mut readonly,
            30,
            "cansim_capture_start_recorded",
            json!({})
        )
        .get("error")
        .is_some()
    );
    let mut physical =
        McpServer::attach_with_capture(&bridge.endpoint(), bridge.token(), false, true).unwrap();
    ready(&mut physical);
    let definition = cansim_workspace_local::parse_capture_workspace_json(
        include_bytes!("../../../examples/capture-workspace/c5-receive.json"),
        &[&cansim_esp32_serial::C5ReceiveSetupProvider],
    )
    .unwrap();
    let loaded = host
        .install(local.snapshot().unwrap().scope, Some(definition))
        .unwrap();
    let snap = cansim_automation::capture_snapshot_json(&loaded);
    let start = json!({"scope":snap["scope"],"target":snap["definition"]["target"],"attempt":snap["next_attempt"],"lifetime_ms":1000});
    let mut recorded = start.clone();
    recorded["max_bytes"] = json!(4096);
    assert_eq!(
        rpc(&mut physical, 20, "cansim_capture_start_recorded", recorded)["result"]["isError"],
        true
    );
    assert_eq!(
        rpc(&mut physical, 2, "cansim_capture_start", start)["result"]["isError"],
        true
    );
    assert!(
        rpc(&mut physical, 3, "cansim_capture_enable", json!({}))
            .get("error")
            .is_some()
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    bridge.close().unwrap();
}
