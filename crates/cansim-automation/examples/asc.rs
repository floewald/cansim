//! Explicit offline stdin/stdout conversion; no arbitrary filesystem or hardware access.
use std::io::{self, Read};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let mut source = String::new();
    io::stdin().take(32769).read_to_string(&mut source)?;
    let output = match mode.as_str() {
        "inspect" => cansim_automation::inspect_asc_json(&source)?,
        "export-frames-only" => cansim_automation::export_asc_json(&source, true)?,
        _ => {
            return Err(
                "usage: asc inspect|export-frames-only < input.asc (JSON on stdout)".into(),
            );
        }
    };
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
