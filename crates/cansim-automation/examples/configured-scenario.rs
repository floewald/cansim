//! Caller-selected file input; stdout contains immutable evidence or inert export.
use std::io::Read;
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, path] = args.as_slice() else {
        return Err("usage: configured-scenario <validate|run> <scenario.json>".into());
    };
    if !matches!(mode.as_str(), "validate" | "run") {
        return Err("expected validate or run".into());
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(cansim_workspace_local::MAX_SCENARIO_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let document = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    let result = if mode == "run" {
        cansim_workspace_local::run_scenario_json(&document)
    } else {
        cansim_workspace_local::validate_scenario_json(&document)
    }?;
    println!(
        "{}",
        serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?
    );
    Ok(())
}
