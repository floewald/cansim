use cansim_workspace_local::{
    parse_virtual_motor_project_json, read_virtual_motor_project,
    serialize_virtual_motor_project_json, write_new_virtual_motor_project,
};
use serde_json::{Value, json};

fn document() -> Value {
    json!({"version":1,"kind":"virtual-motor-project","profile":"motor-target-v1",
        "topology":serde_json::from_str::<Value>(include_str!("../../../examples/virtual-project/two-can-networks.json")).unwrap(),
        "bindings":[{"controller_participant":"controller","controller_port":"can","motor_participant":"motor","motor_port":"can","target_ticks":600}]})
}

#[test]
fn strict_wrapper_round_trips_real_project_and_rejects_nested_duplicates() {
    let encoded = serde_json::to_vec(&document()).unwrap();
    let project = parse_virtual_motor_project_json(&encoded).unwrap();
    let serialized = serialize_virtual_motor_project_json(&project).unwrap();
    assert_eq!(
        parse_virtual_motor_project_json(&serialized).unwrap(),
        project
    );
    let json = String::from_utf8(encoded).unwrap();
    let nested_duplicate = json.replacen(
        "\"project_id\":\"two_networks\"",
        "\"project_id\":\"two_networks\",\"project_id\":\"replacement\"",
        1,
    );
    assert_ne!(nested_duplicate, json);
    assert!(parse_virtual_motor_project_json(nested_duplicate.as_bytes()).is_err());
    let duplicate_binding = json.replacen(
        "\"target_ticks\":600",
        "\"target_ticks\":600,\"target_ticks\":1",
        1,
    );
    assert!(parse_virtual_motor_project_json(duplicate_binding.as_bytes()).is_err());
    for bad in [
        json.replace("\"profile\":\"motor-target-v1\"", "\"profile\":\"unknown\""),
        json.replace("\"target_ticks\":600", "\"target_ticks\":1001"),
        json.replace(
            "\"controller_port\":\"can\"",
            "\"controller_port\":\"missing\"",
        ),
        json.replace(
            "\"kind\":\"virtual-motor-project\"",
            "\"kind\":\"virtual-motor-project\",\"extra\":1",
        ),
    ] {
        assert!(
            parse_virtual_motor_project_json(bad.as_bytes()).is_err(),
            "{bad}"
        );
    }
    assert!(
        parse_virtual_motor_project_json(&vec![b' '; 49153])
            .unwrap_err()
            .contains("49152")
    );
}

#[test]
fn create_new_save_reopen_preserves_existing_file_and_runs_frozen_project() {
    let root = (0..1000)
        .find_map(|n| {
            let p = std::env::temp_dir()
                .join(format!("cansim-motor-project-{}-{n}", std::process::id()));
            std::fs::create_dir(&p).ok().map(|()| p)
        })
        .unwrap();
    let path = root.join("project.json");
    let project =
        parse_virtual_motor_project_json(&serde_json::to_vec(&document()).unwrap()).unwrap();
    write_new_virtual_motor_project(&path, &project).unwrap();
    let original = std::fs::read(&path).unwrap();
    assert_eq!(read_virtual_motor_project(&path).unwrap(), project);
    let report = read_virtual_motor_project(&path)
        .unwrap()
        .start()
        .unwrap()
        .run()
        .unwrap();
    assert_eq!(report.bindings[0].target_ticks, 600);
    assert_eq!(report.motors[0].position_ticks, 10);
    assert!(
        report
            .observations
            .iter()
            .any(|o| o.network_id == "can_a" && o.frame.identifier().raw() == 0x101)
    );
    assert!(write_new_virtual_motor_project(&path, &project).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert!(
        write_new_virtual_motor_project(std::path::Path::new("relative.json"), &project).is_err()
    );
    #[cfg(unix)]
    {
        let link = root.join("link.json");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert!(read_virtual_motor_project(&link).is_err());
        assert!(write_new_virtual_motor_project(&link, &project).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), original);
    }
    std::fs::remove_dir_all(root).unwrap();
}
