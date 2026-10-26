#![forbid(unsafe_code)]

use cansim_automation::{McpServer, serve};
use std::path::PathBuf;

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut path = None;
    let mut control = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--allow-virtual-control" if !control => control = true,
            "--workspace" if path.is_none() => {
                path = Some(PathBuf::from(
                    args.next()
                        .ok_or("--workspace requires an absolute generated JSON file")?,
                ));
            }
            "--help" => {
                // stdout remains protocol-only even for a mistaken client launch.
                eprintln!(
                    "cansim-automation [--workspace ABSOLUTE_JSON] [--allow-virtual-control]\nLocal MCP stdio; read-only by default. Separate finite virtual session, no hardware. Stop this process normally via stdin EOF. No saved recording or runtime Python."
                );
                return Ok(());
            }
            _ => return Err(format!("unsupported/duplicate option: {arg}")),
        }
    }
    let definition = if let Some(path) = path {
        if !path.is_absolute() {
            return Err("--workspace must be absolute".into());
        }
        cansim_workspace_local::read_motor_workspace(&path)?
    } else {
        cansim_workspace_local::parse_motor_workspace_json(include_bytes!(
            "../../../examples/motor-workspace/bench.workspace.json"
        ))?
    };
    serve(
        &mut McpServer::new(definition, control),
        std::io::stdin().lock(),
        std::io::stdout().lock(),
    )
    .map_err(|e| e.to_string())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Cansim virtual MCP: {error}");
        std::process::exit(1);
    }
}
