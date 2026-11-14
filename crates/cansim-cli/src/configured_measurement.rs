//! Finite, virtual-only configured-node execution for terminal callers.
use cansim_workspace_local::{ConfiguredOperation, run_configured_operations};
use serde_json::Value;

use std::{io::Read, path::Path};

fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > limit {
        return Err(format!("{} exceeds {limit} bytes", path.display()));
    }
    Ok(bytes)
}

pub fn run(input: &Path, operations: &Path) -> Result<Value, String> {
    // Folder loading is explicit through the same --input argument; no Python executes.
    let project = if input.is_dir() {
        Some(cansim_workspace_local::load_portable_project(input)?)
    } else {
        None
    };
    let (bench, document_sha256) = if let Some(project) = &project {
        (project.bench.clone(), project.bench_sha256.clone())
    } else {
        let bytes = read_bounded(input, cansim_workspace_local::MAX_SERVO_WORKBENCH_BYTES)?;
        (
            cansim_workspace_local::parse_servo_workbench_json(&bytes)?,
            cansim_workspace_local::configured_document_sha256(&bytes),
        )
    };
    let operations: Vec<ConfiguredOperation> =
        serde_json::from_slice(&read_bounded(operations, 65536)?).map_err(|e| e.to_string())?;
    let report = run_configured_operations(&bench, &operations)?;
    let mut result = cansim_workspace_local::configured_measurement_json(&report, &document_sha256);
    if let Some(project) = project {
        result["project"] = serde_json::json!({"arxml_sha256":project.arxml_sha256,
            "panel_source_sha256":project.panel_sha256, "panel_definition_sha256":project.panel_definition_sha256, "panel":project.panel, "signal_samples":project.signal_samples(&report)?});
    }
    Ok(result)
}
