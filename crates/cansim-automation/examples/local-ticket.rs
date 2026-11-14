//! Explicit isolated LOCAL-001 execution with the same result as desktop/MCP.
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [model, case] = args.as_slice() else {
        return Err("usage: local-ticket <faulty|corrected> <missing|at_deadline|wrong_bus|extended_id|wrong_form|wrong_length|evidence_gap>".into());
    };
    let report = cansim_application::run_local_ticket_named(model, case)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&cansim_automation::local_ticket_report_json(&report))
            .map_err(|e| e.to_string())?
    );
    Ok(())
}
