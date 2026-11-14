//! Composition root for the native ASC adapter and shared application port.
use cansim_application::{TraceDirection, TraceLoss};
use serde_json::{Value, json};
fn losses(values: &[TraceLoss]) -> Value {
    json!(
        values
            .iter()
            .map(|l| json!({"source_line":l.source.text_line(),"description":l.description}))
            .collect::<Vec<_>>()
    )
}
pub fn inspect_asc_json(source: &str) -> Result<Value, String> {
    let r = cansim_application::inspect_can_trace(&cansim_trace_asc::AscCodec, source)?;
    Ok(
        json!({"api_version":1,"profile":r.profile,"source_digest":r.source_digest,
        "ownership":"isolated_import","capture_fidelity":"unknown_external","clock":"asc_absolute_offset_ns","timestamp_precision_ns":"1000",
        "losses":losses(&r.losses),"frames":r.records.iter().map(|f|json!({"source_line":f.source.text_line(),"at_ns":f.at_ns.to_string(),"channel":f.channel,"direction":if f.direction==TraceDirection::Rx{"Rx"}else{"Tx"},"frame":crate::projection::frame(&f.frame)})).collect::<Vec<_>>() }),
    )
}
pub fn export_asc_json(source: &str, accept_metadata_loss: bool) -> Result<Value, String> {
    let r = cansim_application::export_can_trace(
        &cansim_trace_asc::AscCodec,
        source,
        accept_metadata_loss,
    )?;
    Ok(
        json!({"api_version":1,"source_digest":r.source_digest,"document":r.document,"losses":losses(&r.losses),"synthetic_metadata":r.synthetic_metadata,"saved":false}),
    )
}
