//! Host-selected physical recording catalogue and bounded background pages.
use cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin;
use cansim_recording_local::{RxSessionV3StreamRecovery, read_rx_v3_stream_page};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, VecDeque},
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
};

const SCAN_LIMIT: usize = 4096;
const CANDIDATE_LIMIT: usize = 128;
const JOB_LIMIT: usize = 16;
#[derive(Clone, Debug, PartialEq, Eq)]
struct Identity {
    len: u64,
    modified: Option<std::time::SystemTime>,
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
    #[cfg(unix)]
    ctime: (i64, i64),
}
fn identity(m: &fs::Metadata) -> Identity {
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    Identity {
        len: m.len(),
        modified: m.modified().ok(),
        #[cfg(unix)]
        dev: m.dev(),
        #[cfg(unix)]
        ino: m.ino(),
        #[cfg(unix)]
        ctime: (m.ctime(), m.ctime_nsec()),
    }
}
#[derive(Clone)]
struct Candidate {
    root: PathBuf,
    folder: String,
    name: String,
    identity: Identity,
}
impl Candidate {
    fn path(&self) -> PathBuf {
        self.root.join(&self.folder).join(&self.name)
    }
    fn check(&self) -> Result<(), String> {
        let root = fs::symlink_metadata(&self.root).map_err(|_| "recording root unavailable")?;
        let parent = fs::symlink_metadata(self.root.join(&self.folder))
            .map_err(|_| "recording folder unavailable")?;
        let path = self.path();
        let file = fs::symlink_metadata(&path).map_err(|_| "recording unavailable")?;
        if !root.file_type().is_dir()
            || !parent.file_type().is_dir()
            || !file.file_type().is_file()
            || identity(&file) != self.identity
        {
            return Err("recording changed or is not a regular file; list again".into());
        }
        let resolved = path.canonicalize().map_err(|_| "recording unavailable")?;
        if resolved != path {
            return Err("recording path changed; list again".into());
        }
        Ok(())
    }
}
struct State {
    instance: String,
    next: u64,
    jobs: VecDeque<(String, Value)>,
    busy: bool,
    candidates: HashMap<String, Candidate>,
}
#[derive(Clone)]
pub struct CaptureRecordingJobs {
    root: PathBuf,
    state: Arc<Mutex<State>>,
}
impl CaptureRecordingJobs {
    pub fn new(root: PathBuf) -> Result<Self, String> {
        if !root.is_absolute() {
            return Err("recording root must be absolute".into());
        }
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).map_err(|_| "recording job identity unavailable")?;
        let instance = nonce.iter().map(|b| format!("{b:02x}")).collect();
        Ok(Self {
            root,
            state: Arc::new(Mutex::new(State {
                instance,
                next: 0,
                jobs: VecDeque::new(),
                busy: false,
                candidates: HashMap::new(),
            })),
        })
    }
    pub fn latest(&self) -> Result<Option<Value>, String> {
        let s = self
            .state
            .lock()
            .map_err(|_| "recording job state unavailable")?;
        Ok(s.jobs.back().map(|(_, v)| v.clone()))
    }
    pub fn job(&self, id: &str) -> Result<Value, String> {
        let s = self
            .state
            .lock()
            .map_err(|_| "recording job state unavailable")?;
        s.jobs
            .iter()
            .find(|(key, _)| key == id)
            .map(|(_, v)| v.clone())
            .ok_or_else(|| "unknown or expired recording job".into())
    }
    fn admit(
        &self,
        work: impl FnOnce() -> Result<(Value, Option<HashMap<String, Candidate>>), String>
        + Send
        + 'static,
    ) -> Result<Value, String> {
        let mut s = self
            .state
            .lock()
            .map_err(|_| "recording job state unavailable")?;
        if s.busy {
            return Err("recording job busy; inspect instead of retrying".into());
        }
        s.next = s
            .next
            .checked_add(1)
            .ok_or("recording job identity exhausted")?;
        let id = format!("{}:{}", s.instance, s.next);
        let initial = json!({"job_id":id,"state":"running","result":null,"error":null});
        if s.jobs.len() == JOB_LIMIT {
            s.jobs.pop_front();
        }
        s.jobs.push_back((id.clone(), initial.clone()));
        s.busy = true;
        let state = self.state.clone();
        let worker_id = id.clone();
        if thread::Builder::new().name("cansim-capture-recording-query".into()).spawn(move || {
            let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|_|Err("recording job panicked".into()));
            if let Ok(mut s)=state.lock() {
                let reply=match result {Ok((result,candidates))=>{if let Some(candidates)=candidates {s.candidates=candidates;}json!({"job_id":worker_id,"state":"complete","result":result,"error":null})},Err(error)=>json!({"job_id":worker_id,"state":"failed","result":null,"error":error})};
                if let Some((_,job))=s.jobs.iter_mut().find(|(key,_)|key==&worker_id) {*job=reply;}s.busy=false;
            }
        }).is_err() {s.busy=false;if let Some((_,job))=s.jobs.back_mut(){*job=json!({"job_id":id,"state":"failed","result":null,"error":"could not start recording job"});}return Err("could not start recording job".into())}
        Ok(initial)
    }
    pub fn list(&self) -> Result<Value, String> {
        let root = self.root.clone();
        self.admit(move || {
            let (result, candidates) = catalogue(&root)?;
            Ok((result, Some(candidates)))
        })
    }
    pub fn page(&self, recording_id: &str, start: u64, limit: usize) -> Result<Value, String> {
        if !(1..=32).contains(&limit) {
            return Err("page limit must be 1..32".into());
        }
        let candidate = {
            let s = self
                .state
                .lock()
                .map_err(|_| "recording job state unavailable")?;
            s.candidates
                .get(recording_id)
                .cloned()
                .ok_or("unknown recording ID; list first")?
        };
        let id = recording_id.to_owned();
        self.admit(move || {candidate.check()?;let page=read_rx_v3_stream_page(candidate.path(),start,limit).map_err(|_|"recording cannot be read")?;candidate.check()?;
            let summary=page.summary.map(|s|json!({"state":format!("{:?}",s.state),"stop_confirmed":s.stop_confirmed,"frames":s.frames.to_string(),"first_fault":s.first_fault,"nominal_bitrate_bps":s.selected_profile.nominal_bitrate_bps,"supports_classic_can":s.selected_profile.supports_classic_can,"supports_can_fd":s.selected_profile.supports_can_fd,"data_bitrate_bps":s.selected_profile.data_bitrate_bps}));
            let origin=match page.source.origin {RxSessionV3ArchiveOrigin::SyntheticCFixture=>"SyntheticCFixture",RxSessionV3ArchiveOrigin::LiveEsp32Gateway=>"LiveEsp32Gateway"};
            Ok((json!({"recording_id":id,"historical":true,"source":{"origin":origin,"adapter":page.source.adapter,"channel":page.source.channel},"run_id":page.run_id.iter().map(|b|format!("{b:02x}")).collect::<String>(),"recovery":match page.recovery {RxSessionV3StreamRecovery::Finalized=>"finalized",RxSessionV3StreamRecovery::Incomplete=>"incomplete",RxSessionV3StreamRecovery::Damaged=>"damaged"},"summary":summary,"verified_records":page.verified_records.to_string(),"start_record":page.start_record.to_string(),"next_record":page.next_record.map(|n|n.to_string()),"records":page.records.iter().map(crate::capture_runtime::record_json).collect::<Vec<_>>() }),None))
        })
    }
}
fn valid_folder(name: &str) -> bool {
    name.len() == 32
        && name
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn valid_file(name: &str) -> bool {
    let Some(body) = name
        .strip_prefix("capture-")
        .and_then(|s| s.strip_suffix(".csr3"))
    else {
        return false;
    };
    let Some((a, b)) = body.split_once('-') else {
        return false;
    };
    !a.is_empty()
        && !b.is_empty()
        && a.bytes().all(|b| b.is_ascii_digit())
        && b.bytes().all(|b| b.is_ascii_digit())
}
fn catalogue(root: &Path) -> Result<(Value, HashMap<String, Candidate>), String> {
    let metadata = match fs::symlink_metadata(root) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok((
                json!({"recordings":[],"truncated":false,"scan_limit":SCAN_LIMIT,"candidate_limit":CANDIDATE_LIMIT}),
                HashMap::new(),
            ));
        }
        Err(_) => return Err("recording root unavailable".into()),
    };
    if !metadata.file_type().is_dir() {
        return Err("recording root is not a directory".into());
    }
    let root = root
        .canonicalize()
        .map_err(|_| "recording root unavailable")?;
    let mut scanned = 0;
    let mut truncated = false;
    let mut candidates = HashMap::new();
    let mut records = Vec::new();
    'outer: for folder in fs::read_dir(&root).map_err(|_| "recording root unavailable")? {
        scanned += 1;
        if scanned > SCAN_LIMIT {
            truncated = true;
            break;
        }
        let folder = folder.map_err(|_| "recording directory unavailable")?;
        let Some(name) = folder.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !valid_folder(&name)
            || !folder
                .file_type()
                .map_err(|_| "recording directory unavailable")?
                .is_dir()
        {
            continue;
        }
        for entry in fs::read_dir(folder.path()).map_err(|_| "recording directory unavailable")? {
            scanned += 1;
            if scanned > SCAN_LIMIT {
                truncated = true;
                break 'outer;
            }
            let entry = entry.map_err(|_| "recording directory unavailable")?;
            let Some(file) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if !valid_file(&file)
                || !entry
                    .file_type()
                    .map_err(|_| "recording entry unavailable")?
                    .is_file()
            {
                continue;
            }
            if candidates.len() == CANDIDATE_LIMIT {
                truncated = true;
                break 'outer;
            }
            let metadata =
                fs::symlink_metadata(entry.path()).map_err(|_| "recording entry unavailable")?;
            if !metadata.file_type().is_file() {
                continue;
            }
            let candidate = Candidate {
                root: root.clone(),
                folder: name.clone(),
                name: file.clone(),
                identity: identity(&metadata),
            };
            candidate.check()?;
            let mut hasher = Sha256::new();
            hasher.update(root.to_string_lossy().as_bytes());
            hasher.update([0]);
            hasher.update(name.as_bytes());
            hasher.update([0]);
            hasher.update(file.as_bytes());
            hasher.update(format!("{:?}", candidate.identity).as_bytes());
            let id = format!("{:x}", hasher.finalize());
            records.push(json!({"recording_id":id,"name":file,"verified":false}));
            candidates.insert(id, candidate);
        }
    }
    records.sort_by(|a, b| a["recording_id"].as_str().cmp(&b["recording_id"].as_str()));
    Ok((
        json!({"recordings":records,"truncated":truncated,"scan_limit":SCAN_LIMIT,"candidate_limit":CANDIDATE_LIMIT}),
        candidates,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_physical::{HostReceiptTimeUs, session_v3_recording::*};
    use cansim_recording_local::RxSessionV3StreamWriter;
    use std::{
        thread,
        time::{Duration, Instant},
    };
    fn await_job(j: &CaptureRecordingJobs, id: &str) -> Value {
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            let v = j.job(id).unwrap();
            if v["state"] != "running" {
                return v;
            }
            assert!(Instant::now() < end);
            thread::sleep(Duration::from_millis(1));
        }
    }
    #[test]
    fn catalogue_and_verified_pages_survive_restart_and_preserve_prefix() {
        let root = std::env::temp_dir().join(format!(
            "cansim-recordings-test-{}-{:?}",
            std::process::id(),
            thread::current().id()
        ));
        std::fs::create_dir(&root).unwrap();
        let dir = root.join("00112233445566778899aabbccddeeff");
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("capture-1-1.csr3");
        let source = RxSessionV3ArchiveSource {
            origin: RxSessionV3ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        };
        let mut writer =
            RxSessionV3StreamWriter::create(&path, [1; 16], source, 2_000_000).unwrap();
        for i in 0..8200 {
            writer
                .append(&RxSessionV3Record::Read {
                    at: HostReceiptTimeUs::new(i),
                    bytes: vec![42; 40],
                })
                .unwrap();
        }
        drop(writer);
        let jobs = CaptureRecordingJobs::new(root.clone()).unwrap();
        let id = jobs.list().unwrap()["job_id"].as_str().unwrap().to_owned();
        let listed = await_job(&jobs, &id);
        assert_eq!(listed["state"], "complete");
        let candidate = &listed["result"]["recordings"][0];
        assert_eq!(candidate["verified"], false);
        let recording = candidate["recording_id"].as_str().unwrap();
        let page = jobs.page(recording, 8199, 2).unwrap();
        let result = await_job(&jobs, page["job_id"].as_str().unwrap());
        assert_eq!(result["state"], "complete", "{result}");
        assert_eq!(result["result"]["verified_records"], "8200");
        assert_eq!(result["result"]["recovery"], "incomplete");
        assert_eq!(result["result"]["summary"], Value::Null);
        assert_eq!(
            result["result"]["records"][0]["bytes"],
            serde_json::json!(vec![42; 40])
        );
        assert!(jobs.page("../capture-1-1.csr3", 0, 1).is_err());
        assert!(jobs.page(recording, 0, 33).is_err());
        let next = CaptureRecordingJobs::new(root.clone()).unwrap();
        assert!(next.page(recording, 0, 1).is_err());
        let l = next.list().unwrap();
        let listed = await_job(&next, l["job_id"].as_str().unwrap());
        assert_eq!(listed["result"]["recordings"].as_array().unwrap().len(), 1);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn jobs_are_serial_and_old_receipts_expire() {
        let root = std::env::temp_dir().join("cansim-recording-job-no-files");
        let jobs = CaptureRecordingJobs::new(root).unwrap();
        let (release, wait) = std::sync::mpsc::channel();
        let first = jobs
            .admit(move || {
                wait.recv().unwrap();
                Ok((json!({}), None))
            })
            .unwrap();
        assert!(jobs.list().is_err());
        assert_eq!(jobs.latest().unwrap().unwrap()["job_id"], first["job_id"]);
        release.send(()).unwrap();
        await_job(&jobs, first["job_id"].as_str().unwrap());
        for _ in 0..16 {
            let task = jobs.admit(|| Ok((json!({}), None))).unwrap();
            await_job(&jobs, task["job_id"].as_str().unwrap());
        }
        assert!(jobs.job(first["job_id"].as_str().unwrap()).is_err());
    }
    #[test]
    fn replaced_candidate_is_refused_until_new_listing() {
        let root = std::env::temp_dir().join(format!(
            "cansim-recordings-replace-{}-{:?}",
            std::process::id(),
            thread::current().id()
        ));
        fs::create_dir(&root).unwrap();
        let dir = root.join("00112233445566778899aabbccddeeff");
        fs::create_dir(&dir).unwrap();
        let path = dir.join("capture-1-1.csr3");
        fs::write(&path, b"first").unwrap();
        let jobs = CaptureRecordingJobs::new(root.clone()).unwrap();
        let task = jobs.list().unwrap();
        let list = await_job(&jobs, task["job_id"].as_str().unwrap());
        let id = list["result"]["recordings"][0]["recording_id"]
            .as_str()
            .unwrap();
        fs::write(&path, b"replacement changed").unwrap();
        let task = jobs.page(id, 0, 1).unwrap();
        assert_eq!(
            await_job(&jobs, task["job_id"].as_str().unwrap())["state"],
            "failed"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            fs::remove_file(&path).unwrap();
            symlink("/etc/passwd", &path).unwrap();
            let task = jobs.page(id, 0, 1).unwrap();
            assert_eq!(
                await_job(&jobs, task["job_id"].as_str().unwrap())["state"],
                "failed"
            );
            let task = jobs.list().unwrap();
            assert_eq!(
                await_job(&jobs, task["job_id"].as_str().unwrap())["result"]["recordings"]
                    .as_array()
                    .unwrap()
                    .len(),
                0
            );
        }
        fs::remove_dir_all(root).unwrap();
    }
}
