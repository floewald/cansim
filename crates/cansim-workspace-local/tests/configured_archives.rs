use cansim_workspace_local::{ConfiguredOperation, ConfiguredWorkspace};
use serde_json::Value;
use std::path::PathBuf;
fn directory() -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    loop {
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("configured-archive-{}-{n}", std::process::id()));
        match std::fs::create_dir(&path) {
            Ok(()) => return path,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("{e}"),
        }
    }
}
fn wait(owner: &ConfiguredWorkspace, id: &str) -> Value {
    for _ in 0..1000 {
        let status = owner.archive_job(id).unwrap();
        if status["phase"] != "running" {
            return status;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("archive job timeout");
}
#[test]
fn original_run_survives_restart_and_corrupt_or_pending_files_refuse() {
    let root = directory();
    let mut o = ConfiguredWorkspace::default();
    o.bind_archive_root(root.clone()).unwrap();
    let doc = include_str!("../../../examples/servo-workbench/body-can.bench.json");
    let start = o.start(&o.scope(), doc, None).unwrap();
    let id = start["sessionId"].as_str().unwrap();
    assert!(o.archive_save(&o.scope(), id).is_err());
    o.operate(
        &o.scope(),
        id,
        ConfiguredOperation::Send {
            node_id: "door_ecu".into(),
        },
    )
    .unwrap();
    let final_report = o.stop(&o.scope(), id).unwrap();
    let admitted = o.archive_save(&o.scope(), id).unwrap();
    let result = wait(&o, admitted["id"].as_str().unwrap());
    assert_eq!(result["phase"], "complete", "{result}");
    let recording = result["result"]["recording_id"].as_str().unwrap();
    let mut restarted = ConfiguredWorkspace::default();
    restarted.bind_archive_root(root.clone()).unwrap();
    let job = restarted.archive_list().unwrap();
    let list = wait(&restarted, job["id"].as_str().unwrap());
    assert_eq!(list["result"]["recordings"][0]["id"], recording);
    let job = restarted.archive_open(recording).unwrap();
    let opened = wait(&restarted, job["id"].as_str().unwrap());
    assert_eq!(
        opened["result"]["state"]["observations"],
        final_report["observations"]
    );
    assert_eq!(opened["result"]["document"], doc);
    let duplicate = o.archive_save(&o.scope(), id).unwrap();
    assert_eq!(
        wait(&o, duplicate["id"].as_str().unwrap())["phase"],
        "failed"
    );
    let file = root.join(format!("{recording}.cscr"));
    let bytes = std::fs::read(&file).unwrap();
    std::fs::write(&file, &bytes[..bytes.len() / 2]).unwrap();
    let job = restarted.archive_open(recording).unwrap();
    assert_eq!(
        wait(&restarted, job["id"].as_str().unwrap())["phase"],
        "failed"
    );
    std::fs::write(&file, bytes).unwrap();
    std::fs::write(root.join(format!("{recording}.pending")), b"incomplete").unwrap();
    let job = restarted.archive_open(recording).unwrap();
    assert_eq!(
        wait(&restarted, job["id"].as_str().unwrap())["phase"],
        "failed"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_storage_preserves_source_and_stale_save_cannot_target_replacement() {
    let root = directory();
    let parent = root;
    let root = parent.join("not-directory");
    std::fs::write(&root, b"not a directory").unwrap();
    let mut o = ConfiguredWorkspace::default();
    o.bind_archive_root(root.clone()).unwrap();
    let doc = include_str!("../../../examples/servo-workbench/body-can.bench.json");
    let start = o.start(&o.scope(), doc, None).unwrap();
    let id = start["sessionId"].as_str().unwrap();
    let prior = o.scope();
    let stopped = o.stop(&prior, id).unwrap();
    assert!(o.archive_save(&prior, id).is_err());
    assert!(o.archive_save(&o.scope(), "wrong run").is_err());
    let scope = o.scope();
    let job = o.archive_save(&scope, id).unwrap();
    assert_eq!(wait(&o, job["id"].as_str().unwrap())["phase"], "failed");
    assert_eq!(o.current().unwrap().unwrap()["state"], stopped);
    assert_eq!(o.scope().revision, scope.revision);
    o.start(&o.scope(), doc, None).unwrap();
    assert!(o.archive_save(&scope, id).is_err());
    std::fs::remove_dir_all(parent).unwrap();
}

#[test]
fn query_requires_completed_open_and_expired_receipts_cannot_retarget() {
    use cansim_workspace_local::{ConfiguredHistoryFilterDto, ConfiguredHistoryQueryDto};
    let root = directory();
    let mut o = ConfiguredWorkspace::default();
    o.bind_archive_root(root.clone()).unwrap();
    let start = o
        .start(
            &o.scope(),
            include_str!("../../../examples/servo-workbench/body-can.bench.json"),
            None,
        )
        .unwrap();
    let id = start["sessionId"].as_str().unwrap();
    o.stop(&o.scope(), id).unwrap();
    let save = o.archive_save(&o.scope(), id).unwrap();
    let saved = wait(&o, save["id"].as_str().unwrap());
    let mut q = ConfiguredHistoryQueryDto {
        job_id: save["id"].as_str().unwrap().into(),
        filter: ConfiguredHistoryFilterDto::default(),
        offset: 0,
        limit: 128,
    };
    assert!(o.archive_query(&q).unwrap_err().contains("completed open"));
    let job = o
        .archive_open(saved["result"]["recording_id"].as_str().unwrap())
        .unwrap();
    wait(&o, job["id"].as_str().unwrap());
    q.job_id = job["id"].as_str().unwrap().into();
    assert_eq!(o.archive_query(&q).unwrap()["matched"], 0);
    // File removal after Open cannot change the verified snapshot being queried.
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(o.archive_query(&q).unwrap()["matched"], 0);
    for _ in 0..16 {
        let j = o.archive_list().unwrap();
        wait(&o, j["id"].as_str().unwrap());
    }
    assert!(o.archive_query(&q).is_err());
}

#[test]
fn fd64_and_classic_round_trip_through_file_and_filtered_history() {
    use cansim_workspace_local::{ConfiguredHistoryFilterDto, ConfiguredHistoryQueryDto};
    use serde_json::json;
    let mut doc: Value = serde_json::from_str(include_str!(
        "../../../examples/servo-workbench/body-can.bench.json"
    ))
    .unwrap();
    doc["version"] = json!(4);
    doc["can_mode"] = json!("fd");
    doc["nodes"][0]["behavior"] = json!({"kind":"on_demand"});
    doc["nodes"][0]["message"]["data"] = json!((0..64).collect::<Vec<_>>());
    doc["nodes"][0]["message"]["fd"] = json!({"bit_rate_switch":true,"error_state_indicator":true});
    doc["nodes"][1]["behavior"] = json!({"kind":"receive_fd","trigger_can_id":769});
    doc["nodes"][2]["behavior"] = json!({"kind":"monitor"});
    let document = doc.to_string();
    let root = directory();
    let mut owner = ConfiguredWorkspace::default();
    owner.bind_archive_root(root.clone()).unwrap();
    let started = owner.start(&owner.scope(), &document, None).unwrap();
    let session = started["sessionId"].as_str().unwrap();
    owner
        .operate(
            &owner.scope(),
            session,
            ConfiguredOperation::Send {
                node_id: "door_ecu".into(),
            },
        )
        .unwrap();
    let report = owner.stop(&owner.scope(), session).unwrap();
    assert_eq!(report["format"], "cansim-configured-node-measurement-v2");
    assert_eq!(report["observations"][0]["dlc"], 15);
    assert_eq!(
        report["observations"][0]["data"].as_array().unwrap().len(),
        64
    );
    assert_eq!(
        report["observations"][0]["fd_flags"]["error_state_indicator"],
        true
    );
    assert_eq!(report["observations"][1]["frame_form"], "classic_data");
    let save = owner.archive_save(&owner.scope(), session).unwrap();
    let saved = wait(&owner, save["id"].as_str().unwrap());
    assert_eq!(saved["phase"], "complete", "{saved}");
    let open = owner
        .archive_open(saved["result"]["recording_id"].as_str().unwrap())
        .unwrap();
    let opened = wait(&owner, open["id"].as_str().unwrap());
    assert_eq!(opened["phase"], "complete", "{opened}");
    assert_eq!(
        opened["result"]["state"]["observations"],
        report["observations"]
    );
    let q = ConfiguredHistoryQueryDto {
        job_id: open["id"].as_str().unwrap().into(),
        filter: ConfiguredHistoryFilterDto {
            source: Some("door_ecu".into()),
            can_id: Some(769),
            ..Default::default()
        },
        offset: 0,
        limit: 10,
    };
    let page = owner.archive_query(&q).unwrap();
    assert_eq!(page["matched"], 1);
    assert_eq!(page["frame_profile"], "standard_classic_and_fd_data");
    assert_eq!(page["rows"][0]["data"], report["observations"][0]["data"]);
    assert_eq!(
        page["rows"][0]["fd_flags"],
        report["observations"][0]["fd_flags"]
    );
    assert_eq!(page["rows"][0]["dlc"], 15);
    // Recompute the envelope checksum so rejection exercises semantic validation.
    let file = root.join(format!(
        "{}.cscr",
        saved["result"]["recording_id"].as_str().unwrap()
    ));
    let original: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    for invalid in ["dlc", "flags", "length"] {
        let mut envelope = original.clone();
        let mut payload: Value =
            serde_json::from_str(envelope["payload"].as_str().unwrap()).unwrap();
        let row = &mut payload["state"]["observations"][0];
        match invalid {
            "dlc" => row["dlc"] = json!(14),
            "flags" => row["fd_flags"]["bit_rate_switch"] = json!("true"),
            _ => row["data"] = json!(vec![0; 9]),
        }
        let payload = payload.to_string();
        envelope["sha256"] = json!(cansim_workspace_local::configured_document_sha256(
            payload.as_bytes()
        ));
        envelope["payload"] = json!(payload);
        std::fs::write(&file, envelope.to_string()).unwrap();
        let reopened = owner
            .archive_open(saved["result"]["recording_id"].as_str().unwrap())
            .unwrap();
        assert_eq!(
            wait(&owner, reopened["id"].as_str().unwrap())["phase"],
            "failed",
            "{invalid}"
        );
    }
    std::fs::remove_dir_all(root).unwrap();
}
