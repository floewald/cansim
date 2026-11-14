use base64::{Engine, engine::general_purpose::STANDARD};
use cansim_application::{TraceDirection, TraceLoss, TraceSource};
use serde_json::{Value, json};
fn decode(source: &str) -> Result<Vec<u8>, String> {
    // Bound allocation before the decoder; the last base64 group can add one excess byte.
    if source.len() > 43692 {
        return Err("base64 input exceeds43692 bytes".into());
    }
    let bytes = STANDARD
        .decode(source)
        .map_err(|e| format!("invalid base64: {e}"))?;
    if bytes.len() > 32768 {
        return Err("BLF input exceeds32768 bytes".into());
    }
    Ok(bytes)
}
fn reference(source: &TraceSource) -> Value {
    match source {
        TraceSource::Line(line) => json!({"kind":"text_line","line":line}),
        TraceSource::BinaryHeader { byte_offset } => {
            json!({"kind":"binary_header","byte_offset":byte_offset})
        }
        TraceSource::ContainerObject {
            container_file_offset,
            uncompressed_offset,
            object_index,
        } => {
            json!({"kind":"container_object","container_file_offset":container_file_offset,"uncompressed_offset":uncompressed_offset,"object_index":object_index})
        }
    }
}
fn losses(values: &[TraceLoss]) -> Value {
    json!(
        values
            .iter()
            .map(|l| json!({"source":reference(&l.source),"description":l.description}))
            .collect::<Vec<_>>()
    )
}
pub fn inspect_blf_json(source: &str) -> Result<Value, String> {
    let bytes = decode(source)?;
    let r = cansim_application::inspect_binary_can_trace(&cansim_trace_blf::BlfCodec, &bytes)?;
    Ok(
        json!({"api_version":1,"profile":r.profile,"source_digest":r.source_digest,"ownership":"isolated_import","capture_fidelity":"unknown_external","clock":"blf_offset_nanoseconds","losses":losses(&r.losses),"frames":r.records.iter().map(|f|json!({"source":reference(&f.source),"at_ns":f.at_ns.to_string(),"channel":f.channel,"direction":if f.direction==TraceDirection::Rx{"Rx"}else{"Tx"},"frame":crate::projection::frame(&f.frame)})).collect::<Vec<_>>() }),
    )
}
pub fn export_blf_json(source: &str, accept_metadata_loss: bool) -> Result<Value, String> {
    let bytes = decode(source)?;
    let r = cansim_application::export_binary_can_trace(
        &cansim_trace_blf::BlfCodec,
        &bytes,
        accept_metadata_loss,
    )?;
    Ok(
        json!({"api_version":1,"source_digest":r.source_digest,"data_base64":STANDARD.encode(r.document),"losses":losses(&r.losses),"synthetic_metadata":r.synthetic_metadata,"saved":false}),
    )
}
