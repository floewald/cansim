use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc,
    time::Duration,
};

const PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };

struct Peer {
    child: Child,
    input: Option<ChildStdin>,
    output: mpsc::Receiver<String>,
    next: u64,
}
impl Peer {
    fn new(args: &[&str]) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_cansim-automation"))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        let (tx, output) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                if tx.send(line.unwrap()).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            input: Some(input),
            output,
            next: 0,
        }
    }
    fn send(&mut self, value: Value) {
        writeln!(self.input.as_mut().unwrap(), "{value}").unwrap();
        self.input.as_mut().unwrap().flush().unwrap();
    }
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        self.send(json!({"jsonrpc":"2.0","id":self.next,"method":method,"params":params}));
        let line = self.output.recv_timeout(Duration::from_secs(10)).unwrap_or_else(|error| {
            // Keep the failing boundary identifiable without logging documents,
            // credentials, or turning a timeout into an automatic retry.
            panic!("bounded server response: {error:?}; method={method}; id={}; child_pid={}; child_status={:?}", self.next, self.child.id(), self.child.try_wait());
        });
        let value: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(value["id"], self.next);
        value
    }
    fn init(&mut self) {
        let reply = self.request("initialize", json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"composition","version":"1"}}));
        assert_eq!(reply["result"]["protocolVersion"], "2025-11-25");
        self.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
    }
    fn tool(&mut self, name: &str, args: Value) -> Value {
        let reply = self.request("tools/call", json!({"name":name,"arguments":args}));
        assert!(reply.get("error").is_none(), "{reply}");
        reply["result"].clone()
    }
    fn finish(&mut self) {
        self.input.take();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "server failed to exit at EOF"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
impl Drop for Peer {
    fn drop(&mut self) {
        // Only this test's child. Never inspect or terminate a serial owner.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn matrix_inspection_works_in_read_only_standalone_stdio() {
    let mut peer = Peer::new(&[]);
    peer.init();
    let before = peer.tool("cansim_session_inspect", json!({}));
    let xml = include_str!("../../../examples/arxml/virtual-servo.arxml");
    let matrix = peer.tool("cansim_arxml_matrix_inspect", json!({"document":xml}));
    assert_eq!(matrix["isError"], false);
    assert_eq!(
        matrix["structuredContent"]["profile"],
        "cansim-arxml-can-v1"
    );
    assert_eq!(
        matrix["structuredContent"]["channel"]["path"],
        "/Clusters/VirtualServo/VirtualCAN"
    );
    assert_eq!(peer.tool("cansim_session_inspect", json!({})), before);
    peer.finish();
}

#[test]
fn arxml_example_is_selectable_and_decodable_through_real_stdio() {
    let mut peer = Peer::new(&["--allow-virtual-control"]);
    peer.init();
    let state = peer.tool("cansim_session_inspect", json!({}))["structuredContent"].clone();
    let selection = peer.tool("cansim_arxml_inspect", json!({}))["structuredContent"].clone();
    let xml = include_str!("../../../examples/arxml/virtual-servo.arxml");
    let selected = peer.tool("cansim_arxml_select", json!({"document":xml,"session_token":state["session_token"],"expected_revision":state["revision"],"expected_selection_revision":selection["selection_revision"]}));
    assert_eq!(selected["isError"], false);
    assert_eq!(selected["structuredContent"]["selection_revision"], "1");
    let decoded = peer.tool("cansim_arxml_decode", json!({}));
    assert_eq!(
        decoded["structuredContent"]["definition_digest"],
        selected["structuredContent"]["digest"]
    );
    assert_eq!(
        decoded["structuredContent"]["session_token"],
        state["session_token"]
    );
    peer.finish();
}

#[test]
fn generated_cyclic_workspace_through_real_stdio_preserves_raw_linked_evidence() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let directory = std::env::temp_dir().join(format!(
        "cansim-mcp-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&directory).unwrap();
    let generated = directory.join("workspace.json");
    let status = Command::new(PYTHON)
        .arg(root.join("examples/motor-workspace/generate.py"))
        .arg("--workspace")
        .arg(root.join("examples/motor-workspace/cyclic"))
        .arg("--output")
        .arg(&generated)
        .output()
        .unwrap();
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    let document = std::fs::read_to_string(&generated).unwrap();
    let mut peer = Peer::new(&["--allow-virtual-control"]);
    peer.init();
    let initial = peer.tool("cansim_session_inspect", json!({}))["structuredContent"].clone();
    assert_eq!(
        peer.tool("cansim_workspace_validate", json!({"document":document}))["structuredContent"]["valid"],
        true
    );
    assert_eq!(
        initial,
        peer.tool("cansim_session_inspect", json!({}))["structuredContent"]
    );
    let opened = peer.tool("cansim_workspace_open", json!({"document":document}));
    let token = opened["structuredContent"]["session_token"].clone();
    assert_ne!(token, initial["session_token"]);
    assert_eq!(
        peer.tool("cansim_virtual_start", json!({"session_token":token}))["isError"],
        false
    );
    peer.tool(
        "cansim_virtual_action",
        json!({"session_token":token,"action_id":"high"}),
    );
    let result = peer.tool(
        "cansim_virtual_advance",
        json!({"session_token":token,"delta_ms":100}),
    );
    assert_eq!(result["isError"], false);
    let state = &result["structuredContent"];
    assert_eq!(state["virtual_time_ns"], "100000000");
    assert_eq!(state["transmitted_commands"], "5");
    assert_eq!(state["latest_status"]["actual_ticks"], 8);
    assert_eq!(state["latest_status"]["target_ticks"], 600);
    let rows = state["observations"].as_array().unwrap();
    let commands: Vec<_> = rows
        .iter()
        .filter(|row| row["identifier"] == 0x100)
        .collect();
    assert_eq!(commands.len(), 5);
    for (index, command) in commands.iter().enumerate() {
        assert_eq!(command["at_ns"], ((index + 1) * 20_000_000).to_string());
        assert_eq!(command["data"], json!([88, 2, 1]));
        assert_eq!(command["extended"], false);
    }
    assert!(rows.iter().any(
        |row| row["sequence"] == state["latest_status"]["raw_sequence"]
            && row["at_ns"] == state["latest_status"]["at_ns"]
    ));
    let parsed_text: Value =
        serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(parsed_text, *state);
    // Invalid definition does not replace the running original evidence.
    assert_eq!(
        peer.tool("cansim_workspace_open", json!({"document":"{}"}))["isError"],
        true
    );
    assert_eq!(
        *state,
        peer.tool("cansim_session_inspect", json!({}))["structuredContent"]
    );
    peer.send(
        json!({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":999}}),
    );
    assert_eq!(
        *state,
        peer.tool("cansim_session_inspect", json!({}))["structuredContent"]
    );
    let stopped = peer.tool("cansim_virtual_stop", json!({"session_token":token}));
    assert_eq!(stopped["structuredContent"]["phase"], "stopped");
    assert_eq!(
        peer.tool(
            "cansim_virtual_advance",
            json!({"session_token":token,"delta_ms":1})
        )["isError"],
        true
    );
    peer.finish();
    // Remove only this test's two explicitly created paths.
    std::fs::remove_file(generated).unwrap();
    std::fs::remove_dir(directory).unwrap();
}

#[test]
fn launch_selected_file_is_read_only_and_no_client_file_tool_exists() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workspace = root.join("examples/motor-workspace/bench.workspace.json");
    let mut peer = Peer::new(&["--workspace", workspace.to_str().unwrap()]);
    peer.init();
    let listed = peer.request("tools/list", json!({}));
    assert_eq!(listed["result"]["tools"].as_array().unwrap().len(), 19);
    let inspected = peer.tool("cansim_session_inspect", json!({}));
    assert_eq!(inspected["structuredContent"]["phase"], "ready");
    assert_eq!(inspected["structuredContent"]["total_observations"], "0");
    peer.finish();
    for args in [
        ["--allow-virtual-control", "--allow-virtual-control"],
        ["--port", "/dev/never-open"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_cansim-automation"))
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn desktop_launch_refuses_missing_credential_conflicts_and_unavailable_attachment() {
    for args in [
        vec!["--desktop-endpoint", "127.0.0.1:1"],
        vec![
            "--desktop-endpoint",
            "127.0.0.1:1",
            "--workspace",
            "/never/read-this.json",
        ],
        vec![
            "--desktop-endpoint",
            "127.0.0.1:1",
            "--desktop-endpoint",
            "127.0.0.1:2",
        ],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_cansim-automation"))
            .env_remove("CANSIM_DESKTOP_TOKEN")
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(
            output.stdout.is_empty(),
            "failed attachment cannot start a standalone protocol server"
        );
    }
    // A syntactically valid secret must not leak through startup failure.
    let secret = "f".repeat(64);
    let output = Command::new(env!("CARGO_BIN_EXE_cansim-automation"))
        .args(["--desktop-endpoint", "127.0.0.1:1"])
        .env("CANSIM_DESKTOP_TOKEN", &secret)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&output.stderr).contains(&secret));
}
