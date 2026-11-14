#![forbid(unsafe_code)]

use cansim_automation::{McpServer, serve};
use std::path::PathBuf;

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut path = None;
    let mut endpoint = None;
    let mut control = false;
    let mut physical_capture = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--allow-virtual-control" if !control => control = true,
            "--allow-physical-capture" if !physical_capture => physical_capture = true,
            "--workspace" if path.is_none() => {
                path = Some(PathBuf::from(
                    args.next()
                        .ok_or("--workspace requires an absolute generated JSON file")?,
                ));
            }
            "--desktop-endpoint" if endpoint.is_none() => {
                endpoint =
                    Some(args.next().ok_or(
                        "--desktop-endpoint requires an enabled desktop loopback endpoint",
                    )?);
            }
            "--help" => {
                // stdout remains protocol-only even for a mistaken client launch.
                eprintln!(
                    "cansim-automation [--workspace ABSOLUTE_JSON | --desktop-endpoint HOST:PORT] [--allow-virtual-control] [--allow-physical-capture]\nLocal MCP stdio; read-only by default. Desktop attachment requires CANSIM_DESKTOP_TOKEN in the environment; never put it in argv. Client control cannot widen desktop permission. Physical capture additionally requires an enabled desktop capture capability and separate operator workspace grant; no application TX/reset/flash or runtime Python. EOF closes only this client; an attached desktop run stays intact."
                );
                return Ok(());
            }
            _ => return Err(format!("unsupported/duplicate option: {arg}")),
        }
    }
    if endpoint.is_some() && path.is_some() {
        return Err("--workspace and --desktop-endpoint are mutually exclusive; no independent fallback is allowed".into());
    }
    if physical_capture && endpoint.is_none() {
        return Err("--allow-physical-capture requires explicit desktop attachment".into());
    }
    let mut server = if let Some(endpoint) = endpoint {
        let credential = std::env::var("CANSIM_DESKTOP_TOKEN")
            .map_err(|_| "desktop attachment requires CANSIM_DESKTOP_TOKEN")?;
        McpServer::attach_with_capture(&endpoint, &credential, control, physical_capture)?
    } else {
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
        McpServer::new(definition, control)
    };
    serve(
        &mut server,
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
