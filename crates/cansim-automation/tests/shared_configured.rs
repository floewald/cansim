use cansim_application::SharedVirtualWorkspace;
use cansim_automation::{DesktopBridge, DesktopClient};
use cansim_workspace_local::{ConfiguredOperation, ConfiguredWorkspace};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
};
const DOC: &str = include_str!("../../../examples/servo-workbench/body-can.bench.json");
fn call(client: &mut DesktopClient, name: &str, args: Value) -> Value {
    client
        .call_tool(name, &serde_json::value::to_raw_value(&args).unwrap())
        .unwrap()
}
#[test]
fn actual_stdio_attachment_and_native_share_exact_run_and_revoke() {
    let owner = Arc::new(Mutex::new(ConfiguredWorkspace::default()));
    let motor = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge = DesktopBridge::start_with_configured(motor, true, owner.clone()).unwrap();
    let start = {
        let mut o = owner.lock().unwrap();
        let scope = o.scope();
        o.start(&scope, DOC, None).unwrap()
    };
    let id = start["sessionId"].as_str().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cansim-automation"))
        .args([
            "--desktop-endpoint",
            &bridge.endpoint(),
            "--allow-virtual-control",
        ])
        .env("CANSIM_DESKTOP_TOKEN", bridge.token())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    fn request(input: &mut impl Write, output: &mut impl BufRead, value: Value) -> Value {
        writeln!(input, "{value}").unwrap();
        input.flush().unwrap();
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }
    let r = request(
        &mut input,
        &mut output,
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"configured-contract","version":"1"}}}),
    );
    assert!(r["result"].is_object(), "{r}");
    writeln!(
        input,
        "{}",
        json!({"jsonrpc":"2.0","method":"notifications/initialized"})
    )
    .unwrap();
    let r = request(
        &mut input,
        &mut output,
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"cansim_configured_operate","arguments":{"scope":start["state"]["scope"],"session_id":id,"operation":{"kind":"send","nodeId":"door_ecu"}}}}),
    );
    assert_eq!(r["result"]["isError"], false, "{r}");
    let native = owner.lock().unwrap().get(id).unwrap();
    assert_eq!(
        r["result"]["structuredContent"]["observations"],
        native["observations"]
    );
    assert_eq!(r["result"]["structuredContent"]["scope"], native["scope"]);
    {
        let mut o = owner.lock().unwrap();
        let scope = o.scope();
        o.operate(&scope, id, ConfiguredOperation::Advance { delta_ms: 100 })
            .unwrap();
    }
    let r = request(
        &mut input,
        &mut output,
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"cansim_configured_inspect","arguments":{}}}),
    );
    assert_eq!(
        r["result"]["structuredContent"]["current"]["state"]["time_ms"],
        100
    );
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let stale = call(
        &mut client,
        "cansim_configured_operate",
        json!({"scope":start["state"]["scope"],"session_id":id,"operation":{"kind":"advance","deltaMs":1}}),
    );
    assert_eq!(stale["isError"], true);
    drop(input);
    assert!(child.wait().unwrap().success());
    assert!(
        owner.lock().unwrap().get(id).unwrap()["running"]
            .as_bool()
            .unwrap()
    );
    bridge.close().unwrap();
    assert!(
        client
            .call_tool(
                "cansim_configured_inspect",
                &serde_json::value::to_raw_value(&json!({})).unwrap()
            )
            .is_err()
    );
    assert!(
        owner.lock().unwrap().get(id).unwrap()["running"]
            .as_bool()
            .unwrap()
    );
}
#[test]
fn readonly_cannot_mutate_and_same_revision_race_has_one_winner() {
    let owner = Arc::new(Mutex::new(ConfiguredWorkspace::default()));
    let motor = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut readonly =
        DesktopBridge::start_with_configured(motor.clone(), false, owner.clone()).unwrap();
    let mut client = DesktopClient::connect(&readonly.endpoint(), readonly.token()).unwrap();
    let before = call(&mut client, "cansim_configured_inspect", json!({}));
    assert!(
        client
            .call_tool(
                "cansim_configured_start",
                &serde_json::value::to_raw_value(
                    &json!({"scope":before["structuredContent"]["scope"],"document":DOC})
                )
                .unwrap()
            )
            .is_err()
    );
    assert!(owner.lock().unwrap().current().unwrap().is_none());
    readonly.close().unwrap();
    let mut bridge = DesktopBridge::start_with_configured(motor, true, owner.clone()).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    let started = call(
        &mut client,
        "cansim_configured_start",
        json!({"scope":owner.lock().unwrap().scope(),"document":DOC}),
    );
    assert_eq!(started["isError"], false, "{started}");
    let id = started["structuredContent"]["sessionId"]
        .as_str()
        .unwrap()
        .to_owned();
    let scope = owner.lock().unwrap().scope();
    let barrier = Arc::new(std::sync::Barrier::new(3));
    let jobs: Vec<_> = (0..2)
        .map(|_| {
            let o = owner.clone();
            let b = barrier.clone();
            let scope = scope.clone();
            let id = id.clone();
            std::thread::spawn(move || {
                b.wait();
                o.lock()
                    .unwrap()
                    .operate(&scope, &id, ConfiguredOperation::Advance { delta_ms: 1 })
                    .is_ok()
            })
        })
        .collect();
    barrier.wait();
    assert_eq!(
        jobs.into_iter()
            .map(|j| usize::from(j.join().unwrap()))
            .sum::<usize>(),
        1
    );
    assert_eq!(owner.lock().unwrap().get(&id).unwrap()["time_ms"], 1);
    let current = call(&mut client, "cansim_configured_inspect", json!({}));
    let stopped = call(
        &mut client,
        "cansim_configured_stop",
        json!({"scope":current["structuredContent"]["scope"],"session_id":id}),
    );
    assert_eq!(stopped["structuredContent"]["running"], false);
    assert_eq!(
        owner.lock().unwrap().current().unwrap().unwrap()["state"]["running"],
        false
    );
    bridge.close().unwrap();
}
