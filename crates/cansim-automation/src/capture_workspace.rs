//! Document inspection only: no shared workspace install, grant or source factory.
use serde_json::{Value, json};
pub fn inspect_capture_workspace_json(source: &str) -> Result<Value, String> {
    let definition = cansim_workspace_local::parse_capture_workspace_json(
        source.as_bytes(),
        &[&cansim_esp32_serial::C5ReceiveSetupProvider],
    )?;
    let canonical = cansim_workspace_local::serialize_capture_workspace_json(&definition)?;
    let document = String::from_utf8(canonical).map_err(|e| e.to_string())?;
    let parsed: Value = serde_json::from_str(&document).map_err(|e| e.to_string())?;
    Ok(
        json!({"api_version":1,"scope":"document_only","validation":"configuration_only","workspace_id":definition.id(),"name":definition.name(),"policy":definition.policy().key(),"target":parsed["target"],"document":document,"installed":false,"grants_hardware_access":false,"capture_activation_implemented":false}),
    )
}
