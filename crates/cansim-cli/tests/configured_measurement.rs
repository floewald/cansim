use std::process::Command;
#[test]
fn cli_runs_the_real_engine_and_rejects_invalid_operations() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/servo-workbench/body-can.bench.json");
    let path = std::env::temp_dir().join(format!("cansim-measurement-{}.json", std::process::id()));
    std::fs::write(
        &path,
        r#"[{"kind":"send","nodeId":"door_ecu"},{"kind":"advance","deltaMs":1}]"#,
    )
    .unwrap();
    let execute = || {
        Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
            .args(["run", "configured-measurement", "--input"])
            .arg(&root)
            .arg("--operations")
            .arg(&path)
            .output()
            .unwrap()
    };
    let output = execute();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    use sha2::{Digest, Sha256};
    assert_eq!(
        report["document_sha256"],
        format!("{:x}", Sha256::digest(std::fs::read(&root).unwrap()))
    );
    assert_eq!(report["running"], false);
    assert_eq!(report["observations"][0]["source"], "door_ecu");
    std::fs::write(&path, r#"[{"kind":"send","nodeId":"missing"}]"#).unwrap();
    let output = execute();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let invalid = Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
        .args([
            "run",
            "configured-measurement",
            "--input",
            "x",
            "--input",
            "y",
        ])
        .output()
        .unwrap();
    assert_eq!(invalid.status.code(), Some(2));
    assert!(invalid.stdout.is_empty());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn cli_exposes_acceptance_and_replay_decisions_linked_to_raw_frames() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/servo-workbench/body-can-authenticated.bench.json");
    let path = std::env::temp_dir().join(format!(
        "cansim-auth-operations-{}.json",
        std::process::id()
    ));
    std::fs::write(
        &path,
        r#"[{"kind":"send","nodeId":"lock_switch"},{"kind":"send","nodeId":"lock_switch"}]"#,
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
        .args(["run", "configured-measurement", "--input"])
        .arg(root)
        .arg("--operations")
        .arg(&path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["decisions"].as_array().unwrap().len(), 2);
    assert_eq!(
        report["decisions"][0]["input_sequence"],
        report["observations"][0]["sequence"]
    );
    assert_eq!(
        report["decisions"][1]["last_accepted_sequence"],
        report["observations"][0]["sequence"]
    );
    assert_ne!(
        report["decisions"][0]["verdict"],
        report["decisions"][1]["verdict"]
    );
    assert_eq!(report["observations"].as_array().unwrap().len(), 3);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn portable_folder_emits_named_signal_linked_to_original_reply() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/door-project");
    let ops = std::env::temp_dir().join(format!("cansim-portable-ops-{}.json", std::process::id()));
    std::fs::write(&ops, r#"[{"kind":"send","nodeId":"lock_switch"}]"#).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
        .args(["run", "configured-measurement", "--input"])
        .arg(root)
        .arg("--operations")
        .arg(&ops)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let sample = &report["project"]["signal_samples"][0];
    assert_eq!(sample["message"], "Door");
    assert_eq!(sample["signal"], "LockState");
    assert_eq!(sample["data"], serde_json::json!([2, 0]));
    assert_eq!(sample["sequence"], report["observations"][1]["sequence"]);
    assert_eq!(sample["arxml_sha256"], report["project"]["arxml_sha256"]);
    std::fs::remove_file(ops).unwrap();
}
