//! One finite virtual owner, handed to one storage worker at a time. Request
//! callers hold only this facade; no disk I/O occurs while they borrow it.

use crate::{
    LocalRecordingAnalysis, LocalRecordingAnalysisPage, MotorWorkspaceDefinition,
    MotorWorkspacePhase, SharedVirtualWorkspace, VirtualAutomationOperation,
    VirtualAutomationSnapshot,
};
use cansim_core::RecordingId;
use cansim_recording_local::VirtualCaptureProfile;
use std::{
    collections::{BTreeMap, VecDeque},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualRecordingSnapshot {
    pub id: String,
    pub session_token: u64,
    pub profile: &'static str,
    pub state: &'static str,
    /// Definite completed drain batches; a failed partial batch may have
    /// additional writes, so this is a lower bound after failure.
    pub completed_fact_writes: u64,
    pub finalized_fact_count: Option<u64>,
    pub failure: Option<String>,
}

/// A host-discovered candidate, not a verified recording or filesystem path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualRecordingCatalogEntry {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualWorkspaceJobSnapshot {
    pub id: String,
    pub kind: &'static str,
    pub state: &'static str,
    pub stage: &'static str,
    pub completed_fact_writes: u64,
    pub error: Option<String>,
    pub recording: Option<VirtualRecordingSnapshot>,
    pub inspection_id: Option<String>,
    pub page: Option<LocalRecordingAnalysisPage>,
    pub catalog: Option<Vec<VirtualRecordingCatalogEntry>>,
}

struct Attempt {
    snapshot: VirtualRecordingSnapshot,
    directory: PathBuf,
    progress: Arc<AtomicU64>,
}

struct ActiveJob {
    snapshot: VirtualWorkspaceJobSnapshot,
    progress: Arc<AtomicU64>,
    receiver: Receiver<Completion>,
    recording_id: Option<String>,
}

struct Work {
    job_id: String,
    owner: SharedVirtualWorkspace,
    operation: Operation,
    #[cfg(test)]
    gate: Option<Arc<std::sync::Barrier>>,
    #[cfg(test)]
    panic: bool,
}

enum Operation {
    Start {
        token: u64,
        directory: PathBuf,
        id: RecordingId,
        progress: Arc<AtomicU64>,
    },
    Control {
        token: u64,
        operation: VirtualAutomationOperation,
    },
    Save {
        token: u64,
    },
    Open {
        directory: PathBuf,
        inspection_id: String,
        discovered: bool,
    },
    Discover {
        directory: PathBuf,
    },
    Read {
        analysis: LocalRecordingAnalysis,
        inspection_id: String,
        first: u64,
        limit: usize,
    },
}

struct Outcome {
    error: Option<String>,
    inspection: Option<(String, LocalRecordingAnalysis)>,
    page: Option<LocalRecordingAnalysisPage>,
    catalog: Option<Vec<String>>,
}
impl Outcome {
    fn result(result: Result<(), String>) -> Self {
        Self {
            error: result.err(),
            inspection: None,
            page: None,
            catalog: None,
        }
    }
}
struct Completion {
    job_id: String,
    owner: SharedVirtualWorkspace,
    outcome: Outcome,
    fatal: bool,
}

/// Same-process artifact/inspection catalog. Paths come only from trusted host
/// binding. Dropping this facade never joins a hung filesystem, finalizes a
/// recording, cancels an admitted job or creates a replacement engine.
pub struct BackgroundVirtualWorkspace {
    instance_id: String,
    owner: Option<SharedVirtualWorkspace>,
    cached: Option<VirtualAutomationSnapshot>,
    directory: Option<PathBuf>,
    attempts: Vec<Attempt>,
    catalog: BTreeMap<String, PathBuf>,
    next_catalog: u64,
    inspections: BTreeMap<String, (String, LocalRecordingAnalysis)>,
    jobs: VecDeque<VirtualWorkspaceJobSnapshot>,
    active: Option<ActiveJob>,
    next_job: u64,
    next_attempt: u64,
    next_inspection: u64,
    fatal: Option<String>,
    quarantined_owner: Option<SharedVirtualWorkspace>,
    #[cfg(test)]
    test_gate: Option<Arc<std::sync::Barrier>>,
    #[cfg(test)]
    test_panic: bool,
    #[cfg(test)]
    test_spawn_failure: bool,
}

impl Default for BackgroundVirtualWorkspace {
    fn default() -> Self {
        let owner = SharedVirtualWorkspace::default();
        Self {
            instance_id: owner.instance_id().into(),
            owner: Some(owner),
            cached: None,
            directory: None,
            attempts: Vec::new(),
            catalog: BTreeMap::new(),
            next_catalog: 0,
            inspections: BTreeMap::new(),
            jobs: VecDeque::new(),
            active: None,
            next_job: 0,
            next_attempt: 0,
            next_inspection: 0,
            fatal: None,
            quarantined_owner: None,
            #[cfg(test)]
            test_gate: None,
            #[cfg(test)]
            test_panic: false,
            #[cfg(test)]
            test_spawn_failure: false,
        }
    }
}

impl BackgroundVirtualWorkspace {
    #[must_use]
    pub fn instance_id(&self) -> &str {
        &self.instance_id
    }

    // An active storage job owns the underlying engine. Refuse interpretation
    // until it returns instead of attaching results to its last-settled cache.
    pub fn arxml_selection(&mut self) -> Result<crate::ArxmlSelectionInfo, String> {
        self.available()?;
        Ok(self
            .owner
            .as_ref()
            .expect("available owner")
            .arxml_selection())
    }

    pub fn install_arxml(
        &mut self,
        token: u64,
        expected_revision: u64,
        expected_arxml_revision: u64,
        definition: crate::PreparedVirtualArxml,
    ) -> Result<crate::ArxmlSelectionInfo, String> {
        self.available()?;
        self.owner.as_mut().expect("available owner").install_arxml(
            token,
            expected_revision,
            expected_arxml_revision,
            definition,
        )
    }

    pub fn clear_arxml(
        &mut self,
        token: u64,
        expected_revision: u64,
        expected_arxml_revision: u64,
    ) -> Result<crate::ArxmlSelectionInfo, String> {
        self.available()?;
        self.owner.as_mut().expect("available owner").clear_arxml(
            token,
            expected_revision,
            expected_arxml_revision,
        )
    }

    pub fn project_arxml(&mut self) -> Result<crate::ArxmlTraceProjection, String> {
        self.available()?;
        self.owner
            .as_ref()
            .expect("available owner")
            .project_arxml()
    }

    pub fn watch_arxml(
        &mut self,
        instance_id: &str,
        token: u64,
        revision: u64,
        selection_revision: u64,
    ) -> Result<crate::ArxmlWatchProjection, String> {
        self.available()?;
        self.owner.as_ref().expect("available owner").watch_arxml(
            instance_id,
            token,
            revision,
            selection_revision,
        )
    }

    pub fn bind_recording_directory(&mut self, directory: PathBuf) -> Result<(), String> {
        if self.directory.as_ref() == Some(&directory) {
            return Ok(());
        }
        self.available()?;
        if !directory.is_absolute()
            || directory.as_os_str().as_encoded_bytes().len() > 4096
            || directory.as_os_str().as_encoded_bytes().contains(&0)
        {
            return Err(
                "recording root must be an absolute native path of at most4096 bytes".into(),
            );
        }
        self.directory = Some(directory);
        self.catalog.clear();
        Ok(())
    }

    pub fn revision(&mut self) -> u64 {
        self.refresh();
        self.owner.as_ref().map_or_else(
            || self.cached.as_ref().map_or(0, |snapshot| snapshot.revision),
            SharedVirtualWorkspace::revision,
        )
    }

    pub fn current(&mut self) -> Result<VirtualAutomationSnapshot, String> {
        self.refresh();
        self.snapshot_now()
    }

    fn snapshot_now(&self) -> Result<VirtualAutomationSnapshot, String> {
        let mut snapshot = match &self.owner {
            Some(owner) => owner.current()?,
            None => self
                .cached
                .clone()
                // Read-only discovery and inspection can run before any
                // workspace exists; their worker does not create one.
                .ok_or("no virtual workspace is open")?,
        };
        snapshot.recording_available = self.directory.is_some();
        snapshot.recording = self
            .attempts
            .iter()
            .rev()
            .find(|attempt| attempt.snapshot.session_token == snapshot.token)
            .map(attempt_snapshot);
        snapshot.job = self
            .active
            .as_ref()
            .map(|job| self.active_snapshot(job))
            .or_else(|| self.fatal.as_ref().and_then(|_| self.jobs.back().cloned()));
        Ok(snapshot)
    }

    pub fn get(&mut self, token: u64) -> Result<VirtualAutomationSnapshot, String> {
        let snapshot = self.current()?;
        if token == 0 || snapshot.token != token {
            return Err("stale virtual session token".into());
        }
        Ok(snapshot)
    }

    pub fn open(
        &mut self,
        definition: MotorWorkspaceDefinition,
        expected: Option<u64>,
    ) -> Result<VirtualAutomationSnapshot, String> {
        self.available()?;
        if expected.is_some_and(|revision| revision != self.owner.as_ref().unwrap().revision()) {
            return Err("stale virtual workspace revision".into());
        }
        if self.owner.as_ref().unwrap().revision() != 0 {
            Self::require_replacement_safe(&self.snapshot_now()?)?;
        }
        self.owner
            .as_mut()
            .expect("available owner")
            .open(definition, expected)?;
        self.current()
    }

    pub fn control(
        &mut self,
        token: u64,
        expected: Option<u64>,
        operation: VirtualAutomationOperation,
    ) -> Result<VirtualAutomationSnapshot, String> {
        self.available()?;
        let snapshot = self.get(token)?;
        if expected.is_some_and(|expected| expected != snapshot.revision) {
            return Err("stale virtual workspace revision".into());
        }
        if matches!(operation, VirtualAutomationOperation::NewRun) {
            Self::require_replacement_safe(&snapshot)?;
        }
        // A failed Start can leave the engine Ready. Starting again on that
        // token would hide the failed attempt behind a new current attempt.
        if matches!(operation, VirtualAutomationOperation::Start) && snapshot.recording.is_some() {
            return Err("replace the run before starting another recording attempt".into());
        }
        if matches!(operation, VirtualAutomationOperation::Start) && self.directory.is_some() {
            self.check_job_capacity()?;
            if snapshot.state.phase != MotorWorkspacePhase::Ready {
                return Err("Start requires a fresh Ready run".into());
            }
            if self.attempts.len() >= 8 {
                return Err("eight retained virtual recording attempts reached".into());
            }
            let sequence = self
                .next_attempt
                .checked_add(1)
                .ok_or("recording handle exhausted")?;
            let id = format!("{}:recording:{sequence}", self.instance_id);
            let path = self
                .directory
                .as_ref()
                .expect("bound root")
                .join(format!("virtual-{}-{sequence}", self.instance_id));
            let progress = Arc::new(AtomicU64::new(0));
            self.owner.as_mut().unwrap().reserve_job(token, expected)?;
            self.next_attempt = sequence;
            self.attempts.push(Attempt {
                snapshot: VirtualRecordingSnapshot {
                    id: id.clone(),
                    session_token: token,
                    profile: "motor-target-v1",
                    state: "recording",
                    completed_fact_writes: 0,
                    finalized_fact_count: None,
                    failure: None,
                },
                directory: path.clone(),
                progress: progress.clone(),
            });
            let admitted = self.start_job(
                "start",
                Some(id),
                progress.clone(),
                Operation::Start {
                    token,
                    directory: path,
                    id: RecordingId::new(sequence),
                    progress,
                },
            )?;
            return self.admission_snapshot(admitted);
        }
        let recorded = self.owner.as_ref().unwrap().recording_progress();
        if let Some(progress) = recorded
            && matches!(
                operation,
                VirtualAutomationOperation::Action { .. }
                    | VirtualAutomationOperation::Input { .. }
                    | VirtualAutomationOperation::Advance { .. }
            )
        {
            self.check_job_capacity()?;
            self.owner.as_mut().unwrap().reserve_job(token, expected)?;
            let recording = self
                .attempts
                .iter()
                .rev()
                .find(|attempt| attempt.snapshot.session_token == token)
                .map(|attempt| attempt.snapshot.id.clone());
            let name = if matches!(operation, VirtualAutomationOperation::Action { .. }) {
                "action"
            } else if matches!(operation, VirtualAutomationOperation::Input { .. }) {
                "input"
            } else {
                "advance"
            };
            let admitted = self.start_job(
                name,
                recording,
                progress,
                Operation::Control { token, operation },
            )?;
            return self.admission_snapshot(admitted);
        }
        self.owner
            .as_mut()
            .unwrap()
            .control(token, expected, operation)?;
        self.update_attempts(None);
        self.current()
    }

    pub fn save_recording(
        &mut self,
        token: u64,
        expected: Option<u64>,
    ) -> Result<VirtualAutomationSnapshot, String> {
        self.available()?;
        self.check_job_capacity()?;
        let snapshot = self.get(token)?;
        if let Some(recording) = &snapshot.recording {
            if recording.state == "discarded" {
                return Err("recording was discarded; clean Save refused".into());
            }
            if recording.state == "saved" {
                return Err("recording is already saved".into());
            }
            if recording.failure.is_some() {
                return Err("recording failed; clean Save refused".into());
            }
        }
        if !matches!(
            snapshot.state.phase,
            MotorWorkspacePhase::Stopped | MotorWorkspacePhase::Completed
        ) {
            return Err("Save requires a stopped/completed run".into());
        }
        let progress = self
            .owner
            .as_ref()
            .unwrap()
            .recording_progress()
            .ok_or("this run has no recording")?;
        self.owner.as_mut().unwrap().reserve_job(token, expected)?;
        let recording = self
            .attempts
            .iter()
            .rev()
            .find(|attempt| attempt.snapshot.session_token == token)
            .map(|attempt| attempt.snapshot.id.clone());
        let admitted = self.start_job("save", recording, progress, Operation::Save { token })?;
        self.admission_snapshot(admitted)
    }

    fn require_replacement_safe(snapshot: &VirtualAutomationSnapshot) -> Result<(), String> {
        if snapshot
            .recording
            .as_ref()
            .is_some_and(|recording| !matches!(recording.state, "saved" | "discarded"))
        {
            return Err(
                "save or explicitly discard the current recording before replacement".into(),
            );
        }
        Ok(())
    }

    /// Abandon the clean-Save path for this exact attempt. Artifact files and
    /// their inspection handles remain intact; discard is not file deletion.
    pub fn discard_recording(
        &mut self,
        token: u64,
        expected_revision: u64,
    ) -> Result<VirtualAutomationSnapshot, String> {
        self.available()?;
        let snapshot = self.get(token)?;
        if snapshot.revision != expected_revision {
            return Err("stale virtual workspace revision".into());
        }
        if snapshot.state.phase == MotorWorkspacePhase::Running {
            return Err("Stop the Running virtual session before discarding its recording".into());
        }
        let recording = snapshot
            .recording
            .as_ref()
            .ok_or("this run has no recording")?;
        if matches!(recording.state, "saved" | "discarded") {
            return Err("recording is already saved or discarded".into());
        }
        let index = self
            .attempts
            .iter()
            .position(|attempt| attempt.snapshot.id == recording.id)
            .ok_or("current recording attempt is unavailable")?;
        self.owner
            .as_mut()
            .expect("available owner")
            .record_discard(token, expected_revision)?;
        self.attempts[index].snapshot.state = "discarded";
        self.current()
    }

    pub fn recordings(&mut self) -> Result<Vec<VirtualRecordingSnapshot>, String> {
        self.refresh();
        Ok(self.attempts.iter().map(attempt_snapshot).collect())
    }

    /// Discover managed candidate names on the storage worker. The reader
    /// validates the actual artifact only when an explicit Open is admitted.
    pub fn discover_recordings(&mut self) -> Result<VirtualWorkspaceJobSnapshot, String> {
        self.available()?;
        let directory = self
            .directory
            .clone()
            .ok_or("virtual recording root is not bound")?;
        self.next_catalog
            .checked_add(1)
            .ok_or("virtual catalog handle exhausted")?;
        self.start_job(
            "discoverRecordings",
            None,
            Arc::new(AtomicU64::new(0)),
            Operation::Discover { directory },
        )
    }

    pub fn open_catalog_recording(
        &mut self,
        id: &str,
    ) -> Result<VirtualWorkspaceJobSnapshot, String> {
        self.available()?;
        let path = self
            .catalog
            .get(id)
            .cloned()
            .ok_or("unknown or stale virtual catalog handle")?;
        self.open_recording_path(id, path, true)
    }

    pub fn open_recording(&mut self, id: &str) -> Result<VirtualWorkspaceJobSnapshot, String> {
        self.available()?;
        self.check_job_capacity()?;
        if self.inspections.len() >= 4 {
            return Err("four retained virtual recording inspections reached".into());
        }
        let path = self
            .attempts
            .iter()
            .find(|attempt| attempt.snapshot.id == id)
            .ok_or("unknown virtual recording handle")?
            .directory
            .clone();
        self.open_recording_path(id, path, false)
    }

    fn open_recording_path(
        &mut self,
        id: &str,
        path: PathBuf,
        discovered: bool,
    ) -> Result<VirtualWorkspaceJobSnapshot, String> {
        self.check_job_capacity()?;
        if self.inspections.len() >= 4 {
            return Err("four retained virtual recording inspections reached".into());
        }
        let next = self
            .next_inspection
            .checked_add(1)
            .ok_or("inspection handle exhausted")?;
        let inspection_id = format!("{}:inspection:{next}", self.instance_id);
        self.next_inspection = next;
        self.start_job(
            "openRecording",
            Some(id.into()),
            Arc::new(AtomicU64::new(0)),
            Operation::Open {
                directory: path,
                inspection_id,
                discovered,
            },
        )
    }

    /// Release only this reader handle. Neither recording files nor live state change.
    pub fn close_recording_inspection(&mut self, id: &str) -> Result<(), String> {
        self.available()?;
        let prefix = format!("{}:inspection:", self.instance_id);
        let sequence = id
            .strip_prefix(&prefix)
            .and_then(|value| value.parse::<u64>().ok().filter(|n| n.to_string() == value))
            .filter(|n| *n > 0 && *n <= self.next_inspection)
            .ok_or("unknown virtual recording inspection")?;
        let _ = sequence;
        self.inspections.remove(id);
        Ok(())
    }

    pub fn read_recording(
        &mut self,
        inspection_id: &str,
        first_sequence: u64,
        limit: usize,
    ) -> Result<VirtualWorkspaceJobSnapshot, String> {
        self.available()?;
        if first_sequence == 0 || !(1..=256).contains(&limit) {
            return Err("recording range requires nonzero sequence and1..256 facts".into());
        }
        self.check_job_capacity()?;
        let (recording_id, analysis) = self
            .inspections
            .remove(inspection_id)
            .ok_or("unknown virtual recording inspection")?;
        self.start_job(
            "readRecording",
            Some(recording_id),
            Arc::new(AtomicU64::new(0)),
            Operation::Read {
                analysis,
                inspection_id: inspection_id.into(),
                first: first_sequence,
                limit,
            },
        )
    }

    pub fn job(&mut self, id: &str) -> Result<VirtualWorkspaceJobSnapshot, String> {
        self.refresh();
        if let Some(active) = &self.active
            && active.snapshot.id == id
        {
            return Ok(self.active_snapshot(active));
        }
        self.jobs
            .iter()
            .find(|job| job.id == id)
            .cloned()
            .ok_or_else(|| "unknown or expired virtual job".into())
    }

    fn available(&mut self) -> Result<(), String> {
        self.refresh();
        if let Some(error) = &self.fatal {
            return Err(error.clone());
        }
        if self.quarantined_owner.is_some() {
            return Err("virtual completion owner quarantined".into());
        }
        if self.active.is_some() || self.owner.is_none() {
            return Err(
                "virtual workspace Busy: wait for the admitted job; no commands are queued".into(),
            );
        }
        Ok(())
    }

    fn check_job_capacity(&self) -> Result<u64, String> {
        self.next_job
            .checked_add(1)
            .ok_or_else(|| "virtual job handle exhausted".into())
    }

    fn admission_snapshot(
        &self,
        job: VirtualWorkspaceJobSnapshot,
    ) -> Result<VirtualAutomationSnapshot, String> {
        if self.fatal.is_some() {
            return self.snapshot_now();
        }
        // Freeze the admission receipt captured before launch. Live atomic
        // counters belong to later current()/job() reads, never to a racy
        // projection of the accepted request itself.
        let mut snapshot = self
            .cached
            .clone()
            .ok_or("virtual job has no settled snapshot")?;
        snapshot.recording_available = self.directory.is_some();
        snapshot.recording = job.recording.clone();
        snapshot.job = Some(job);
        Ok(snapshot)
    }

    fn start_job(
        &mut self,
        kind: &'static str,
        recording_id: Option<String>,
        progress: Arc<AtomicU64>,
        operation: Operation,
    ) -> Result<VirtualWorkspaceJobSnapshot, String> {
        let sequence = self.check_job_capacity()?;
        let owner = self.owner.take().expect("available sole owner");
        self.cached = owner.current().ok();
        let id = format!("{}:job:{sequence}", self.instance_id);
        let snapshot = VirtualWorkspaceJobSnapshot {
            id,
            kind,
            state: "running",
            stage: if kind == "openRecording"
                || kind == "readRecording"
                || kind == "discoverRecordings"
            {
                "reading"
            } else {
                "writing"
            },
            completed_fact_writes: progress.load(Ordering::Acquire),
            error: None,
            recording: recording_id.as_ref().and_then(|id| {
                self.attempts
                    .iter()
                    .find(|attempt| &attempt.snapshot.id == id)
                    .map(attempt_snapshot)
            }),
            inspection_id: None,
            page: None,
            catalog: None,
        };
        // The parcel is recoverable until the thread takes it. A failed spawn
        // therefore cannot drop the only engine or quietly start another one.
        let parcel = Arc::new(Mutex::new(Some(Work {
            job_id: snapshot.id.clone(),
            owner,
            operation,
            #[cfg(test)]
            gate: self.test_gate.take(),
            #[cfg(test)]
            panic: std::mem::take(&mut self.test_panic),
        })));
        let worker_parcel = parcel.clone();
        let (sender, receiver) = mpsc::channel();
        #[cfg(test)]
        let spawn_failure = std::mem::take(&mut self.test_spawn_failure);
        #[cfg(not(test))]
        let spawn_failure = false;
        let spawned = if spawn_failure {
            Err(std::io::Error::other("injected spawn failure"))
        } else {
            std::thread::Builder::new()
                .name("cansim-virtual-storage".into())
                .spawn(move || {
                    let work = worker_parcel
                        .lock()
                        .expect("worker parcel lock")
                        .take()
                        .expect("sole work parcel");
                    let completion = execute(work);
                    let _ = sender.send(completion);
                })
                .map(|_| ())
        };
        self.next_job = sequence;
        self.active = Some(ActiveJob {
            snapshot: snapshot.clone(),
            progress,
            receiver,
            recording_id,
        });
        if let Err(error) = spawned {
            let mut work = parcel
                .lock()
                .map_err(|_| "worker parcel lock poisoned")?
                .take()
                .ok_or("worker failed after owner handoff")?;
            let message = format!("virtual worker spawn failed: {error}");
            if matches!(
                work.operation,
                Operation::Start { .. } | Operation::Control { .. } | Operation::Save { .. }
            ) {
                let revision = work.owner.revision().saturating_add(1);
                work.owner.background_failure(message.clone(), revision);
            }
            self.finish(Completion {
                job_id: work.job_id,
                owner: work.owner,
                outcome: Outcome::result(Err(message)),
                fatal: true,
            });
            return self
                .jobs
                .back()
                .cloned()
                .ok_or_else(|| "failed virtual spawn has no receipt".into());
        }
        Ok(snapshot)
    }

    fn active_snapshot(&self, active: &ActiveJob) -> VirtualWorkspaceJobSnapshot {
        let mut snapshot = active.snapshot.clone();
        snapshot.completed_fact_writes = active.progress.load(Ordering::Acquire);
        snapshot.recording = active.recording_id.as_ref().and_then(|id| {
            self.attempts
                .iter()
                .find(|attempt| &attempt.snapshot.id == id)
                .map(attempt_snapshot)
        });
        snapshot
    }

    fn refresh(&mut self) {
        let outcome = self
            .active
            .as_ref()
            .map(|active| active.receiver.try_recv());
        match outcome {
            Some(Ok(completion)) => self.finish(completion),
            Some(Err(TryRecvError::Disconnected)) => {
                // No fallback owner. Preserve cached evidence, inhibit control
                // and report a failed job rather than fabricate completion.
                let mut active = self.active.take().expect("active receiver");
                let error =
                    "virtual worker disconnected; engine ownership is unavailable".to_string();
                self.fatal = Some(error.clone());
                self.fail_attempt_for_unknown_job(&active, &error);
                active.snapshot.state = "failed";
                active.snapshot.stage = "failed";
                active.snapshot.error = Some(error);
                active.snapshot.completed_fact_writes = active.progress.load(Ordering::Acquire);
                active.snapshot.recording = active.recording_id.as_ref().and_then(|id| {
                    self.attempts
                        .iter()
                        .find(|attempt| &attempt.snapshot.id == id)
                        .map(attempt_snapshot)
                });
                self.retain_job(active.snapshot);
            }
            _ => {}
        }
    }

    fn finish(&mut self, completion: Completion) {
        let active = self.active.take().expect("one active job");
        let mut job = self.active_snapshot(&active);
        if completion.job_id != active.snapshot.id
            || completion.owner.instance_id() != self.instance_id
        {
            let error = "virtual completion scope mismatch; returned owner quarantined".to_string();
            self.quarantined_owner = Some(completion.owner);
            self.fatal = Some(error.clone());
            self.fail_attempt_for_unknown_job(&active, &error);
            job.state = "failed";
            job.stage = "failed";
            job.error = Some(error);
            job.recording = active.recording_id.as_ref().and_then(|id| {
                self.attempts
                    .iter()
                    .find(|attempt| &attempt.snapshot.id == id)
                    .map(attempt_snapshot)
            });
            self.retain_job(job);
            return;
        }
        self.owner = Some(completion.owner);
        if let Some(names) = completion.outcome.catalog {
            // A successful refresh replaces the process-scoped handle set;
            // old selections must not silently refer to a different artifact.
            self.next_catalog += 1; // checked before admitting the scan
            self.catalog.clear();
            let root = self
                .directory
                .as_ref()
                .expect("discovery retains bound root");
            let mut entries = Vec::new();
            for name in names {
                let path = root.join(&name);
                if self
                    .attempts
                    .iter()
                    .any(|attempt| attempt.directory == path)
                {
                    continue;
                }
                let id = format!(
                    "{}:catalog:{}:{}",
                    self.instance_id,
                    self.next_catalog,
                    entries.len() + 1
                );
                self.catalog.insert(id.clone(), path);
                entries.push(VirtualRecordingCatalogEntry { id, label: name });
            }
            job.catalog = Some(entries);
        }
        if let Some((id, analysis)) = completion.outcome.inspection {
            job.inspection_id = Some(id.clone());
            self.inspections.insert(
                id,
                (
                    active
                        .recording_id
                        .clone()
                        .expect("inspection retains owned recording"),
                    analysis,
                ),
            );
        }
        job.page = completion.outcome.page;
        job.error = completion.outcome.error;
        job.state = if job.error.is_some() {
            "failed"
        } else {
            "succeeded"
        };
        job.stage = if job.error.is_some() {
            "failed"
        } else {
            "complete"
        };
        if completion.fatal {
            self.fatal = Some(
                job.error
                    .clone()
                    .unwrap_or_else(|| "virtual worker failed".into()),
            );
        }
        self.update_attempts(
            job.error
                .as_deref()
                .filter(|_| active.recording_id.is_some() && matches!(job.kind, "start" | "save")),
        );
        job.recording = active.recording_id.as_ref().and_then(|id| {
            self.attempts
                .iter()
                .find(|attempt| &attempt.snapshot.id == id)
                .map(attempt_snapshot)
        });
        self.cached = self.owner.as_ref().and_then(|owner| owner.current().ok());
        self.retain_job(job);
    }

    fn fail_attempt_for_unknown_job(&mut self, active: &ActiveJob, error: &str) {
        if !matches!(
            active.snapshot.kind,
            "start" | "action" | "advance" | "save"
        ) {
            return;
        }
        if let Some(id) = &active.recording_id
            && let Some(attempt) = self
                .attempts
                .iter_mut()
                .find(|attempt| &attempt.snapshot.id == id)
        {
            if attempt.snapshot.failure.is_none() {
                attempt.snapshot.failure = Some(error.into());
            }
            attempt.snapshot.state = "failed";
            attempt.snapshot.completed_fact_writes = attempt.progress.load(Ordering::Acquire);
        }
    }

    fn update_attempts(&mut self, error: Option<&str>) {
        let Some(owner) = &self.owner else {
            return;
        };
        let Ok(current) = owner.current() else {
            return;
        };
        let (failure, finalized) = owner.recording_result();
        if let Some(attempt) = self
            .attempts
            .iter_mut()
            .rev()
            .find(|attempt| attempt.snapshot.session_token == current.token)
        {
            if attempt.snapshot.failure.is_none() {
                attempt.snapshot.failure = failure.or_else(|| error.map(str::to_owned));
            }
            attempt.snapshot.finalized_fact_count = finalized;
            attempt.snapshot.completed_fact_writes = attempt.progress.load(Ordering::Acquire);
            attempt.snapshot.state = if attempt.snapshot.state == "discarded" {
                "discarded"
            } else if attempt.snapshot.failure.is_some() {
                "failed"
            } else if finalized.is_some() {
                "saved"
            } else if matches!(
                current.state.phase,
                MotorWorkspacePhase::Stopped | MotorWorkspacePhase::Completed
            ) {
                "stopped"
            } else {
                "recording"
            };
        }
    }

    fn retain_job(&mut self, job: VirtualWorkspaceJobSnapshot) {
        if self.jobs.len() == 16 {
            self.jobs.pop_front();
        }
        self.jobs.push_back(job);
    }
}

fn attempt_snapshot(attempt: &Attempt) -> VirtualRecordingSnapshot {
    let mut snapshot = attempt.snapshot.clone();
    snapshot.completed_fact_writes = attempt.progress.load(Ordering::Acquire);
    snapshot
}

fn execute(work: Work) -> Completion {
    let Work {
        job_id,
        mut owner,
        operation,
        #[cfg(test)]
        gate,
        #[cfg(test)]
        panic,
    } = work;
    let mutating = matches!(
        operation,
        Operation::Start { .. } | Operation::Control { .. } | Operation::Save { .. }
    );
    let completion_revision = owner.revision().saturating_add(u64::from(mutating));
    let mut operation = Some(operation);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        #[cfg(test)]
        if let Some(gate) = gate {
            gate.wait();
            gate.wait();
        }
        #[cfg(test)]
        if panic {
            panic!("injected virtual storage panic");
        }
        match operation.take().expect("one work operation") {
            Operation::Start {
                token,
                directory,
                id,
                progress,
            } => Outcome::result(
                owner
                    .storage_control(token, "start", |session| {
                        std::fs::create_dir_all(directory.parent().expect("generated child path"))
                            .map_err(|error| {
                                crate::motor_workspace::invalid(
                                    "recording_start",
                                    error.to_string(),
                                )
                            })?;
                        session.start_recorded_progress(&directory, id, progress)
                    })
                    .map(|_| ()),
            ),
            Operation::Control { token, operation } => {
                Outcome::result(owner.control(token, None, operation).map(|_| ()))
            }
            Operation::Save { token } => Outcome::result(
                owner
                    .storage_control(token, "save_recording", |session| {
                        session.save_recording().map(|_| ())
                    })
                    .map(|_| ()),
            ),
            Operation::Open {
                directory,
                inspection_id,
                discovered,
            } => {
                let path_is_directory = if discovered {
                    std::fs::symlink_metadata(&directory)
                        .map_err(|error| error.to_string())
                        .and_then(|metadata| {
                            if metadata.file_type().is_dir() {
                                Ok(())
                            } else {
                                Err("catalog candidate is no longer a directory".into())
                            }
                        })
                } else {
                    Ok(())
                };
                let result = path_is_directory.and_then(|()| {
                    LocalRecordingAnalysis::open(directory)
                        .map_err(|error| error.to_string())
                        .and_then(|analysis| {
                            if analysis.profile() != VirtualCaptureProfile::MotorTargetV1 {
                                return Err("recording profile is not motor-target-v1".into());
                            }
                            let page = analysis
                                .read_range(1, 256)
                                .map_err(|error| error.to_string())?;
                            Ok((analysis, page))
                        })
                });
                match result {
                    Ok((analysis, page)) => Outcome {
                        error: None,
                        inspection: Some((inspection_id, analysis)),
                        page: Some(page),
                        catalog: None,
                    },
                    Err(error) => Outcome::result(Err(error)),
                }
            }
            Operation::Discover { directory } => {
                match cansim_recording_local::scan_virtual_catalog(&directory) {
                    Ok(catalog) => Outcome {
                        error: None,
                        inspection: None,
                        page: None,
                        catalog: Some(catalog),
                    },
                    Err(error) => Outcome::result(Err(error.to_string())),
                }
            }
            Operation::Read {
                analysis,
                inspection_id,
                first,
                limit,
            } => {
                let result = analysis
                    .read_range(first, limit)
                    .map_err(|error| error.to_string());
                Outcome {
                    error: result.as_ref().err().cloned(),
                    inspection: Some((inspection_id, analysis)),
                    page: result.ok(),
                    catalog: None,
                }
            }
        }
    }));
    match result {
        Ok(outcome) => Completion {
            job_id,
            owner,
            outcome,
            fatal: false,
        },
        Err(_) => {
            let error = "virtual worker panicked; control inhibited and original owner retained"
                .to_string();
            if mutating {
                owner.background_failure(error.clone(), completion_revision);
            }
            Completion {
                job_id,
                owner,
                outcome: Outcome::result(Err(error)),
                fatal: true,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MotorWorkspaceAction, MotorWorkspaceSpec};
    use std::{sync::Barrier, time::Duration};

    fn definition() -> MotorWorkspaceDefinition {
        MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
            version: 1,
            profile: "motor-target-v1".into(),
            mode: "virtual".into(),
            name: "Worker barrier".into(),
            status_period_ms: 100,
            actions: vec![
                MotorWorkspaceAction {
                    id: "high".into(),
                    target_ticks: 600,
                },
                MotorWorkspaceAction {
                    id: "low".into(),
                    target_ticks: 400,
                },
            ],
            panel: None,
            cyclic_command: None,
        })
        .unwrap()
    }

    fn root() -> PathBuf {
        std::env::temp_dir().join(format!(
            "cansim-worker-barrier-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    fn settle(owner: &mut BackgroundVirtualWorkspace, id: &str) -> VirtualWorkspaceJobSnapshot {
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            let job = owner.job(id).unwrap();
            if job.state != "running" {
                return job;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::park_timeout(Duration::from_millis(1));
        }
    }

    #[test]
    fn pending_discovery_preserves_empty_workspace_state() {
        let root = root();
        let mut runtime = BackgroundVirtualWorkspace::default();
        runtime.bind_recording_directory(root).unwrap();
        let gate = Arc::new(Barrier::new(2));
        runtime.test_gate = Some(gate.clone());
        let admitted = runtime.discover_recordings().unwrap();
        gate.wait();
        let current = runtime.current();
        gate.wait();
        assert_eq!(current.unwrap_err(), "no virtual workspace is open");
        assert_eq!(settle(&mut runtime, &admitted.id).state, "succeeded");
    }

    #[test]
    fn blocked_storage_worker_does_not_hold_request_mutex_and_never_queues_controls() {
        let root = root();
        let mut runtime = BackgroundVirtualWorkspace::default();
        let ready = runtime.open(definition(), Some(0)).unwrap();
        runtime.bind_recording_directory(root.clone()).unwrap();
        let gate = Arc::new(Barrier::new(2));
        runtime.test_gate = Some(gate.clone());
        let admitted = runtime
            .control(
                ready.token,
                Some(ready.revision),
                VirtualAutomationOperation::Start,
            )
            .unwrap();
        let job_id = admitted.job.as_ref().unwrap().id.clone();
        assert_eq!(admitted.state.phase, MotorWorkspacePhase::Ready);
        gate.wait(); // Worker is now held before its first disk operation.
        let runtime = Arc::new(Mutex::new(runtime));
        let client = runtime.clone();
        let same_root = root.clone();
        let arxml = crate::prepare_virtual_arxml(include_str!(
            "../../../examples/arxml/virtual-servo.arxml"
        ))
        .unwrap();
        let (sender, receiver) = mpsc::channel();
        let requester = std::thread::spawn(move || {
            let mut facade = client.lock().unwrap();
            let snapshot = facade.current().unwrap();
            assert_eq!(snapshot.revision, admitted.revision);
            assert_eq!(snapshot.state.virtual_time_ns, 0);
            assert_eq!(snapshot.job.as_ref().unwrap().state, "running");
            assert!(
                facade
                    .control(
                        snapshot.token,
                        Some(snapshot.revision),
                        VirtualAutomationOperation::Stop
                    )
                    .unwrap_err()
                    .contains("Busy")
            );
            assert!(facade.open(definition(), Some(snapshot.revision)).is_err());
            assert!(
                facade
                    .discard_recording(snapshot.token, snapshot.revision)
                    .unwrap_err()
                    .contains("Busy")
            );
            assert!(facade.arxml_selection().unwrap_err().contains("Busy"));
            assert!(facade.project_arxml().unwrap_err().contains("Busy"));
            assert!(
                facade
                    .install_arxml(snapshot.token, snapshot.revision, 0, arxml)
                    .unwrap_err()
                    .contains("Busy")
            );
            facade.bind_recording_directory(same_root.clone()).unwrap();
            assert!(
                facade
                    .bind_recording_directory(same_root.join("other"))
                    .is_err()
            );
            assert_eq!(facade.recordings().unwrap().len(), 1);
            sender.send(()).unwrap();
        });
        let responsive = receiver.recv_timeout(Duration::from_secs(1));
        gate.wait(); // Release even if the responsiveness assertion failed.
        assert!(
            responsive.is_ok(),
            "request facade blocked behind storage I/O"
        );
        requester.join().unwrap();
        let mut runtime = runtime.lock().unwrap();
        assert_eq!(settle(&mut runtime, &job_id).state, "succeeded");
        let running = runtime.current().unwrap();
        assert_eq!(running.revision, ready.revision + 2);
        assert_eq!(
            running.state.phase,
            MotorWorkspacePhase::Running,
            "Busy Stop was not queued"
        );
        assert_eq!(running.state.virtual_time_ns, 0);
        assert!(
            runtime
                .control(
                    running.token,
                    Some(admitted.revision),
                    VirtualAutomationOperation::Stop
                )
                .is_err()
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn spawn_and_worker_panics_keep_original_owner_and_inhibit_fallback() {
        for spawn_failure in [false, true] {
            let mut runtime = BackgroundVirtualWorkspace::default();
            let ready = runtime.open(definition(), Some(0)).unwrap();
            let directory = root();
            runtime.bind_recording_directory(directory.clone()).unwrap();
            runtime.test_panic = !spawn_failure;
            runtime.test_spawn_failure = spawn_failure;
            let admitted = runtime
                .control(
                    ready.token,
                    Some(ready.revision),
                    VirtualAutomationOperation::Start,
                )
                .unwrap();
            let job = settle(&mut runtime, &admitted.job.unwrap().id);
            assert_eq!(job.state, "failed");
            assert!(
                runtime.owner.is_some(),
                "never replace or discard the sole recovered owner"
            );
            let failed = runtime.current().unwrap();
            assert_eq!(failed.instance_id, ready.instance_id);
            assert_eq!(failed.token, ready.token);
            assert_eq!(failed.revision, ready.revision + 2);
            assert_eq!(failed.state.phase, MotorWorkspacePhase::Faulted);
            assert!(!directory.exists());
            assert!(runtime.open(definition(), Some(failed.revision)).is_err());
            assert!(
                runtime
                    .control(
                        failed.token,
                        Some(failed.revision),
                        VirtualAutomationOperation::Start
                    )
                    .is_err()
            );
        }
    }

    #[test]
    fn disconnected_completion_is_unknown_ownership_not_a_new_engine() {
        let mut runtime = BackgroundVirtualWorkspace::default();
        let ready = runtime.open(definition(), Some(0)).unwrap();
        runtime.cached = Some(ready.clone());
        let original_owner = runtime.owner.take().unwrap(); // Models an outstanding worker's custody.
        let (sender, receiver) = mpsc::channel();
        drop(sender);
        let progress = Arc::new(AtomicU64::new(17));
        runtime.attempts.push(Attempt {
            snapshot: VirtualRecordingSnapshot {
                id: "incomplete".into(),
                session_token: ready.token,
                profile: "motor-target-v1",
                state: "recording",
                completed_fact_writes: 0,
                finalized_fact_count: None,
                failure: None,
            },
            directory: root(),
            progress: progress.clone(),
        });
        runtime.active = Some(ActiveJob {
            snapshot: VirtualWorkspaceJobSnapshot {
                id: "disconnected".into(),
                kind: "advance",
                state: "running",
                stage: "writing",
                completed_fact_writes: 0,
                error: None,
                recording: None,
                inspection_id: None,
                page: None,
                catalog: None,
            },
            progress,
            receiver,
            recording_id: Some("incomplete".into()),
        });
        let failed = runtime.current().unwrap();
        assert_eq!(failed.state, ready.state);
        let job = failed.job.unwrap();
        assert_eq!(job.state, "failed");
        assert_eq!(job.completed_fact_writes, 17);
        assert_eq!(failed.recording.as_ref().unwrap().state, "failed");
        assert_eq!(failed.recording.as_ref().unwrap().completed_fact_writes, 17);
        assert!(
            runtime.owner.is_none(),
            "must not manufacture a replacement after ownership uncertainty"
        );
        assert_eq!(original_owner.instance_id(), ready.instance_id);
        assert!(runtime.open(definition(), Some(ready.revision)).is_err());
    }

    #[test]
    fn completion_scope_mismatch_quarantines_returned_owner_without_replacement() {
        for wrong_instance in [false, true] {
            let mut runtime = BackgroundVirtualWorkspace::default();
            let ready = runtime.open(definition(), Some(0)).unwrap();
            runtime.cached = Some(ready.clone());
            let original = runtime.owner.take().unwrap();
            let returned = if wrong_instance {
                SharedVirtualWorkspace::default()
            } else {
                original
            };
            let returned_instance = returned.instance_id().to_string();
            let (_sender, receiver) = mpsc::channel();
            runtime.active = Some(ActiveJob {
                snapshot: VirtualWorkspaceJobSnapshot {
                    id: "expected".into(),
                    kind: "advance",
                    state: "running",
                    stage: "writing",
                    completed_fact_writes: 0,
                    error: None,
                    recording: None,
                    inspection_id: None,
                    page: None,
                    catalog: None,
                },
                progress: Arc::new(AtomicU64::new(0)),
                receiver,
                recording_id: None,
            });
            runtime.finish(Completion {
                job_id: if wrong_instance {
                    "expected"
                } else {
                    "foreign-job"
                }
                .into(),
                owner: returned,
                outcome: Outcome::result(Ok(())),
                fatal: false,
            });
            let failed = runtime.current().unwrap();
            assert_eq!(failed.instance_id, ready.instance_id);
            assert_eq!(failed.state, ready.state);
            assert_eq!(failed.job.as_ref().unwrap().state, "failed");
            assert_eq!(
                runtime.quarantined_owner.as_ref().unwrap().instance_id(),
                returned_instance
            );
            assert!(runtime.owner.is_none());
            assert!(
                runtime
                    .control(
                        ready.token,
                        Some(ready.revision),
                        VirtualAutomationOperation::Start
                    )
                    .is_err()
            );
        }
    }

    #[test]
    fn admission_receipt_freezes_counters_before_live_writer_progress() {
        let mut runtime = BackgroundVirtualWorkspace::default();
        let ready = runtime.open(definition(), Some(0)).unwrap();
        runtime.cached = Some(ready.clone());
        let progress = Arc::new(AtomicU64::new(0));
        let recording = VirtualRecordingSnapshot {
            id: "capture".into(),
            session_token: ready.token,
            profile: "motor-target-v1",
            state: "recording",
            completed_fact_writes: 0,
            finalized_fact_count: None,
            failure: None,
        };
        runtime.attempts.push(Attempt {
            snapshot: recording.clone(),
            directory: root(),
            progress: progress.clone(),
        });
        let frozen = VirtualWorkspaceJobSnapshot {
            id: "admitted".into(),
            kind: "start",
            state: "running",
            stage: "writing",
            completed_fact_writes: 0,
            error: None,
            recording: Some(recording),
            inspection_id: None,
            page: None,
            catalog: None,
        };
        let (_sender, receiver) = mpsc::channel();
        runtime.active = Some(ActiveJob {
            snapshot: frozen.clone(),
            progress: progress.clone(),
            receiver,
            recording_id: Some("capture".into()),
        });
        // Model the race after the launch but before serialization of admission.
        progress.store(19, Ordering::Release);
        let admitted = runtime.admission_snapshot(frozen).unwrap();
        assert_eq!(admitted.job.as_ref().unwrap().completed_fact_writes, 0);
        assert_eq!(
            admitted.recording.as_ref().unwrap().completed_fact_writes,
            0
        );
        let later = runtime.snapshot_now().unwrap();
        assert_eq!(later.job.as_ref().unwrap().completed_fact_writes, 19);
        assert_eq!(later.recording.as_ref().unwrap().completed_fact_writes, 19);
    }
}
