//! Validate a proposed capture workspace; never install it or open a device.
use std::io::{self, Read};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    io::stdin().take(8193).read_to_end(&mut bytes)?;
    if bytes.len() > 8192 {
        return Err("capture workspace exceeds 8192 bytes".into());
    }
    let report = cansim_automation::inspect_capture_workspace_json(std::str::from_utf8(&bytes)?)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
