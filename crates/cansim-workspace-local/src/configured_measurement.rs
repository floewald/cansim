//! Shared machine-readable projection of a virtual configured-node measurement.
use cansim_application::{ConfiguredNodeObservation, ConfiguredNodeReport, ServoWorkbenchCanMode};
use cansim_core::{CanFdFlags, ErrorStateIndicator, FdDataLength};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub fn configured_document_sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn configured_measurement_json(report: &ConfiguredNodeReport, document_sha256: &str) -> Value {
    let fd_mode = report.can_mode == ServoWorkbenchCanMode::Fd;
    let format = if fd_mode {
        "cansim-configured-node-measurement-v2"
    } else {
        "cansim-configured-node-measurement-v1"
    };
    json!({"format":format, "mode":"virtual", "hardware_access":false,
        "owner":"local-measurement", "clock":"virtual", "time_unit":"ms", "observation_time_unit":"ns",
        "document_sha256":document_sha256,"network":report.network,"running":report.running,"time_ms":report.time_ms,
        "observations":report.observations.iter().map(|o| observation_json(o, fd_mode)).collect::<Vec<_>>(),
        "decisions":report.decisions.iter().map(|d| json!({"node_id":d.node_id,"input_sequence":d.input_sequence,"verdict":d.verdict,"locked":d.locked,"last_accepted_sequence":d.last_accepted_sequence})).collect::<Vec<_>>(),
        "receivers":report.receivers.iter().map(|r| json!({"id":r.id,"received":r.received})).collect::<Vec<_>>() })
}

pub(crate) fn observation_json(o: &ConfiguredNodeObservation, versioned: bool) -> Value {
    let mut row = json!({"sequence":o.sequence,"time_ns":o.time_ns,"source":o.source,"can_id":o.can_id,"data":o.data});
    if versioned {
        row["frame_form"] = json!(if o.fd.is_some() {
            "fd_data"
        } else {
            "classic_data"
        });
        row["dlc"] = json!(o.dlc());
        row["fd_flags"] = match o.fd {
            Some(f) => {
                json!({"bit_rate_switch":f.bit_rate_switch(),"error_state_indicator":f.error_state_indicator() == ErrorStateIndicator::ErrorPassive})
            }
            None => Value::Null,
        };
    }
    row
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredObservation {
    sequence: u64,
    time_ns: u64,
    source: String,
    can_id: u16,
    data: Vec<u8>,
    #[serde(default)]
    frame_form: Option<String>,
    #[serde(default)]
    dlc: Option<u8>,
    #[serde(default)]
    fd_flags: Option<StoredFlags>,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredFlags {
    bit_rate_switch: bool,
    error_state_indicator: bool,
}

/// Decode the versioned row without ever guessing a frame form from its length.
pub(crate) fn observation_from_json(
    value: &Value,
    versioned: bool,
) -> Result<ConfiguredNodeObservation, String> {
    let fields = value.as_object().ok_or("invalid observation")?;
    let metadata = ["frame_form", "dlc", "fd_flags"];
    if metadata
        .iter()
        .any(|k| fields.contains_key(*k) != versioned)
    {
        return Err("invalid observation version fields".into());
    }
    let row: StoredObservation =
        serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    if row.can_id > 0x7ff {
        return Err("invalid standard identifier".into());
    }
    let fd = if versioned {
        match (row.frame_form.as_deref(), row.dlc, row.fd_flags) {
            (Some("classic_data"), Some(dlc), None)
                if row.data.len() <= 8 && usize::from(dlc) == row.data.len() =>
            {
                None
            }
            (Some("fd_data"), Some(dlc), Some(flags))
                if FdDataLength::from_payload_length(row.data.len())
                    .is_ok_and(|len| len.dlc() == dlc) =>
            {
                Some(CanFdFlags::new(
                    flags.bit_rate_switch,
                    if flags.error_state_indicator {
                        ErrorStateIndicator::ErrorPassive
                    } else {
                        ErrorStateIndicator::ErrorActive
                    },
                ))
            }
            _ => return Err("invalid frame form, DLC or flags".into()),
        }
    } else {
        if row.data.len() > 8 {
            return Err("invalid classic payload".into());
        }
        None
    };
    let observation = ConfiguredNodeObservation {
        sequence: row.sequence,
        time_ns: row.time_ns,
        source: row.source,
        can_id: row.can_id,
        data: row.data,
        fd,
    };
    observation.frame()?;
    Ok(observation)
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

#[cfg(test)]
mod fd_projection_tests {
    use super::*;
    #[test]
    fn fd_rows_require_exact_dlc_and_flags() {
        let row = json!({"sequence":1,"time_ns":0,"source":"n","can_id":1,"data":vec![7;64],"frame_form":"fd_data","dlc":15,"fd_flags":{"bit_rate_switch":true,"error_state_indicator":false}});
        assert!(observation_from_json(&row, true).is_ok());
        let mut bad = row.clone();
        bad["dlc"] = json!(14);
        assert!(observation_from_json(&bad, true).is_err());
        bad = row.clone();
        bad["data"] = json!(vec![0; 9]);
        assert!(observation_from_json(&bad, true).is_err());
        bad = row;
        bad["fd_flags"]["bit_rate_switch"] = json!("true");
        assert!(observation_from_json(&bad, true).is_err());
    }
}
