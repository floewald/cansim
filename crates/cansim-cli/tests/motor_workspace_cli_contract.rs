use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
};

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "cansim-workspace-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn cli(path: &Path, operation: &str, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
        .args(["workspace", operation, "--input"])
        .arg(path)
        .args(extra)
        .output()
        .unwrap()
}
fn definition() -> Value {
    json!({"version":1, "profile":"motor-target-v1", "mode":"virtual",
        "name":"Motor bench", "status_period_ms":20,
        "actions":[{"id":"direction_1", "target_ticks":750},
                   {"id":"direction_2", "target_ticks":250}]})
}

#[test]
fn native_saved_workspace_runs_without_python_and_emits_linked_virtual_evidence() {
    let temp = Directory::new();
    let path = temp.0.join("workspace.json");
    std::fs::write(&path, definition().to_string()).unwrap();
    let validation = cli(&path, "validate", &[]);
    assert!(
        validation.status.success(),
        "{}",
        String::from_utf8_lossy(&validation.stderr)
    );
    let first = cli(
        &path,
        "run",
        &["--action", "direction_1", "--duration-ms", "100"],
    );
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let report: Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(report["mode"], "virtual");
    assert_eq!(report["hardware_access"], false);
    assert_eq!(report["requested_target_ticks"], 750);
    assert_eq!(report["status_samples"][0]["actual_ticks"], 2);
    assert_eq!(report["status_samples"][0]["at_ns"], "20000000");
    assert_eq!(report["observations"].as_array().unwrap().len(), 6);
    assert_eq!(
        first.stdout,
        cli(
            &path,
            "run",
            &["--action", "direction_1", "--duration-ms", "100"]
        )
        .stdout
    );
}

#[test]
fn real_python_example_produces_native_input_and_refuses_to_overwrite_it() {
    let temp = Directory::new();
    let path = temp.0.join("workspace.json");
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/motor-workspace/define.py");
    let generated = Command::new("python3")
        .arg(&script)
        .arg("--output")
        .arg(&path)
        .args(["--status-period-ms", "20"])
        .output()
        .expect("Python 3 is required for the explicit generator composition check");
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let original = std::fs::read(&path).unwrap();
    let refused = Command::new("python3")
        .arg(&script)
        .arg("--output")
        .arg(&path)
        .output()
        .unwrap();
    assert!(!refused.status.success());
    assert_eq!(original, std::fs::read(&path).unwrap());
    let run = cli(
        &path,
        "run",
        &["--action", "direction_1", "--duration-ms", "100"],
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let report: Value = serde_json::from_slice(&run.stdout).unwrap();
    assert_eq!(report["status_samples"].as_array().unwrap().len(), 5);
}

#[test]
fn split_python_panel_workspace_generates_valid_native_input_without_runtime_python() {
    let temp = Directory::new();
    let path = temp.0.join("workspace.json");
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/motor-workspace");
    let authoring = Command::new("python3")
        .args(["-m", "unittest", "discover", "-s"])
        .arg(&examples)
        .args(["-p", "test_definitions.py"])
        .output()
        .unwrap();
    assert!(
        authoring.status.success(),
        "{}",
        String::from_utf8_lossy(&authoring.stderr)
    );
    let result = Command::new("python3")
        .arg(examples.join("generate.py"))
        .arg("--workspace")
        .arg(examples.join("servo"))
        .arg("--output")
        .arg(&path)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(cli(&path, "validate", &[]).status.success());
    let result = cli(&path, "run", &["--action", "high", "--duration-ms", "100"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["requested_target_ticks"], 600);
    assert_eq!(report["status_samples"][0]["actual_ticks"], 10);
    assert_eq!(report["hardware_access"], false);
}

#[test]
fn malformed_unknown_duplicate_and_hardware_definitions_never_run() {
    let temp = Directory::new();
    let path = temp.0.join("workspace.json");
    let mut cases = vec![
        "not JSON".to_string(),
        "{}".to_string(),
        definition()
            .to_string()
            .replacen("\"version\":1", "\"version\":1,\"version\":1", 1),
    ];
    for (key, value) in [
        ("port", json!("/dev/no-device")),
        ("mode", json!("physical")),
        ("version", json!(2)),
        ("status_period_ms", json!(0)),
        ("callback", json!("run_python")),
    ] {
        let mut document = definition();
        document[key] = value;
        cases.push(document.to_string());
    }
    let mut nested = definition();
    nested["actions"][0]["frame"] = json!([1, 2, 3]);
    cases.push(nested.to_string());
    cases.push(" ".repeat(16_385));
    for document in cases {
        std::fs::write(&path, document).unwrap();
        let result = cli(
            &path,
            "run",
            &["--action", "direction_1", "--duration-ms", "100"],
        );
        assert!(!result.status.success());
        assert!(
            result.stdout.is_empty(),
            "errors must not look like valid reports"
        );
        assert!(!result.stderr.is_empty());
    }
    std::fs::write(&path, definition().to_string()).unwrap();
    for options in [
        vec![],
        vec!["--action", "unknown", "--duration-ms", "100"],
        vec!["--action", "direction_1", "--duration-ms", "60001"],
        vec!["--port", "/dev/no-device"],
        vec![
            "--action",
            "direction_1",
            "--action",
            "direction_2",
            "--duration-ms",
            "100",
        ],
    ] {
        let result = cli(&path, "run", &options);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn special_paths_and_symlinks_are_rejected_before_open_without_hardware() {
    use std::{
        process::Stdio,
        time::{Duration, Instant},
    };
    let temp = Directory::new();
    let fifo = temp.0.join("not-a-workspace.fifo");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    // A metadata-after-open implementation blocks forever on this harmless
    // local FIFO. Only our own test child may be terminated on timeout.
    let mut child = Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
        .args(["workspace", "validate", "--input"])
        .arg(&fifo)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("validation opened a FIFO instead of rejecting its file type");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("regular local file"));
    let regular = temp.0.join("workspace.json");
    std::fs::write(&regular, definition().to_string()).unwrap();
    let link = temp.0.join("linked.json");
    std::os::unix::fs::symlink(&regular, &link).unwrap();
    assert!(
        !cli(&link, "validate", &[]).status.success(),
        "symbolic links are not accepted"
    );
    assert!(
        cli(&regular, "validate", &[]).status.success(),
        "closest valid input still works"
    );
}
