//! Private bounded stopped-run snapshots. Storage jobs never own a simulation.
use crate::{configured_document_sha256, parse_servo_workbench_json};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
const MAX_BYTES: u64 = 8 * 1024 * 1024;
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    format: String,
    payload: String,
    sha256: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    document: String,
    session_id: String,
    state: Value,
}

pub(crate) fn recording_id(session: &str) -> String {
    configured_document_sha256(session.as_bytes())
}
fn checked_id(id: &str) -> Result<(), String> {
    if id.len() != 64
        || !id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err("invalid configured recording ID".into());
    }
    Ok(())
}
fn validate(s: &Snapshot) -> Result<(), String> {
    let bench = parse_servo_workbench_json(s.document.as_bytes())?;
    let state = &s.state;
    let versioned = match state["format"].as_str() {
        Some("cansim-configured-node-measurement-v1")
            if bench.spec().can_mode == cansim_application::ServoWorkbenchCanMode::Classic =>
        {
            false
        }
        Some("cansim-configured-node-measurement-v2")
            if bench.spec().can_mode == cansim_application::ServoWorkbenchCanMode::Fd =>
        {
            true
        }
        _ => return Err("configured archive version/mode mismatch".into()),
    };
    if state["mode"] != "virtual"
        || state["hardware_access"] != false
        || state["running"] != false
        || state["clock"] != "virtual"
        || state["document_sha256"] != configured_document_sha256(s.document.as_bytes())
        || state["network"] != bench.spec().network
    {
        return Err("configured archive identity/profile mismatch".into());
    }
    let rows = state["observations"]
        .as_array()
        .ok_or("missing original observations")?;
    if rows.len() > 1024 {
        return Err("configured archive exceeds source frame bound".into());
    }
    let mut prior = 0;
    let mut time = 0;
    for row in rows {
        let observation = crate::configured_measurement::observation_from_json(row, versioned)?;
        let sequence = observation.sequence;
        let at = observation.time_ns;
        if sequence <= prior
            || at < time
            || !bench
                .spec()
                .nodes
                .iter()
                .any(|n| observation.source == n.id)
        {
            return Err("invalid original observation".into());
        }
        prior = sequence;
        time = at;
    }
    if state["time_ms"]
        .as_u64()
        .and_then(|ms| ms.checked_mul(1_000_000))
        .is_none_or(|end| time > end)
    {
        return Err("invalid terminal time".into());
    }
    let decisions = state["decisions"].as_array().ok_or("missing decisions")?;
    if decisions.len() > 1024 * bench.spec().nodes.len() {
        return Err("decision count exceeds source bound".into());
    }
    for d in decisions {
        if !rows
            .iter()
            .any(|row| row["sequence"] == d["input_sequence"])
            || !bench.spec().nodes.iter().any(|n| d["node_id"] == n.id)
        {
            return Err("decision references unknown observation/node".into());
        }
    }
    Ok(())
}
pub(crate) fn save(
    root: &Path,
    document: String,
    session_id: String,
    state: Value,
) -> Result<Value, String> {
    let snapshot = Snapshot {
        document,
        session_id,
        state,
    };
    validate(&snapshot)?;
    let id = recording_id(&snapshot.session_id);
    let payload = serde_json::to_string(&snapshot).map_err(|e| e.to_string())?;
    let envelope = Envelope {
        format: if snapshot.state["format"] == "cansim-configured-node-measurement-v2" {
            "cansim-configured-archive-v2"
        } else {
            "cansim-configured-archive-v1"
        }
        .into(),
        sha256: configured_document_sha256(payload.as_bytes()),
        payload,
    };
    let bytes = serde_json::to_vec(&envelope).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("configured archive exceeds 8 MiB".into());
    }
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let target = root.join(format!("{id}.cscr"));
    if target.try_exists().map_err(|e| e.to_string())? {
        return Err("recording already exists; never overwrite".into());
    }
    let pending = root.join(format!("{id}.pending"));
    let mut writer = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&pending)
        .map_err(|e| e.to_string())?;
    writer
        .write_all(&bytes)
        .and_then(|_| writer.sync_all())
        .map_err(|e| e.to_string())?;
    drop(writer);
    let verified = read_snapshot(&pending)?;
    if verified.session_id != snapshot.session_id {
        return Err("archive read-back identity mismatch".into());
    }
    // Hard-link publication is create-new (unlike rename-overwrite). Keep the
    // pending marker until publication succeeds. A surviving marker is never
    // labelled a completed artifact, even when the complete target also exists.
    fs::hard_link(&pending, &target).map_err(|e| e.to_string())?;
    fs::remove_file(&pending).map_err(|e| e.to_string())?;
    Ok(
        json!({"recording_id":id,"bytes":bytes.len(),"disposition":"saved-stopped-run","observations":snapshot.state["observations"].as_array().map(Vec::len),"durability":"file-sync-and-read-back; not universal power-loss durability"}),
    )
}
fn read_snapshot(path: &Path) -> Result<Snapshot, String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > MAX_BYTES {
        return Err("invalid or oversized configured artifact".into());
    }
    let file = OpenOptions::new()
        .read(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("configured artifact grew beyond limit".into());
    }
    let envelope: Envelope = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if !matches!(
        envelope.format.as_str(),
        "cansim-configured-archive-v1" | "cansim-configured-archive-v2"
    ) || envelope.sha256 != configured_document_sha256(envelope.payload.as_bytes())
    {
        return Err("configured archive integrity failure".into());
    }
    let snapshot: Snapshot = serde_json::from_str(&envelope.payload).map_err(|e| e.to_string())?;
    validate(&snapshot)?;
    if (envelope.format == "cansim-configured-archive-v2")
        != (snapshot.state["format"] == "cansim-configured-node-measurement-v2")
    {
        return Err("configured archive envelope/version mismatch".into());
    }
    Ok(snapshot)
}
pub(crate) fn open(root: &Path, id: &str) -> Result<Value, String> {
    checked_id(id)?;
    if root
        .join(format!("{id}.pending"))
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        return Err("configured recording publication incomplete".into());
    }
    let s = read_snapshot(&root.join(format!("{id}.cscr")))?;
    if recording_id(&s.session_id) != id {
        return Err("recording ID mismatch".into());
    }
    Ok(
        json!({"recording_id":id,"document":s.document,"session_id":s.session_id,"state":s.state,"disposition":"saved-stopped-run","historical":true}),
    )
}
pub(crate) fn list(root: &Path) -> Result<Value, String> {
    let entries = match fs::read_dir(root) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(json!({"recordings":[],"truncated":false}));
        }
        Err(e) => return Err(e.to_string()),
    };
    let mut names = Vec::new();
    let mut scanned = 0;
    let mut truncated = false;
    for entry in entries {
        scanned += 1;
        if scanned > 4096 {
            truncated = true;
            break;
        }
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if let Some(id) = name.strip_suffix(".cscr") {
            if checked_id(id).is_err() {
                continue;
            }
            if names.len() == 128 {
                truncated = true;
                break;
            }
            names.push(id.to_owned());
        }
    }
    names.sort();
    Ok(
        json!({"recordings":names.into_iter().map(|id|json!({"id":id,"verified":false})).collect::<Vec<_>>(),"truncated":truncated,"scan_limit":4096,"candidate_limit":128}),
    )
}
#[derive(Default)]
pub(crate) struct ArchiveJobs {
    next: u64,
    jobs: VecDeque<(String, Arc<Mutex<Value>>)>,
    pub root: Option<PathBuf>,
}
impl ArchiveJobs {
    pub fn get(&self, id: &str) -> Result<Value, String> {
        self.jobs
            .iter()
            .find(|(key, _)| key == id)
            .ok_or("unknown recording job")?
            .1
            .lock()
            .map(|v| v.clone())
            .map_err(|_| "recording job poisoned".into())
    }
    pub fn latest(&self) -> Result<Option<Value>, String> {
        self.jobs.back().map(|(id, _)| self.get(id)).transpose()
    }
    pub fn busy(&self) -> bool {
        self.jobs
            .iter()
            .any(|(_, v)| v.lock().map_or(true, |v| v["phase"] == "running"))
    }
    pub fn root(&self) -> Result<PathBuf, String> {
        self.root
            .clone()
            .ok_or_else(|| "host recording directory is not configured".into())
    }
    pub fn admit(
        &mut self,
        instance: &str,
        kind: &str,
        work: impl FnOnce() -> Result<Value, String> + Send + 'static,
    ) -> Result<Value, String> {
        if self.busy() {
            return Err("recording job busy; inspect instead of retrying".into());
        }
        self.next = self
            .next
            .checked_add(1)
            .ok_or("recording job identity exhausted")?;
        let id = format!("{instance}:archive:{}", self.next);
        let initial = json!({"id":id,"kind":kind,"phase":"running","result":null,"error":null});
        let state = Arc::new(Mutex::new(initial.clone()));
        let worker = state.clone();
        std::thread::Builder::new()
            .name("configured-recording".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
                    .unwrap_or_else(
                        |_| Err("recording worker panicked; completion unknown".into()),
                    );
                if let Ok(mut s) = worker.lock() {
                    match result {
                        Ok(value) => {
                            s["phase"] = json!("complete");
                            s["result"] = value;
                        }
                        Err(error) => {
                            s["phase"] = json!("failed");
                            s["error"] = json!(error);
                        }
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        if self.jobs.len() == 16 {
            self.jobs.pop_front();
        }
        self.jobs.push_back((id, state));
        Ok(initial)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocked_storage_does_not_block_status_and_receipts_are_reusable() {
        let mut jobs = ArchiveJobs::default();
        let (release, wait) = std::sync::mpsc::channel();
        let job = jobs
            .admit("owner", "save", move || {
                wait.recv().unwrap();
                Ok(json!({}))
            })
            .unwrap();
        let id = job["id"].as_str().unwrap();
        assert_eq!(jobs.get(id).unwrap()["phase"], "running");
        assert!(jobs.admit("owner", "open", || Ok(json!({}))).is_err());
        release.send(()).unwrap();
        for _ in 0..1000 {
            if !jobs.busy() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(!jobs.busy());
        // Retained receipts must not recreate the old eight-attempt dead end.
        for _ in 0..20 {
            jobs.admit("owner", "list", || Ok(json!({}))).unwrap();
            for _ in 0..1000 {
                if !jobs.busy() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            assert!(!jobs.busy());
        }
        assert_eq!(jobs.jobs.len(), 16);
        assert!(jobs.get(id).is_err());
    }
}
