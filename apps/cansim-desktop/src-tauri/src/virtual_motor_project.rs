//! File and execution adapters for inert, virtual-only motor projects.
use std::path::Path;

const EXAMPLE: &str = include_str!("../../../../examples/virtual-project/two-motor-project.json");

fn canonical(
    definition: &cansim_application::VirtualMotorProjectDefinition,
) -> Result<String, String> {
    String::from_utf8(cansim_workspace_local::serialize_virtual_motor_project_json(definition)?)
        .map_err(|error| error.to_string())
}

fn inspect(document: Option<&str>) -> Result<String, String> {
    let definition = cansim_workspace_local::parse_virtual_motor_project_json(
        document.unwrap_or(EXAMPLE).as_bytes(),
    )?;
    canonical(&definition)
}

fn open(path: &str) -> Result<String, String> {
    canonical(&cansim_workspace_local::read_virtual_motor_project(
        Path::new(path),
    )?)
}

fn save(document: &str, path: &str) -> Result<String, String> {
    let definition = cansim_workspace_local::parse_virtual_motor_project_json(document.as_bytes())?;
    cansim_workspace_local::write_new_virtual_motor_project(Path::new(path), &definition)?;
    Ok(path.to_owned())
}

fn execute(document: &str) -> Result<serde_json::Value, String> {
    let definition = cansim_workspace_local::parse_virtual_motor_project_json(document.as_bytes())?;
    let report = definition.start()?.run()?;
    Ok(cansim_automation::virtual_motor_project_report_json(
        &report,
    ))
}

#[tauri::command]
pub(crate) async fn inspect_virtual_motor_project(
    document: Option<String>,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || inspect(document.as_deref()))
        .await
        .map_err(|error| error.to_string())?
}
#[tauri::command]
pub(crate) async fn open_virtual_motor_project(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || open(&path))
        .await
        .map_err(|error| error.to_string())?
}
#[tauri::command]
pub(crate) async fn save_new_virtual_motor_project(
    document: String,
    path: String,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || save(&document, &path))
        .await
        .map_err(|error| error.to_string())?
}
#[tauri::command]
pub(crate) async fn execute_virtual_motor_project(
    document: String,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || execute(&document))
        .await
        .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_fixture_is_produced_by_native_and_saved_reopened_run_is_isolated() {
        let document = inspect(None).unwrap();
        let report = execute(&document).unwrap();
        // One participant may expose distinct motor ports on different buses.
        // Generate the UI fixture from that real legal composition, not a mock report.
        let mut shared: serde_json::Value = serde_json::from_str(&document).unwrap();
        let participants = shared["topology"]["participants"].as_array_mut().unwrap();
        participants[1]["ports"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"id":"other", "protocol":"can"}));
        participants.remove(4);
        shared["topology"]["connections"][4]["participant_id"] = serde_json::json!("motor_a");
        shared["topology"]["connections"][4]["port_id"] = serde_json::json!("other");
        shared["bindings"][1]["motor_participant"] = serde_json::json!("motor_a");
        shared["bindings"][1]["motor_port"] = serde_json::json!("other");
        let shared_report = execute(&shared.to_string()).unwrap();
        assert_eq!(shared_report["motors"][0]["motor_participant"], "motor_a");
        assert_eq!(shared_report["motors"][1]["motor_participant"], "motor_a");
        let actual = serde_json::json!({"document":document, "report":report, "sharedMotorReport":shared_report});
        let expected: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/configurable-motor-project.json"
        ))
        .unwrap();
        assert_eq!(actual, expected);
        let root = (0..1000)
            .find_map(|n| {
                let path = std::env::temp_dir().join(format!(
                    "cansim-motor-project-desktop-{}-{n}",
                    std::process::id()
                ));
                std::fs::create_dir(&path).ok().map(|()| path)
            })
            .unwrap();
        let path = root.join("new.json");
        let path = path.to_str().unwrap();
        save(&document, path).unwrap();
        assert!(save(&document, path).is_err());
        let reopened = open(path).unwrap();
        assert_eq!(reopened, document);
        assert_eq!(execute(&reopened).unwrap(), report);
        let mut changed: serde_json::Value = serde_json::from_str(&document).unwrap();
        changed["bindings"][0]["target_ticks"] = serde_json::json!(0);
        changed["bindings"][1]["target_ticks"] = serde_json::json!(600);
        let reversed = execute(&changed.to_string()).unwrap();
        assert_eq!(reversed["motors"][0]["position_ticks"], 0);
        assert_eq!(reversed["motors"][1]["position_ticks"], 10);
        changed["bindings"][0]["motor_participant"] = serde_json::json!("motor_b");
        assert!(
            execute(&changed.to_string()).is_err(),
            "cross-network binding is refused"
        );
        assert!(inspect(Some("{}")).is_err());
        assert!(save(&document, "relative.json").is_err());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
