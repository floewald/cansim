//! Windows delivery sets CANSIM_TEST_PACKAGED_AUTOMATION to the extracted EXE.
//! Otherwise exercise Cargo's actual executable with the identical composition.
use cansim_application::BackgroundVirtualWorkspace;
use cansim_automation::DesktopBridge;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

struct Peer {
    child: Child,
    input: ChildStdin,
    replies: mpsc::Receiver<String>,
    id: u64,
}
impl Peer {
    fn attach(bridge: &DesktopBridge, control: bool) -> Self {
        let binary = std::env::var_os("CANSIM_TEST_PACKAGED_AUTOMATION")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_cansim-automation").into());
        let mut command = Command::new(binary);
        command
            .args(["--desktop-endpoint", &bridge.endpoint()])
            .env("CANSIM_DESKTOP_TOKEN", bridge.token())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if control {
            command.arg("--allow-virtual-control");
        }
        let mut child = command.spawn().unwrap();
        let input = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        let (sender, replies) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let mut peer = Self {
            child,
            input,
            replies,
            id: 0,
        };
        let initialized = peer.request(
            "initialize",
            json!({"protocolVersion":"2025-11-25",
            "capabilities":{},"clientInfo":{"name":"packaged-shared-test","version":"1"}}),
        );
        assert!(initialized.get("error").is_none());
        writeln!(
            peer.input,
            "{}",
            json!({"jsonrpc":"2.0","method":"notifications/initialized"})
        )
        .unwrap();
        peer.input.flush().unwrap();
        peer
    }
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        writeln!(
            self.input,
            "{}",
            json!({"jsonrpc":"2.0","id":self.id,"method":method,"params":params})
        )
        .unwrap();
        self.input.flush().unwrap();
        let line = self
            .replies
            .recv_timeout(Duration::from_secs(10))
            .expect("bounded stdio reply");
        let result: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(result["id"], self.id);
        result
    }
    fn tool(&mut self, name: &str, arguments: Value) -> Value {
        self.request("tools/call", json!({"name":name,"arguments":arguments}))
    }
}
impl Drop for Peer {
    fn drop(&mut self) {
        // Only this test's child, never a desktop process or hardware owner.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn executable_attaches_to_same_owner_intersects_grants_and_obeys_revocation() {
    for (desktop_control, client_control) in [(false, true), (true, false), (true, true)] {
        let owner = Arc::new(Mutex::new(BackgroundVirtualWorkspace::default()));
        let definition = cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
            "../../../examples/motor-workspace/bench.workspace.json"
        ))
        .unwrap();
        owner.lock().unwrap().open(definition, Some(0)).unwrap();
        let mut bridge = DesktopBridge::start(owner.clone(), desktop_control).unwrap();
        let mut peer = Peer::attach(&bridge, client_control);
        let inspected = peer.tool("cansim_session_inspect", json!({}));
        let snapshot = &inspected["result"]["structuredContent"];
        assert_eq!(snapshot["instance_id"], owner.lock().unwrap().instance_id());
        assert_eq!(snapshot["revision"], "1");
        let allowed = desktop_control && client_control;
        let listed = peer.request("tools/list", json!({}));
        assert_eq!(
            listed["result"]["tools"]
                .as_array()
                .unwrap()
                .iter()
                .any(|tool| tool["name"] == "cansim_virtual_start"),
            allowed
        );
        let started = peer.tool(
            "cansim_virtual_start",
            json!({
                "session_token":snapshot["session_token"], "expected_revision":"1"
            }),
        );
        if allowed {
            assert_eq!(started["result"]["isError"], false);
            assert_eq!(owner.lock().unwrap().revision(), 2);
        } else {
            assert!(started.get("error").is_some() || started["result"]["isError"] == true);
            assert_eq!(owner.lock().unwrap().revision(), 1);
        }
        bridge.close().unwrap();
        let revoked = peer.tool("cansim_session_inspect", json!({}));
        assert!(revoked.get("error").is_some() || revoked["result"]["isError"] == true);
        drop(peer);
        // Revocation/detach cannot replace or silently stop the desktop's run.
        assert_eq!(
            owner.lock().unwrap().revision(),
            if allowed { 2 } else { 1 }
        );
    }
}
