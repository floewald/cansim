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

#[test]
fn attached_archive_jobs_save_native_stop_and_reopen_original_evidence() {
    let root = std::env::temp_dir().join(format!(
        "configured-mcp-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let owner = Arc::new(Mutex::new(ConfiguredWorkspace::default()));
    let (stopped, id, scope) = {
        let mut o = owner.lock().unwrap();
        o.bind_archive_root(root.clone()).unwrap();
        let scope = o.scope();
        let start = o.start(&scope, DOC, None).unwrap();
        let id = start["sessionId"].as_str().unwrap().to_owned();
        let scope = o.scope();
        o.operate(
            &scope,
            &id,
            ConfiguredOperation::Send {
                node_id: "door_ecu".into(),
            },
        )
        .unwrap();
        for _ in 0..140 {
            let scope = o.scope();
            o.operate(
                &scope,
                &id,
                ConfiguredOperation::Send {
                    node_id: "door_ecu".into(),
                },
            )
            .unwrap();
        }
        let scope = o.scope();
        let stopped = o.stop(&scope, &id).unwrap();
        (stopped, id, o.scope())
    };
    let motor = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
    let mut bridge =
        DesktopBridge::start_with_configured(motor.clone(), true, owner.clone()).unwrap();
    let mut client = DesktopClient::connect(&bridge.endpoint(), bridge.token()).unwrap();
    fn completed(client: &mut DesktopClient, admitted: Value) -> Value {
        assert_eq!(admitted["isError"], false, "{admitted}");
        let id = &admitted["structuredContent"]["id"];
        for _ in 0..1000 {
            let r = call(
                client,
                "cansim_configured_archive_job",
                json!({"job_id":id}),
            );
            assert_eq!(r["isError"], false, "{r}");
            if r["structuredContent"]["phase"] != "running" {
                assert_eq!(r["structuredContent"]["phase"], "complete", "{r}");
                return r["structuredContent"]["result"].clone();
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        panic!("job timeout")
    }
    let admitted = call(
        &mut client,
        "cansim_configured_archive_save",
        json!({"scope":scope,"session_id":id}),
    );
    let saved = completed(&mut client, admitted);
    bridge.close().unwrap();
    let mut readonly = DesktopBridge::start_with_configured(motor, false, owner.clone()).unwrap();
    let mut client = DesktopClient::connect(&readonly.endpoint(), readonly.token()).unwrap();
    assert!(
        client
            .call_tool(
                "cansim_configured_archive_save",
                &serde_json::value::to_raw_value(&json!({"scope":scope,"session_id":id})).unwrap()
            )
            .is_err()
    );
    let admitted = call(
        &mut client,
        "cansim_configured_archive_open",
        json!({"recording_id":saved["recording_id"]}),
    );
    let open_job = admitted["structuredContent"]["id"].clone();
    let opened = completed(&mut client, admitted);
    assert_eq!(
        opened["state"]["observations"].as_array().unwrap().len(),
        128
    );
    let page = call(
        &mut client,
        "cansim_configured_archive_page",
        json!({"job_id":open_job,"field":"observations","offset":0,"limit":128}),
    );
    assert_eq!(page["isError"], false, "{page}");
    assert_eq!(
        page["structuredContent"]["rows"][0],
        stopped["observations"][0]
    );
    assert_eq!(
        page["structuredContent"]["retained"],
        stopped["observations"].as_array().unwrap().len()
    );
    let decisions = call(
        &mut client,
        "cansim_configured_archive_page",
        json!({"job_id":open_job,"field":"decisions","offset":0,"limit":128}),
    );
    assert_eq!(decisions["isError"], false, "{decisions}");
    let wrong = call(
        &mut client,
        "cansim_configured_archive_page",
        json!({"job_id":"foreign","field":"observations","offset":0,"limit":128}),
    );
    assert_eq!(wrong["isError"], true);
    let filters = json!({"source":"door_ecu","from_ns":"0","to_ns":"0"});
    let query = json!({"job_id":open_job,"filter":filters,"offset":0,"limit":128});
    {
        let mut o = owner.lock().unwrap();
        let scope = o.scope();
        o.start(&scope, DOC, None).unwrap();
    }
    let before = owner.lock().unwrap().inspect().unwrap();
    let filtered = call(
        &mut client,
        "cansim_configured_archive_query",
        query.clone(),
    );
    assert_eq!(filtered["isError"], false, "{filtered}");
    let native = owner
        .lock()
        .unwrap()
        .archive_query(&serde_json::from_value(query.clone()).unwrap())
        .unwrap();
    assert_eq!(filtered["structuredContent"], native);
    assert_eq!(
        native["rows"][0]["sequence"],
        stopped["observations"][0]["sequence"]
            .as_u64()
            .unwrap()
            .to_string()
    );
    assert_eq!(native["matched"], 141);
    let guide = call(&mut client, "cansim_workflow_guide", json!({}));
    let flow = guide["structuredContent"]["workflows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == "configured_history")
        .unwrap();
    assert_eq!(flow["available"], true);
    let mut example = flow["example"]["arguments"].clone();
    example["job_id"] = open_job.clone();
    let example_report = call(
        &mut client,
        flow["example"]["tool"].as_str().unwrap(),
        example,
    );
    assert_eq!(example_report["isError"], false, "{example_report}");
    assert_eq!(example_report["structuredContent"]["matched"], 141);

    let tail = call(&mut client, "cansim_configured_archive_query", {
        let mut q = query.clone();
        q["offset"] = json!(128);
        q
    });
    assert_eq!(
        tail["structuredContent"]["rows"].as_array().unwrap().len(),
        13
    );
    assert_eq!(tail["structuredContent"]["has_more"], false);
    for patch in [
        json!({"filter":{"source":"absent"}}),
        json!({"filter":{"can_id":2047}}),
    ] {
        let mut q = query.clone();
        q["filter"] = patch["filter"].clone();
        let empty = call(&mut client, "cansim_configured_archive_query", q);
        assert_eq!(empty["structuredContent"]["matched"], 0);
    }
    for (key, val) in [
        ("job_id", json!("foreign")),
        ("limit", json!(129)),
        ("offset", json!(142)),
        ("filter", json!({"from_ns":"1","to_ns":"0"})),
        ("filter", json!({"from_ns":1})),
        ("filter", json!({"can_id":2048})),
        ("filter", json!({"extra":true})),
    ] {
        let mut invalid = query.clone();
        invalid[key] = val;
        assert_eq!(
            call(&mut client, "cansim_configured_archive_query", invalid)["isError"],
            true
        );
    }
    assert_eq!(owner.lock().unwrap().inspect().unwrap(), before);
    assert_eq!(opened["document"], DOC);
    assert_eq!(opened["historical"], true);
    assert_eq!(
        owner.lock().unwrap().current().unwrap().unwrap()["state"],
        before["current"]["state"]
    );
    let invalid = call(
        &mut client,
        "cansim_configured_archive_open",
        json!({"recording_id":saved["recording_id"],"path":"/tmp/other"}),
    );
    assert_eq!(invalid["isError"], true);
    readonly.close().unwrap();
    assert!(
        client
            .call_tool(
                "cansim_configured_archive_query",
                &serde_json::value::to_raw_value(&query).unwrap()
            )
            .is_err()
    );
    std::fs::remove_dir_all(root).unwrap();
}
