//! Shared machine-readable projection of a virtual configured-node measurement.
use cansim_application::ConfiguredNodeReport;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub fn configured_document_sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn configured_measurement_json(report: &ConfiguredNodeReport, document_sha256: &str) -> Value {
    json!({"format":"cansim-configured-node-measurement-v1", "mode":"virtual", "hardware_access":false,
        "owner":"local-measurement", "clock":"virtual", "time_unit":"ms", "observation_time_unit":"ns",
        "document_sha256":document_sha256,"network":report.network,"running":report.running,"time_ms":report.time_ms,
        "observations":report.observations.iter().map(|o| json!({"sequence":o.sequence,"time_ns":o.time_ns,"source":o.source,"can_id":o.can_id,"data":o.data})).collect::<Vec<_>>(),
        "decisions":report.decisions.iter().map(|d| json!({"node_id":d.node_id,"input_sequence":d.input_sequence,"verdict":d.verdict,"locked":d.locked,"last_accepted_sequence":d.last_accepted_sequence})).collect::<Vec<_>>(),
        "receivers":report.receivers.iter().map(|r| json!({"id":r.id,"received":r.received})).collect::<Vec<_>>() })
}

/// Strict operation grammar shared by native, CLI and isolated MCP execution.
#[derive(serde::Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum ConfiguredOperation {
    Send { node_id: String },
    Advance { delta_ms: u64 },
}
impl ConfiguredOperation {
    pub fn apply(
        &self,
        measurement: &mut cansim_application::ConfiguredNodeMeasurement,
    ) -> Result<(), String> {
        match self {
            Self::Send { node_id } => measurement.send(node_id),
            Self::Advance { delta_ms } => measurement.advance_ms(*delta_ms),
        }
    }
}

pub const MAX_CONFIGURED_OPERATIONS: usize = 1024;
/// Execute explicit operations in an independent finite virtual owner.
pub fn run_configured_operations(
    bench: &cansim_application::ServoWorkbenchDefinition,
    operations: &[ConfiguredOperation],
) -> Result<ConfiguredNodeReport, String> {
    if operations.len() > MAX_CONFIGURED_OPERATIONS {
        return Err("operations must contain at most 1024 items".into());
    }
    let mut measurement = cansim_application::ConfiguredNodeMeasurement::start(bench)?;
    for (index, operation) in operations.iter().enumerate() {
        operation
            .apply(&mut measurement)
            .map_err(|e| format!("operation {index}: {e}"))?;
    }
    measurement.stop();
    Ok(measurement.report())
}
