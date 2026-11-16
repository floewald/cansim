//! Bench project catalogue and isolated virtual check, separate from active run owners.
use cansim_application::CanSetupProvider;
use cansim_workspace_local::{
    MAX_SERVO_WORKBENCH_BYTES, parse_servo_workbench_json, prepare_servo_workbench_json,
    serialize_servo_workbench_json,
};
use serde::Serialize;
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};
use tauri::Manager;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Prepared {
    document: String,
    physical_issue: Option<String>,
}
pub(crate) fn prepare(document: &str) -> Result<Prepared, String> {
    prepare_servo_workbench(document.into(), None)
}
#[tauri::command]
pub(crate) fn prepare_servo_workbench(
    document: String,
    workspace_document: Option<String>,
) -> Result<Prepared, String> {
    let bench = prepare_servo_workbench_json(
        document.as_bytes(),
        workspace_document.as_deref().map(str::as_bytes),
    )?;
    let physical_issue = if bench.spec().version == 4 {
        Some("Configured CAN/FD nodes run virtually; physical simulation is not supported.".into())
    } else {
        match &bench.spec().gateway {
            None => Some("Add a gateway before physical operation.".into()),
            Some(binding) => cansim_esp32_serial::Esp32GuardedSetupProvider
                .validate_intent(binding)
                .err()
                .map(|e| e.to_string()),
        }
    };
    Ok(Prepared {
        document: String::from_utf8(serialize_servo_workbench_json(&bench)?)
            .map_err(|e| e.to_string())?,
        physical_issue,
    })
}

#[tauri::command]
pub(crate) fn check_servo_bench_network(document: String) -> Result<serde_json::Value, String> {
    cansim_automation::check_servo_bench_network(&document)
}

#[derive(Serialize)]
pub(crate) struct Entry {
    id: String,
    name: String,
}
#[derive(Serialize)]
pub(crate) struct Saved {
    id: String,
    document: String,
}
fn valid_id(id: &str) -> bool {
    id.len() == 49
        && id.as_bytes()[32] == b'-'
        && id
            .bytes()
            .enumerate()
            .all(|(i, c)| i == 32 || c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}
fn read(root: &Path, id: &str) -> Result<String, String> {
    if !valid_id(id) {
        return Err("invalid project identifier".into());
    }
    let path = root.join(format!("{id}.json"));
    if !std::fs::symlink_metadata(&path)
        .map_err(|e| e.to_string())?
        .is_file()
    {
        return Err("project must be a regular file".into());
    }
    let file = File::open(&path).map_err(|e| e.to_string())?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("project must be a regular file".into());
    }
    let mut data = Vec::new();
    file.take((MAX_SERVO_WORKBENCH_BYTES + 1) as u64)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    let bench = parse_servo_workbench_json(&data)?;
    String::from_utf8(serialize_servo_workbench_json(&bench)?).map_err(|e| e.to_string())
}
fn list(root: &Path) -> Result<Vec<Entry>, String> {
    if !root.exists() {
        return Ok(vec![]);
    }
    let mut entries = Vec::new();
    for (scanned, row) in std::fs::read_dir(root)
        .map_err(|e| e.to_string())?
        .enumerate()
    {
        if scanned >= 512 {
            return Err(
                "project folder exceeds 512 entries; archive older versions before continuing"
                    .into(),
            );
        }
        let row = row.map_err(|e| e.to_string())?;
        let name = row.file_name().to_string_lossy().into_owned();
        let Some(id) = name.strip_suffix(".json").filter(|id| valid_id(id)) else {
            continue;
        };
        let document = read(root, id).map_err(|e| format!("project {id}: {e}"))?;
        let bench = parse_servo_workbench_json(document.as_bytes())?;
        entries.push(Entry {
            id: id.into(),
            name: bench.spec().name.clone(),
        });
    }
    entries.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(entries)
}
fn save(root: &Path, document: &str) -> Result<Saved, String> {
    let prepared = prepare(document)?;
    if list(root)?.len() >= 128 {
        return Err("128 project versions saved; archive older versions before saving".into());
    }
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let id = format!("{now:032x}-{:016x}", NEXT.fetch_add(1, Ordering::Relaxed));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join(format!("{id}.json")))
        .map_err(|e| e.to_string())?;
    file.write_all(prepared.document.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|e| {
            format!("project {id} may be incomplete; inspect it before another save: {e}")
        })?;
    Ok(Saved {
        id,
        document: prepared.document,
    })
}
fn directory(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map(|p| p.join("servo-workbenches"))
        .map_err(|e| e.to_string())
}
#[tauri::command]
pub(crate) async fn save_servo_workbench(
    app: tauri::AppHandle,
    document: String,
) -> Result<Saved, String> {
    tauri::async_runtime::spawn_blocking(move || save(&directory(&app)?, &document))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) async fn list_servo_workbenches(app: tauri::AppHandle) -> Result<Vec<Entry>, String> {
    tauri::async_runtime::spawn_blocking(move || list(&directory(&app)?))
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
pub(crate) async fn open_servo_workbench(
    app: tauri::AppHandle,
    id: String,
) -> Result<Saved, String> {
    tauri::async_runtime::spawn_blocking(move || {
        Ok(Saved {
            document: read(&directory(&app)?, &id)?,
            id,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../../../../examples/servo-workbench/servo.bench.json");
    #[test]
    fn fd_preparation_preserves_definition_and_refuses_legacy_execution() {
        const FD: &str = include_str!("../../../../examples/servo-workbench/mixed-fd.bench.json");
        let prepared = prepare(FD).unwrap();
        let actual: serde_json::Value = serde_json::from_str(&prepared.document).unwrap();
        let expected: serde_json::Value = serde_json::from_str(FD).unwrap();
        assert_eq!(actual, expected);
        assert!(
            prepared
                .physical_issue
                .unwrap()
                .contains("physical simulation is not supported")
        );
        assert!(check_servo_bench_network(prepared.document).is_err());
    }

    #[test]
    fn saved_node_project_reopens_and_checks_its_own_virtual_network() {
        const BODY_CAN: &str =
            include_str!("../../../../examples/servo-workbench/body-can.bench.json");
        let root =
            std::env::temp_dir().join(format!("cansim-servo-node-project-{}", std::process::id()));
        let saved = save(&root, BODY_CAN).unwrap();
        let entries = list(&root).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "Body CAN bench");
        let reopened = read(&root, &entries[0].id).unwrap();
        assert_eq!(reopened, saved.document);
        let original: serde_json::Value = serde_json::from_str(BODY_CAN).unwrap();
        let document: serde_json::Value = serde_json::from_str(&reopened).unwrap();
        assert_eq!(document["nodes"], original["nodes"]);
        assert_eq!(document["placement"], original["placement"]);
        let report = check_servo_bench_network(reopened).unwrap();
        assert_eq!(report["network"], "Body CAN");
        assert_eq!(report["observations"][0]["source_participant"], "door_ecu");
        assert_eq!(
            report["observations"][1]["frame"]["data"],
            serde_json::json!([2, 0])
        );
        let mut invalid = original;
        invalid["placement"][3]["id"] = serde_json::json!("stale_node");
        assert!(check_servo_bench_network(invalid.to_string()).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn saved_versions_are_inert_distinct_and_regular_files_only() {
        let root =
            std::env::temp_dir().join(format!("cansim-servo-project-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let first = save(&root, EXAMPLE).unwrap();
        let second = save(&root, &EXAMPLE.replace("Servo bench", "Edited bench")).unwrap();
        assert_ne!(first.id, second.id);
        assert_eq!(read(&root, &first.id).unwrap(), first.document);
        assert_eq!(list(&root).unwrap().len(), 2);
        assert!(read(&root, "../other").is_err());
        #[cfg(unix)]
        {
            std::fs::remove_file(root.join(format!("{}.json", second.id))).unwrap();
            std::os::unix::fs::symlink(
                root.join(format!("{}.json", first.id)),
                root.join(format!("{}.json", second.id)),
            )
            .unwrap();
            assert!(read(&root, &second.id).is_err());
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}
