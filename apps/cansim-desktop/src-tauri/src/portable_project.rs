//! Explicit local folder preview; never executes checked-in Python.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn example_folder(executable: &Path) -> PathBuf {
    if let Some(bundle) = executable
        .ancestors()
        .find(|path| path.extension().is_some_and(|ext| ext == "app"))
        && let Some(kit) = bundle.parent()
    {
        // The operator can copy and edit the example beside the packaged app.
        return kit.join("Examples/door-project");
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/door-project")
}

#[tauri::command]
pub(crate) fn preview_portable_project(
    owner: tauri::State<'_, crate::configured_measurement::NativeConfiguredMeasurement>,
    path: Option<String>,
) -> Result<Value, String> {
    if path
        .as_ref()
        .is_some_and(|path| path.len() > 4096 || !Path::new(path).is_absolute())
    {
        return Err("Select an absolute folder path of at most 4096 bytes".into());
    }
    let path = match path {
        Some(path) => PathBuf::from(path),
        None => example_folder(&std::env::current_exe().map_err(|e| e.to_string())?),
    };
    let project = cansim_workspace_local::load_portable_project(&path)?;
    let document = String::from_utf8(cansim_workspace_local::serialize_servo_workbench_json(
        &project.bench,
    )?)
    .map_err(|e| e.to_string())?;
    let bench_sha256 = project.bench_sha256.clone();
    let arxml_sha256 = project.arxml_sha256.clone();
    let panel_sha256 = project.panel_sha256.clone();
    let panel_definition_sha256 = project.panel_definition_sha256.clone();
    let panel = serde_json::to_value(&project.panel).map_err(|e| e.to_string())?;
    let sources = json!({"panelSource":project.panel_source_text,"benchSource":project.bench_source_text,
        "panelDocument":project.panel_document_text,"benchSha256":bench_sha256,"panelSha256":panel_sha256,
        "panelDefinitionSha256":panel_definition_sha256});
    let token = owner.register_project(project)?;
    Ok(
        json!({"document":document,"benchSha256":bench_sha256,"arxmlSha256":arxml_sha256,"panelSha256":panel_sha256,"bindingToken":token,"panelDefinitionSha256":panel_definition_sha256,"panel":panel,"sources":sources}),
    )
}

#[tauri::command]
pub(crate) fn release_portable_project(
    owner: tauri::State<'_, crate::configured_measurement::NativeConfiguredMeasurement>,
    binding_token: String,
) -> Result<(), String> {
    owner.release_project(&binding_token)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_uses_editable_folder_beside_moved_bundle() {
        let app = Path::new("/tmp/Moved Kit/Workbench.app/Contents/MacOS/cansim-desktop");
        assert_eq!(
            example_folder(app),
            Path::new("/tmp/Moved Kit/Examples/door-project")
        );
    }
}
