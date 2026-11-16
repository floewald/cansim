//! Strict inert scenario document adapter. No paths, scripts or current owner.
use crate::{ConfiguredOperation, configured_document_sha256, parse_servo_workbench_json};
use cansim_application::{ScenarioAssertion, ScenarioStep};
use serde::Deserialize;
use serde_json::{Value, json};
pub const MAX_SCENARIO_BYTES: usize = 32768;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u8,
    scenario_id: String,
    ticket_reference: String,
    bench_document: String,
    operations: Vec<ConfiguredOperation>,
    assertions: Vec<Assertion>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Assertion {
    id: String,
    source: String,
    can_id: Option<u16>,
    data: Option<Vec<u8>>,
    from_ms: u64,
    to_ms: u64,
    expected: usize,
}
fn parse(
    document: &str,
) -> Result<
    (
        Document,
        cansim_application::ServoWorkbenchDefinition,
        Vec<ScenarioStep>,
        Vec<ScenarioAssertion>,
    ),
    String,
> {
    if document.len() > MAX_SCENARIO_BYTES {
        return Err("scenario document exceeds 32768 UTF-8 bytes".into());
    }
    let d: Document = serde_json::from_str(document).map_err(|e| e.to_string())?;
    if d.version != 1
        || d.scenario_id.is_empty()
        || d.scenario_id.len() > 64
        || !d
            .scenario_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
        || d.ticket_reference.len() > 256
        || d.ticket_reference.chars().any(char::is_control)
    {
        return Err("invalid scenario version/identity/ticket reference".into());
    }
    // The bounded v1 scenario reply cannot retain a maximum FD trace safely.
    // Defer all v4 scenarios until its result and assertions are versioned.
    let bench_json: Value = serde_json::from_str(&d.bench_document).map_err(|e| e.to_string())?;
    if bench_json["version"] == 4 {
        return Err("configured scenarios do not yet support v4 FD benches".into());
    }
    let bench = parse_servo_workbench_json(d.bench_document.as_bytes())?;
    let steps = d
        .operations
        .iter()
        .map(|o| match o {
            ConfiguredOperation::Send { node_id } => ScenarioStep::Send(node_id.clone()),
            ConfiguredOperation::Advance { delta_ms } => ScenarioStep::Advance(*delta_ms),
        })
        .collect::<Vec<_>>();
    let checks = d
        .assertions
        .iter()
        .map(|c| ScenarioAssertion {
            id: c.id.clone(),
            source: c.source.clone(),
            can_id: c.can_id,
            data: c.data.clone(),
            from_ms: c.from_ms,
            to_ms: c.to_ms,
            expected: c.expected,
        })
        .collect::<Vec<_>>();
    cansim_application::validate_configured_scenario(&bench, &steps, &checks)?;
    Ok((d, bench, steps, checks))
}
pub fn validate_scenario_json(document: &str) -> Result<Value, String> {
    let (d, bench, steps, checks) = parse(document)?;
    Ok(
        json!({"valid":true,"document":document,"scenario_id":d.scenario_id,"ticket_reference":d.ticket_reference,"scenario_sha256":configured_document_sha256(document.as_bytes()),"definition_sha256":configured_document_sha256(d.bench_document.as_bytes()),"network":bench.spec().network,"operation_count":steps.len(),"assertion_count":checks.len(),"mode":"virtual","hardware_access":false}),
    )
}
pub fn run_scenario_json(document: &str) -> Result<Value, String> {
    let (d, bench, steps, checks) = parse(document)?;
    let r = cansim_application::run_configured_scenario(&bench, &steps, &checks)?;
    // This identifies selected source inputs, not a binary/compiler fingerprint.
    let implementation = concat!(
        include_str!("../../cansim-application/src/configured_scenario.rs"),
        include_str!("../../cansim-application/src/configured_node_measurement.rs"),
        include_str!("../../cansim-application/src/virtual_lock.rs"),
        include_str!("../../../Cargo.lock")
    );
    // A source dictionary and column-labelled rows preserve every original fact
    // while keeping the maximum report below the attached MCP reply boundary.
    let sources: Vec<_> = bench.spec().nodes.iter().map(|n| n.id.as_str()).collect();
    Ok(
        json!({"format":"cansim-configured-scenario-report-v1","scenario_id":d.scenario_id,"ticket_reference":d.ticket_reference,"scenario_sha256":configured_document_sha256(document.as_bytes()),"definition_sha256":configured_document_sha256(d.bench_document.as_bytes()),"implementation_source_sha256":configured_document_sha256(implementation.as_bytes()),"implementation_identity_scope":"scenario, configured engine, lock receiver source and dependency lock; not binary identity","mode":"virtual","hardware_access":false,"clock":"virtual","observation_time_unit":"ns","window_time_unit":"ms","initial_state":"fresh configured engine at virtual time zero","verdict":r.verdict,"completed_operations":r.completed_operations,"execution_error":r.execution_error,"time_ms":r.time_ms,
    "sources":sources,"trace_columns":["sequence","time_ns","source_index","can_id","data"],"observations":r.observations.iter().map(|o|json!([o.sequence,o.time_ns,sources.iter().position(|s|*s==o.source),o.can_id,o.data])).collect::<Vec<_>>(),
    "checks":r.checks.iter().map(|c|json!({"id":c.id,"verdict":c.verdict,"actual":c.actual,"expected":c.expected,"first_sequence":c.first_sequence,"last_sequence":c.last_sequence})).collect::<Vec<_>>() }),
    )
}
