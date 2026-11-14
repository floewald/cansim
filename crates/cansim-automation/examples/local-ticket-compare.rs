//! Same bounded comparison as native/MCP; stdout is an owned local report.
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        return Err("usage: local-ticket-compare <baseline> <candidate> <case> [case...]".into());
    }
    let cases: Vec<_> = args[2..].iter().map(String::as_str).collect();
    let report = cansim_application::compare_local_ticket_named(&args[0], &args[1], &cases)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&cansim_automation::local_ticket_batch_json(&report))
            .map_err(|e| e.to_string())?
    );
    Ok(())
}
