//! Strict host-neutral query DTOs; nanoseconds cross JSON as decimal strings.
use cansim_application::{
    ConfiguredHistoryFilter, ConfiguredNodeObservation, query_configured_history,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ConfiguredHistoryFilterDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_id: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_ns: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_ns: Option<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ConfiguredHistoryQueryDto {
    pub job_id: String,
    pub filter: ConfiguredHistoryFilterDto,
    pub offset: usize,
    pub limit: usize,
}
#[derive(Deserialize)]
struct Observation {
    sequence: u64,
    time_ns: u64,
    source: String,
    can_id: u16,
    data: Vec<u8>,
}
fn time(value: &Option<String>) -> Result<Option<u64>, String> {
    value
        .as_ref()
        .map(|s| {
            if s.is_empty() || s.len() > 20 || !s.bytes().all(|c| c.is_ascii_digit()) {
                return Err("time must be an unsigned decimal nanosecond string".into());
            }
            s.parse().map_err(|_| "nanosecond time exceeds u64".into())
        })
        .transpose()
}
pub(crate) fn query_snapshot(
    snapshot: &Value,
    query: &ConfiguredHistoryQueryDto,
) -> Result<Value, String> {
    let filter = ConfiguredHistoryFilter {
        source: query.filter.source.clone(),
        can_id: query.filter.can_id,
        from_ns: time(&query.filter.from_ns)?,
        to_ns: time(&query.filter.to_ns)?,
    };
    let raw = snapshot["state"]["observations"]
        .as_array()
        .ok_or("missing original observations")?;
    let rows: Vec<_> = raw
        .iter()
        .map(|v| {
            let o: Observation = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
            Ok(ConfiguredNodeObservation {
                sequence: o.sequence,
                time_ns: o.time_ns,
                source: o.source,
                can_id: o.can_id,
                data: o.data,
            })
        })
        .collect::<Result<_, String>>()?;
    let page = query_configured_history(&rows, &filter, query.offset, query.limit)?;
    // Strings prevent JavaScript clients from rounding original u64 references.
    Ok(
        json!({"query":query,"job_id":query.job_id,"recording_id":snapshot["recording_id"],"document_sha256":snapshot["state"]["document_sha256"],"historical":true,"clock":"virtual","time_unit":"ns","frame_profile":"standard_classic_data","retained":rows.len(),"matched":page.matched,"next_offset":page.next_offset,"has_more":page.has_more,"rows":page.rows.iter().map(|o|json!({"sequence":o.sequence.to_string(),"time_ns":o.time_ns.to_string(),"source":o.source,"can_id":o.can_id,"data":o.data})).collect::<Vec<_>>()}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_time_and_sequence_survive_json_without_number_rounding() {
        let snapshot = json!({"state":{"observations":[{"sequence":u64::MAX,"time_ns":u64::MAX,"source":"a","can_id":1,"data":[42]}]}});
        let mut q = ConfiguredHistoryQueryDto {
            job_id: "j".into(),
            filter: ConfiguredHistoryFilterDto {
                from_ns: Some(u64::MAX.to_string()),
                ..Default::default()
            },
            offset: 0,
            limit: 1,
        };
        let p = query_snapshot(&snapshot, &q).unwrap();
        assert_eq!(p["rows"][0]["sequence"], u64::MAX.to_string());
        assert_eq!(p["rows"][0]["time_ns"], u64::MAX.to_string());
        for bad in ["-1", "+1", "1.0", "18446744073709551616"] {
            q.filter.from_ns = Some(bad.into());
            assert!(query_snapshot(&snapshot, &q).is_err());
        }
    }
}
