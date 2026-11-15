//! Attached configured operations; never constructs a fallback simulation.
use crate::{Backend, Empty, McpServer, params};
use cansim_workspace_local::{ConfiguredOperation, ConfiguredScopeDto, ConfiguredWorkspace};
use serde::Deserialize;
use serde_json::{Value, json, value::RawValue};
use std::sync::{Arc, Mutex, atomic::Ordering};

pub type ConfiguredOwner = Arc<Mutex<ConfiguredWorkspace>>;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start {
    scope: ConfiguredScopeDto,
    document: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Operate {
    scope: ConfiguredScopeDto,
    session_id: String,
    operation: ConfiguredOperation,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stop {
    scope: ConfiguredScopeDto,
    session_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArchiveJob {
    job_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArchiveOpen {
    recording_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArchivePage {
    job_id: String,
    field: String,
    offset: usize,
    limit: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    session_id: String,
    offset: usize,
    limit: usize,
}

// The API returns bounded projections, not an unbounded response or a second
// journal. Original sequence/time and exact retained counts survive truncation.
fn bounded(mut value: Value) -> Value {
    if let Some(current) = value.get_mut("current").and_then(Value::as_object_mut)
        && let Some(state) = current.get_mut("state")
    {
        *state = bounded(state.take());
    }
    for key in ["result", "recording_job"] {
        if let Some(nested) = value.get_mut(key) {
            *nested = bounded(nested.take());
        }
    }
    if let Some(state) = value.get_mut("state") {
        *state = bounded(state.take());
    }
    for field in ["observations", "decisions"] {
        if let Some(rows) = value.get_mut(field).and_then(Value::as_array_mut) {
            let count = rows.len();
            let omitted = count.saturating_sub(128);
            rows.drain(..omitted);
            value[format!("{field}_retained")] = json!(count);
            value[format!("{field}_omitted")] = json!(omitted);
        }
    }
    if let Some(rows) = value
        .pointer_mut("/project/signal_samples")
        .and_then(Value::as_array_mut)
    {
        let omitted = rows.len().saturating_sub(128);
        rows.drain(..omitted);
        value["project"]["signal_samples_omitted"] = json!(omitted);
    }
    value
}
impl McpServer {
    pub(crate) fn has_configured(&self) -> bool {
        match &self.backend {
            Backend::Desktop(c) => c.info().configured_available,
            _ => self.configured.is_some(),
        }
    }
    pub(crate) fn configured_call(&self, name: &str, raw: &RawValue) -> Result<Value, String> {
        let Backend::Shared { lease, .. } = &self.backend else {
            return Err("shared configured owner unavailable".into());
        };
        let mut owner = self
            .configured
            .as_ref()
            .ok_or("configured capability unavailable")?
            .lock()
            .map_err(|_| "configured owner poisoned")?;
        if !lease.load(Ordering::Acquire) {
            return Err("desktop AI access is disabled".into());
        }
        let value = match name {
            "cansim_configured_inspect" => {
                let _: Empty = params(Some(raw))?;
                owner.inspect()?
            }
            "cansim_configured_archive_list" => {
                let _: Empty = params(Some(raw))?;
                owner.archive_list()?
            }
            "cansim_configured_archive_open" => {
                let p: ArchiveOpen = params(Some(raw))?;
                owner.archive_open(&p.recording_id)?
            }
            "cansim_configured_archive_page" => {
                let p: ArchivePage = params(Some(raw))?;
                owner.archive_page(&p.job_id, &p.field, p.offset, p.limit)?
            }
            "cansim_configured_archive_query" => {
                let p: cansim_workspace_local::ConfiguredHistoryQueryDto = params(Some(raw))?;
                owner.archive_query(&p)?
            }
            "cansim_configured_archive_job" => {
                let p: ArchiveJob = params(Some(raw))?;
                owner.archive_job(&p.job_id)?
            }
            "cansim_configured_page" => {
                let p: Page = params(Some(raw))?;
                if !(1..=128).contains(&p.limit) {
                    return Err("page limit must be 1..128".into());
                }
                let state = owner.get(&p.session_id)?;
                let rows = state["observations"]
                    .as_array()
                    .ok_or("missing observations")?;
                if p.offset > rows.len() {
                    return Err("page offset beyond retained history".into());
                }
                let end = p.offset.saturating_add(p.limit).min(rows.len());
                return Ok(
                    json!({"session_id":p.session_id,"scope":state["scope"],"document_sha256":state["document_sha256"],"observations":rows[p.offset..end],"next_offset":end,"retained":rows.len(),"has_more":end<rows.len(),"clock":"virtual","observation_time_unit":"ns"}),
                );
            }
            _ if !self.allow_control => return Err("virtual control permission required".into()),
            "cansim_configured_archive_save" => {
                let p: Stop = params(Some(raw))?;
                owner.archive_save(&p.scope, &p.session_id)?
            }
            "cansim_configured_start" => {
                let p: Start = params(Some(raw))?;
                owner.start(&p.scope, &p.document, None)?
            }
            "cansim_configured_operate" => {
                let p: Operate = params(Some(raw))?;
                owner.operate(&p.scope, &p.session_id, p.operation)?
            }
            "cansim_configured_stop" => {
                let p: Stop = params(Some(raw))?;
                owner.stop(&p.scope, &p.session_id)?
            }
            _ => return Err("unknown configured tool".into()),
        };
        Ok(bounded(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_application::SharedVirtualWorkspace;
    use std::sync::{Barrier, atomic::AtomicBool};
    #[test]
    fn queued_configured_call_rechecks_revocation_under_its_owner_lock() {
        let configured = Arc::new(Mutex::new(ConfiguredWorkspace::default()));
        let lease = Arc::new(AtomicBool::new(true));
        let mut server = McpServer::shared(
            Arc::new(Mutex::new(SharedVirtualWorkspace::default())),
            lease.clone(),
            true,
        )
        .unwrap();
        server.configured = Some(configured.clone());
        let guard = configured.lock().unwrap();
        let scope = serde_json::to_value(guard.scope()).unwrap();
        let args = serde_json::value::to_raw_value(&json!({"scope":scope,"document":include_str!("../../../examples/servo-workbench/body-can.bench.json")})).unwrap();
        let barrier = Arc::new(Barrier::new(2));
        let worker_barrier = barrier.clone();
        let thread = std::thread::spawn(move || {
            worker_barrier.wait();
            server.configured_call("cansim_configured_start", &args)
        });
        barrier.wait();
        // Same barrier used by bridge close: revoke before releasing the lock
        // to a call which was already waiting to enter this configured owner.
        lease.store(false, Ordering::Release);
        drop(guard);
        assert!(thread.join().unwrap().unwrap_err().contains("disabled"));
        assert!(configured.lock().unwrap().current().unwrap().is_none());
    }
    #[test]
    fn projected_tail_has_exact_omissions_without_rewriting_sequences() {
        let raw = json!({"observations":(0..1024).map(|i|json!({"sequence":i*3})).collect::<Vec<_>>(),"decisions":[]});
        let value = bounded(raw);
        assert_eq!(value["observations_retained"], 1024);
        assert_eq!(value["observations_omitted"], 896);
        assert_eq!(value["observations"][0]["sequence"], 896 * 3);
        assert_eq!(value["observations"].as_array().unwrap().len(), 128);
    }
}
