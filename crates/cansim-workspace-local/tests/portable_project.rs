use cansim_application::ConfiguredNodeMeasurement;
use cansim_workspace_local::load_portable_project;

const PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };

#[test]
fn moved_project_decodes_original_reply_and_rejects_changed_source() {
    let original =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/door-project");
    let target = std::env::temp_dir().join(format!("cansim-portable-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&target);
    std::fs::create_dir_all(&target).unwrap();
    for name in [
        "project.json",
        "bench.json",
        "door.arxml",
        "panel.py",
        "panel.json",
    ] {
        std::fs::copy(original.join(name), target.join(name)).unwrap();
    }
    let project = load_portable_project(&target).unwrap();
    let mut run = ConfiguredNodeMeasurement::start(&project.bench).unwrap();
    run.send("lock_switch").unwrap();
    let samples = project.signal_samples(&run.report()).unwrap();
    assert_eq!(samples.len(), 1);
    // An FD observation of the same ID and length must not decode as Classic.
    let mut fd_report = run.report();
    let source = fd_report
        .observations
        .iter_mut()
        .find(|o| o.source == "door_ecu")
        .unwrap();
    source.fd = Some(cansim_core::CanFdFlags::new(
        true,
        cansim_core::ErrorStateIndicator::ErrorActive,
    ));
    assert!(project.signal_samples(&fd_report).unwrap().is_empty());
    assert_eq!(samples[0]["signal"], "LockState");
    assert_eq!(samples[0]["raw_value"], "2");
    assert_eq!(samples[0]["data"], serde_json::json!([2, 0]));
    assert!(samples[0]["sequence"].as_u64().is_some());
    assert_eq!(samples[0]["arxml_sha256"], project.arxml_sha256);
    assert!(project.panel_source_text.contains("PANEL ="));
    assert!(
        project
            .bench_source_text
            .contains("Body CAN authenticated door")
    );
    assert!(project.panel_document_text.contains("Door lock reply"));
    assert_eq!(project.panel.control_node, "lock_switch");
    assert_eq!(project.panel.signal, "LockState");
    let panel_path = target.join("panel.py");
    let original_panel = std::fs::read(&panel_path).unwrap();
    std::fs::write(&panel_path, [0xff]).unwrap();
    let manifest_path = target.join("project.json");
    let manifest_original = std::fs::read(&manifest_path).unwrap();
    let mut invalid: serde_json::Value = serde_json::from_slice(&manifest_original).unwrap();
    invalid["panel_source"]["sha256"] =
        cansim_workspace_local::configured_document_sha256(&[0xff]).into();
    std::fs::write(&manifest_path, serde_json::to_vec(&invalid).unwrap()).unwrap();
    assert!(load_portable_project(&target).is_err());
    std::fs::write(&panel_path, original_panel).unwrap();
    std::fs::write(&manifest_path, manifest_original).unwrap();
    std::fs::remove_file(target.join("panel.py")).unwrap();
    assert!(load_portable_project(&target).is_err());
    std::fs::copy(original.join("panel.py"), target.join("panel.py")).unwrap();
    let manifest_path = target.join("project.json");
    let original_manifest = std::fs::read(&manifest_path).unwrap();
    let mut manifest: serde_json::Value = serde_json::from_slice(&original_manifest).unwrap();
    manifest["panel_source"]["path"] = "../panel.py".into();
    std::fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert!(
        load_portable_project(&target)
            .unwrap_err()
            .contains("relative paths")
    );
    std::fs::write(&manifest_path, original_manifest).unwrap();
    // Same numeric identifier with EXTENDED addressing is not this standard frame.
    let arxml_path = target.join("door.arxml");
    let original_xml = std::fs::read(&arxml_path).unwrap();
    let extended = String::from_utf8(original_xml.clone())
        .unwrap()
        .replace(">STANDARD<", ">EXTENDED<");
    std::fs::write(&arxml_path, extended).unwrap();
    let mut extended_manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    extended_manifest["arxml"]["sha256"] =
        cansim_workspace_local::configured_document_sha256(&std::fs::read(&arxml_path).unwrap())
            .into();
    std::fs::write(
        &manifest_path,
        serde_json::to_vec(&extended_manifest).unwrap(),
    )
    .unwrap();
    assert!(load_portable_project(&target).is_err());
    std::fs::write(&arxml_path, original_xml).unwrap();
    std::fs::write(
        &manifest_path,
        std::fs::read(original.join("project.json")).unwrap(),
    )
    .unwrap();
    std::fs::write(target.join("door.arxml"), b"changed").unwrap();
    assert!(
        load_portable_project(&target)
            .unwrap_err()
            .contains("changed")
    );
    // An unsuccessful replacement does not mutate the already validated project.
    assert_eq!(project.signal_samples(&run.report()).unwrap(), samples);
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        std::fs::remove_file(target.join("project.json")).unwrap();
        symlink(original.join("project.json"), target.join("project.json")).unwrap();
        assert!(
            load_portable_project(&target)
                .unwrap_err()
                .contains("escapes")
        );
        std::fs::remove_file(target.join("project.json")).unwrap();
        assert!(
            std::process::Command::new("mkfifo")
                .arg(target.join("project.json"))
                .status()
                .unwrap()
                .success()
        );
        assert!(
            load_portable_project(&target)
                .unwrap_err()
                .contains("regular file")
        );
    }
    std::fs::remove_dir_all(target).unwrap();
}

#[test]
fn explicit_python_generation_changes_validated_panel_without_executing_on_load() {
    let original =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/door-project");
    let target = std::env::temp_dir().join(format!("cansim-panel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&target);
    std::fs::create_dir_all(&target).unwrap();
    for name in [
        "project.json",
        "bench.json",
        "door.arxml",
        "panel.py",
        "panel.json",
    ] {
        std::fs::copy(original.join(name), target.join(name)).unwrap();
    }
    let script = target.join("panel.py");
    let edited = std::fs::read_to_string(&script)
        .unwrap()
        .replace("Door lock reply", "Lock status");
    std::fs::write(&script, edited).unwrap();
    assert!(load_portable_project(&target).is_err());
    let generated = target.join("new-panel.json");
    assert!(
        std::process::Command::new(PYTHON)
            .arg(&script)
            .arg("--output")
            .arg(&generated)
            .status()
            .unwrap()
            .success()
    );
    let path = target.join("project.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    manifest["panel_source"]["sha256"] =
        cansim_workspace_local::configured_document_sha256(&std::fs::read(&script).unwrap()).into();
    // Generated bytes feed the project digest on every OS.
    assert!(!std::fs::read(&generated).unwrap().contains(&b'\r'));
    manifest["panel"]["path"] = "new-panel.json".into();
    manifest["panel"]["sha256"] =
        cansim_workspace_local::configured_document_sha256(&std::fs::read(&generated).unwrap())
            .into();
    std::fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert_eq!(
        load_portable_project(&target).unwrap().panel.value_label,
        "Lock status"
    );
    let mut panel: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&generated).unwrap()).unwrap();
    panel["control_node"] = "diagnostic_monitor".into();
    std::fs::write(&generated, serde_json::to_vec(&panel).unwrap()).unwrap();
    manifest["panel"]["sha256"] =
        cansim_workspace_local::configured_document_sha256(&std::fs::read(&generated).unwrap())
            .into();
    std::fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert!(
        load_portable_project(&target)
            .unwrap_err()
            .contains("on-demand sender")
    );
    std::fs::remove_dir_all(target).unwrap();
}

#[test]
fn fd_binding_decodes_only_canonical_fd_observation() {
    use serde_json::json;
    let original =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/door-project");
    let target = std::env::temp_dir().join(format!("cansim-portable-fd-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&target);
    std::fs::create_dir_all(&target).unwrap();
    for name in [
        "project.json",
        "bench.json",
        "door.arxml",
        "panel.py",
        "panel.json",
    ] {
        std::fs::copy(original.join(name), target.join(name)).unwrap();
    }
    let mut bench: serde_json::Value =
        serde_json::from_slice(&std::fs::read(target.join("bench.json")).unwrap()).unwrap();
    bench["version"] = json!(4);
    bench["can_mode"] = json!("fd");
    bench["nodes"][1]["behavior"] = json!({"kind":"on_demand"});
    bench["nodes"][1]["message"]["data"] = json!([2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    bench["nodes"][1]["message"]["fd"] =
        json!({"bit_rate_switch":true,"error_state_indicator":true});
    std::fs::write(target.join("bench.json"), bench.to_string()).unwrap();
    let xml = std::fs::read_to_string(target.join("door.arxml")).unwrap().replace("<IDENTIFIER>770</IDENTIFIER>", "<IDENTIFIER>770</IDENTIFIER><CAN-FRAME-RX-BEHAVIOR>CAN-FD</CAN-FRAME-RX-BEHAVIOR><CAN-FRAME-TX-BEHAVIOR>CAN-FD</CAN-FRAME-TX-BEHAVIOR>");
    let xml = xml
        .replace(
            "<FRAME-LENGTH>2</FRAME-LENGTH>",
            "<FRAME-LENGTH>16</FRAME-LENGTH>",
        )
        .replace("<LENGTH>2</LENGTH>", "<LENGTH>16</LENGTH>");
    std::fs::write(target.join("door.arxml"), xml).unwrap();
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(target.join("project.json")).unwrap()).unwrap();
    for (key, file) in [("bench", "bench.json"), ("arxml", "door.arxml")] {
        manifest[key]["sha256"] = json!(cansim_workspace_local::configured_document_sha256(
            &std::fs::read(target.join(file)).unwrap()
        ));
    }
    std::fs::write(target.join("project.json"), manifest.to_string()).unwrap();
    let project = load_portable_project(&target).unwrap();
    let mut run = ConfiguredNodeMeasurement::start(&project.bench).unwrap();
    run.send("door_ecu").unwrap();
    let report = run.report();
    let samples = project.signal_samples(&report).unwrap();
    assert_eq!(samples.len(), 1);
    assert_eq!(samples[0]["raw_value"], "2");
    assert_eq!(samples[0]["frame_form"], "fd_data");
    assert_eq!(samples[0]["fd_flags"]["error_state_indicator"], true);
    let mut wrong = report;
    wrong.observations[0].fd = None;
    wrong.observations[0].data.truncate(8);
    assert!(project.signal_samples(&wrong).unwrap().is_empty());
    std::fs::remove_dir_all(target).unwrap();
}
