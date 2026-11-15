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
