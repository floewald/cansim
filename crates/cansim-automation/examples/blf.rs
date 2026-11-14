//! Raw binary stdin, structured JSON stdout; no implicit file writes.
use base64::{Engine, engine::general_purpose::STANDARD};
use std::io::{self, Read};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    io::stdin().take(32769).read_to_end(&mut bytes)?;
    if bytes.len() > 32768 {
        return Err("BLF input exceeds32768 bytes".into());
    }
    let source = STANDARD.encode(bytes);
    let value = match std::env::args().nth(1).as_deref() {
        Some("inspect") => cansim_automation::inspect_blf_json(&source)?,
        Some("export-frames-only") => cansim_automation::export_blf_json(&source, true)?,
        _ => {
            return Err(
                "usage: blf inspect|export-frames-only < input.blf (JSON on stdout)".into(),
            );
        }
    };
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}
