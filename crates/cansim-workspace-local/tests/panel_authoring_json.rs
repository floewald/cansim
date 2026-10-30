use cansim_workspace_local::{
    parse_motor_workspace_json, read_motor_workspace, serialize_motor_panel_workspace_json,
    write_new_motor_panel_workspace,
};

#[test]
fn validated_panel_serializes_back_to_the_real_reader_without_changing_bindings() {
    let original = parse_motor_workspace_json(include_bytes!(
        "../../../examples/motor-workspace/servo.workspace.json"
    ))
    .unwrap();
    let bytes = serialize_motor_panel_workspace_json(&original).unwrap();
    assert_eq!(parse_motor_workspace_json(&bytes).unwrap(), original);
    let v1 = parse_motor_workspace_json(include_bytes!(
        "../../../examples/motor-workspace/bench.workspace.json"
    ))
    .unwrap();
    assert!(
        serialize_motor_panel_workspace_json(&v1).is_err(),
        "unsupported versions must not lose fields"
    );
}

#[test]
fn save_claims_only_a_new_file_and_preserves_an_existing_destination() {
    let definition = parse_motor_workspace_json(include_bytes!(
        "../../../examples/motor-workspace/servo.workspace.json"
    ))
    .unwrap();
    let root = (0..1000)
        .find_map(|n| {
            let path =
                std::env::temp_dir().join(format!("cansim-panel-save-{}-{n}", std::process::id()));
            std::fs::create_dir(&path).ok().map(|()| path)
        })
        .expect("fresh test directory");
    let path = root.join("panel.json");
    write_new_motor_panel_workspace(&path, &definition).unwrap();
    let reopened = read_motor_workspace(&path).unwrap();
    assert_eq!(reopened, definition);
    let run = reopened.run("high", 100).unwrap();
    assert_eq!(run.requested_target_ticks, 600);
    assert_eq!(run.final_simulated_position_ticks, 10);
    assert_eq!(run.statuses[0].target_ticks, 600);
    assert!(
        run.observations
            .iter()
            .any(|observation| observation.sequence == run.statuses[0].raw_sequence)
    );
    let bytes = std::fs::read(&path).unwrap();
    assert!(write_new_motor_panel_workspace(&path, &definition).is_err());
    assert_eq!(
        std::fs::read(&path).unwrap(),
        bytes,
        "save must not overwrite an existing definition"
    );
    assert!(
        write_new_motor_panel_workspace(std::path::Path::new("relative.json"), &definition)
            .is_err()
    );
    #[cfg(unix)]
    {
        let link = root.join("link.json");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert!(write_new_motor_panel_workspace(&link, &definition).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    std::fs::remove_dir_all(root).unwrap();
}
