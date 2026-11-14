use cansim_application::*;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

fn definition() -> MotorWorkspaceDefinition {
    MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
        version: 1,
        profile: "motor-target-v1".into(),
        mode: "virtual".into(),
        name: "Background recording".into(),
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

fn directory() -> PathBuf {
    directory_at(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
    )
}

fn directory_at(nanos: u128) -> PathBuf {
    static NEXT_TEST_ROOT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    std::env::temp_dir().join(format!(
        "cansim-background-virtual-{}-{}-{}",
        std::process::id(),
        nanos,
        NEXT_TEST_ROOT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ))
}

#[test]
fn parallel_recording_tests_do_not_share_a_clock_tick_directory() {
    // Distinct test roots must not rely on wall-clock resolution: two parallel
    // tests can start within one system-clock tick.
    assert_ne!(directory_at(123), directory_at(123));
}

fn settle(owner: &mut BackgroundVirtualWorkspace, id: &str) -> VirtualWorkspaceJobSnapshot {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let job = owner.job(id).unwrap();
        if job.state != "running" {
            return job;
        }
        assert!(
            Instant::now() < deadline,
            "background test job failed to settle"
        );
        std::thread::park_timeout(Duration::from_millis(1));
    }
}

#[test]
fn restart_discovers_saved_evidence_without_creating_a_virtual_session() {
    let root = directory();
    let mut first = BackgroundVirtualWorkspace::default();
    first.bind_recording_directory(root.clone()).unwrap();
    let ready = first.open(definition(), Some(0)).unwrap();
    let start = first
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    assert_eq!(
        settle(&mut first, &start.job.unwrap().id).state,
        "succeeded"
    );
    let running = first.current().unwrap();
    let stopped = first
        .control(
            running.token,
            Some(running.revision),
            VirtualAutomationOperation::Stop,
        )
        .unwrap();
    let save = first
        .save_recording(stopped.token, Some(stopped.revision))
        .unwrap();
    assert_eq!(settle(&mut first, &save.job.unwrap().id).state, "succeeded");
    let original = first.current().unwrap().recording.unwrap();
    let opened = first.open_recording(&original.id).unwrap();
    let original_page = settle(&mut first, &opened.id).page.unwrap();
    drop(first);

    let mut restarted = BackgroundVirtualWorkspace::default();
    restarted.bind_recording_directory(root.clone()).unwrap();
    let discover = restarted.discover_recordings().unwrap();
    let discovered = settle(&mut restarted, &discover.id);
    assert_eq!(discovered.state, "succeeded");
    let entries = discovered.catalog.unwrap();
    assert_eq!(entries.len(), 1);
    assert!(
        restarted.current().is_err(),
        "discovery must not create a run"
    );
    assert!(restarted.open_catalog_recording("/tmp/not-owned").is_err());
    let open = restarted.open_catalog_recording(&entries[0].id).unwrap();
    let page = settle(&mut restarted, &open.id).page.unwrap();
    assert_eq!(page.facts(), original_page.facts());
    assert_eq!(page.disposition(), original_page.disposition());
    let refreshed = restarted.discover_recordings().unwrap();
    let refreshed = settle(&mut restarted, &refreshed.id).catalog.unwrap();
    assert_eq!(refreshed.len(), 1);
    assert!(
        restarted.open_catalog_recording(&entries[0].id).is_err(),
        "refresh invalidates old discovery handles"
    );
    restarted
        .bind_recording_directory(root.join("other"))
        .unwrap();
    assert!(
        restarted.open_catalog_recording(&refreshed[0].id).is_err(),
        "rebinding invalidates old-root handles"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn replacing_a_discovered_candidate_with_a_symlink_refuses_open() {
    let root = directory();
    std::fs::create_dir(&root).unwrap();
    let candidate = root.join("virtual-12-123456-0-1");
    std::fs::create_dir(&candidate).unwrap();
    let mut owner = BackgroundVirtualWorkspace::default();
    owner.bind_recording_directory(root.clone()).unwrap();
    let job = owner.discover_recordings().unwrap();
    let entry = settle(&mut owner, &job.id).catalog.unwrap().remove(0);
    std::fs::remove_dir(&candidate).unwrap();
    std::os::unix::fs::symlink(std::env::temp_dir(), &candidate).unwrap();
    let job = owner.open_catalog_recording(&entry.id).unwrap();
    assert_eq!(settle(&mut owner, &job.id).state, "failed");
    assert!(owner.current().is_err());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn discovered_unsaved_recording_remains_a_verified_prefix() {
    let root = directory();
    let mut first = BackgroundVirtualWorkspace::default();
    first.bind_recording_directory(root.clone()).unwrap();
    let ready = first.open(definition(), Some(0)).unwrap();
    let start = first
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    assert_eq!(
        settle(&mut first, &start.job.unwrap().id).state,
        "succeeded"
    );
    let running = first.current().unwrap();
    first
        .control(
            running.token,
            Some(running.revision),
            VirtualAutomationOperation::Stop,
        )
        .unwrap();
    drop(first); // A stopped run is not an implicit Save.
    let mut restarted = BackgroundVirtualWorkspace::default();
    restarted.bind_recording_directory(root.clone()).unwrap();
    let job = restarted.discover_recordings().unwrap();
    let entry = settle(&mut restarted, &job.id).catalog.unwrap().remove(0);
    let job = restarted.open_catalog_recording(&entry.id).unwrap();
    let page = settle(&mut restarted, &job.id).page.unwrap();
    assert!(matches!(
        page.disposition(),
        LocalRecordingDisposition::RecoverableUncleanPrefix { .. }
    ));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn unsaved_recording_requires_explicit_scoped_discard_before_replacement() {
    let root = directory();
    let mut owner = BackgroundVirtualWorkspace::default();
    owner.bind_recording_directory(root.clone()).unwrap();
    let ready = owner.open(definition(), Some(0)).unwrap();
    assert!(
        owner
            .discard_recording(ready.token, ready.revision)
            .is_err()
    );
    let pending = owner
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    assert!(
        owner
            .discard_recording(ready.token, pending.revision)
            .is_err(),
        "an active job cannot be discarded"
    );
    assert_eq!(
        settle(&mut owner, &pending.job.unwrap().id).state,
        "succeeded"
    );
    let running = owner.current().unwrap();
    assert!(
        owner
            .discard_recording(running.token, running.revision)
            .is_err()
    );
    let stopped = owner
        .control(
            running.token,
            Some(running.revision),
            VirtualAutomationOperation::Stop,
        )
        .unwrap();
    let recording_id = stopped.recording.as_ref().unwrap().id.clone();
    assert!(owner.open(definition(), Some(stopped.revision)).is_err());
    assert!(
        owner
            .control(
                stopped.token,
                Some(stopped.revision),
                VirtualAutomationOperation::NewRun
            )
            .is_err()
    );
    assert!(
        owner
            .discard_recording(stopped.token + 1, stopped.revision)
            .is_err()
    );
    assert!(
        owner
            .discard_recording(stopped.token, stopped.revision - 1)
            .is_err()
    );
    assert_eq!(stopped, owner.current().unwrap());
    let discarded = owner
        .discard_recording(stopped.token, stopped.revision)
        .unwrap();
    assert_eq!(discarded.revision, stopped.revision + 1);
    assert_eq!(discarded.recording.as_ref().unwrap().state, "discarded");
    assert!(
        owner
            .save_recording(discarded.token, Some(discarded.revision))
            .is_err()
    );
    assert!(
        owner
            .discard_recording(discarded.token, discarded.revision)
            .is_err()
    );
    let fresh = owner.open(definition(), Some(discarded.revision)).unwrap();
    assert_ne!(fresh.token, stopped.token);
    assert_eq!(owner.recordings().unwrap()[0].id, recording_id);
    assert_eq!(
        std::fs::read_dir(&root).unwrap().count(),
        1,
        "discard does not delete the attempt"
    );
    assert!(
        owner
            .discard_recording(stopped.token, fresh.revision)
            .is_err()
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn memory_only_compatibility_and_recording_jobs_preserve_one_engine_and_original_pages() {
    let root = directory();
    let mut owner = BackgroundVirtualWorkspace::default();
    assert_eq!(owner.revision(), 0);
    assert!(owner.current().is_err());
    let ready = owner.open(definition(), Some(0)).unwrap();
    assert!(!ready.recording_available);
    owner.bind_recording_directory(root.clone()).unwrap();
    assert!(!root.exists(), "binding does not perform filesystem work");
    let pending = owner
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    assert_eq!(pending.state.phase, MotorWorkspacePhase::Ready);
    assert_eq!(pending.revision, ready.revision + 1);
    let job = settle(&mut owner, &pending.job.unwrap().id);
    assert_eq!(job.state, "succeeded");
    let running = owner.current().unwrap();
    assert_eq!(running.instance_id, ready.instance_id);
    assert_eq!(running.token, ready.token);
    assert_eq!(running.revision, ready.revision + 2);
    let selected = owner
        .control(
            running.token,
            Some(running.revision),
            VirtualAutomationOperation::Action {
                action_id: "high".into(),
            },
        )
        .unwrap();
    assert_eq!(
        settle(&mut owner, &selected.job.unwrap().id).state,
        "succeeded"
    );
    let selected = owner.current().unwrap();
    let advanced = owner
        .control(
            selected.token,
            Some(selected.revision),
            VirtualAutomationOperation::Advance { delta_ms: 100 },
        )
        .unwrap();
    assert_eq!(
        settle(&mut owner, &advanced.job.unwrap().id).state,
        "succeeded"
    );
    let observed = owner.current().unwrap();
    assert_eq!(
        observed.state.latest_status.as_ref().unwrap().actual_ticks,
        10
    );
    let stopped = owner
        .control(
            observed.token,
            Some(observed.revision),
            VirtualAutomationOperation::Stop,
        )
        .unwrap();
    assert_eq!(stopped.recording.as_ref().unwrap().state, "stopped");
    let saving = owner
        .save_recording(stopped.token, Some(stopped.revision))
        .unwrap();
    assert_eq!(
        settle(&mut owner, &saving.job.unwrap().id).state,
        "succeeded"
    );
    let saved = owner.current().unwrap();
    let recording = saved.recording.as_ref().unwrap();
    assert_eq!(recording.state, "saved");
    assert_eq!(recording.profile, "motor-target-v1");
    assert_eq!(owner.recordings().unwrap().len(), 1);
    let opening = owner.open_recording(&recording.id).unwrap();
    let opened = settle(&mut owner, &opening.id);
    assert_eq!(opened.state, "succeeded");
    let page = opened.page.as_ref().unwrap();
    assert!(matches!(
        page.disposition(),
        LocalRecordingDisposition::Finalized { .. }
    ));
    assert_eq!(
        page.facts().len() as u64,
        recording.finalized_fact_count.unwrap()
    );
    for raw in &observed.state.observations {
        let fact = page
            .facts()
            .iter()
            .find(|fact| fact.sequence().value() == raw.sequence)
            .unwrap();
        assert_eq!(fact.at().as_nanos(), raw.at_ns);
        assert_eq!(
            fact.payload(),
            &CanJournalPayload::FrameObserved(raw.observation.clone())
        );
    }
    let before = owner.current().unwrap();
    let reading = owner
        .read_recording(opened.inspection_id.as_ref().unwrap(), 1, 1)
        .unwrap();
    assert_eq!(
        settle(&mut owner, &reading.id).page.unwrap().facts().len(),
        1
    );
    assert_eq!(
        before,
        owner.current().unwrap(),
        "reader jobs never drive the engine/revision"
    );
    assert!(owner.open_recording("/tmp/not-an-owned-id").is_err());
    assert!(owner.read_recording("foreign", 1, 1).is_err());
    assert!(
        owner
            .read_recording(opened.inspection_id.as_ref().unwrap(), 1, 257)
            .is_err()
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn unconfigured_facade_stays_synchronous_and_stale_mutations_are_unchanged() {
    let mut owner = BackgroundVirtualWorkspace::default();
    let ready = owner.open(definition(), Some(0)).unwrap();
    let running = owner
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    assert!(running.job.is_none());
    assert!(running.recording.is_none());
    assert!(
        owner
            .control(
                ready.token,
                Some(ready.revision),
                VirtualAutomationOperation::Stop
            )
            .is_err()
    );
    assert_eq!(running, owner.current().unwrap());
    assert!(
        owner
            .save_recording(running.token, Some(running.revision))
            .is_err()
    );
    assert_eq!(running, owner.current().unwrap());
}

fn apply(
    owner: &mut BackgroundVirtualWorkspace,
    operation: VirtualAutomationOperation,
) -> VirtualAutomationSnapshot {
    let before = owner.current().unwrap();
    let admitted = owner
        .control(before.token, Some(before.revision), operation)
        .unwrap();
    if let Some(job) = &admitted.job {
        assert_eq!(settle(owner, &job.id).state, "succeeded");
    }
    owner.current().unwrap()
}

#[test]
fn cyclic_original_facts_survive_display_eviction_and_replacement_keeps_owned_artifact() {
    let root = directory();
    let mut spec = definition().spec().clone();
    spec.version = 3;
    spec.status_period_ms = 10;
    spec.panel = Some(MotorWorkspacePanel {
        title: "Recorded cyclic".into(),
        widgets: vec![MotorWorkspaceWidget::Button {
            label: "High".into(),
            action_id: "high".into(),
        }],
    });
    spec.cyclic_command = Some(MotorWorkspaceCyclicCommand {
        name: "MotorCommand".into(),
        can_id: 0x100,
        extended: false,
        frame_form: "classic_data".into(),
        dlc: 3,
        period_ms: 10,
        signal: MotorWorkspaceSignal {
            name: "Target".into(),
            start_bit: 0,
            bit_length: 16,
            byte_order: "little_endian".into(),
            minimum: 0,
            maximum: 1000,
        },
    });
    let mut owner = BackgroundVirtualWorkspace::default();
    owner.bind_recording_directory(root.clone()).unwrap();
    owner
        .open(MotorWorkspaceDefinition::validate(spec).unwrap(), Some(0))
        .unwrap();
    apply(&mut owner, VirtualAutomationOperation::Start);
    apply(
        &mut owner,
        VirtualAutomationOperation::Action {
            action_id: "high".into(),
        },
    );
    let observed = apply(
        &mut owner,
        VirtualAutomationOperation::Advance { delta_ms: 350 },
    );
    assert_eq!(observed.state.total_observations, 70);
    assert_eq!(observed.state.observations.len(), 64);
    assert_eq!(
        observed.state.latest_status.as_ref().unwrap().actual_ticks,
        34
    );
    let stopped = apply(&mut owner, VirtualAutomationOperation::Stop);
    let saved = owner
        .save_recording(stopped.token, Some(stopped.revision))
        .unwrap();
    assert_eq!(
        settle(&mut owner, &saved.job.unwrap().id).state,
        "succeeded"
    );
    let recording = owner.current().unwrap().recording.unwrap();
    let before = owner.current().unwrap();
    assert!(
        owner
            .discard_recording(before.token, before.revision)
            .is_err(),
        "a finalized recording cannot be discarded"
    );
    assert!(
        owner
            .save_recording(before.token, Some(before.revision))
            .is_err(),
        "a duplicate Save cannot turn a finalized recording into failure"
    );
    assert_eq!(before, owner.current().unwrap());
    let fresh = apply(&mut owner, VirtualAutomationOperation::NewRun);
    assert_ne!(fresh.token, stopped.token);
    assert!(fresh.recording.is_none());
    let opening = owner.open_recording(&recording.id).unwrap();
    let first = settle(&mut owner, &opening.id);
    assert_eq!(first.recording.as_ref().unwrap().profile, "motor-target-v1");
    let mut facts = first.page.as_ref().unwrap().facts().to_vec();
    assert!(first.page.as_ref().unwrap().has_more());
    let range = owner
        .read_recording(first.inspection_id.as_ref().unwrap(), 257, 256)
        .unwrap();
    let second = settle(&mut owner, &range.id);
    assert_eq!(second.recording.as_ref().unwrap().id, recording.id);
    facts.extend_from_slice(second.page.as_ref().unwrap().facts());
    assert_eq!(facts.len() as u64, recording.finalized_fact_count.unwrap());
    assert_eq!(
        facts
            .iter()
            .filter(|fact| matches!(fact.payload(), CanJournalPayload::FrameObserved(_)))
            .count(),
        70
    );
    for raw in &observed.state.observations {
        let fact = facts
            .iter()
            .find(|fact| fact.sequence().value() == raw.sequence)
            .unwrap();
        assert_eq!(fact.at().as_nanos(), raw.at_ns);
        assert_eq!(
            fact.payload(),
            &CanJournalPayload::FrameObserved(raw.observation.clone())
        );
    }
    assert_eq!(fresh, owner.current().unwrap());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn retained_attempt_inspection_and_job_limits_never_delete_artifacts_or_queue_work() {
    let root = directory();
    let mut owner = BackgroundVirtualWorkspace::default();
    owner.bind_recording_directory(root.clone()).unwrap();
    owner.open(definition(), Some(0)).unwrap();
    let mut first_job = None;
    for _ in 0..8 {
        let before = owner.current().unwrap();
        let admitted = owner
            .control(
                before.token,
                Some(before.revision),
                VirtualAutomationOperation::Start,
            )
            .unwrap();
        let id = admitted.job.unwrap().id;
        first_job.get_or_insert_with(|| id.clone());
        assert_eq!(settle(&mut owner, &id).state, "succeeded");
        let stopped = apply(&mut owner, VirtualAutomationOperation::Stop);
        owner
            .discard_recording(stopped.token, stopped.revision)
            .unwrap();
        apply(&mut owner, VirtualAutomationOperation::NewRun);
    }
    let before = owner.current().unwrap();
    assert!(
        owner
            .control(
                before.token,
                Some(before.revision),
                VirtualAutomationOperation::Start
            )
            .is_err()
    );
    assert_eq!(before, owner.current().unwrap());
    let recordings = owner.recordings().unwrap();
    assert_eq!(recordings.len(), 8);
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 8);
    let mut inspection = None;
    for _ in 0..4 {
        let opening = owner.open_recording(&recordings[0].id).unwrap();
        let opened = settle(&mut owner, &opening.id);
        assert!(matches!(
            opened.page.as_ref().unwrap().disposition(),
            LocalRecordingDisposition::RecoverableUncleanPrefix { .. }
        ));
        inspection = opened.inspection_id;
    }
    assert!(owner.open_recording(&recordings[0].id).is_err());
    for _ in 0..6 {
        let range = owner
            .read_recording(inspection.as_ref().unwrap(), 1, 1)
            .unwrap();
        assert_eq!(settle(&mut owner, &range.id).state, "succeeded");
    }
    assert!(
        owner.job(&first_job.unwrap()).is_err(),
        "only bounded terminal job metadata expires"
    );
    assert_eq!(owner.recordings().unwrap().len(), 8);
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 8);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_start_and_save_keep_failed_handles_and_never_retry_a_clean_claim() {
    let root = directory();
    std::fs::write(&root, b"not a directory").unwrap();
    let mut owner = BackgroundVirtualWorkspace::default();
    owner.bind_recording_directory(root.clone()).unwrap();
    let ready = owner.open(definition(), Some(0)).unwrap();
    let admitted = owner
        .control(
            ready.token,
            Some(ready.revision),
            VirtualAutomationOperation::Start,
        )
        .unwrap();
    let failure = settle(&mut owner, &admitted.job.unwrap().id);
    assert_eq!(failure.state, "failed");
    let failed = owner.current().unwrap();
    assert_eq!(failed.state.phase, MotorWorkspacePhase::Ready);
    assert_eq!(failed.revision, ready.revision + 2);
    assert_eq!(failed.recording.as_ref().unwrap().state, "failed");
    assert!(owner.open(definition(), Some(failed.revision)).is_err());
    assert!(
        owner
            .control(
                failed.token,
                Some(failed.revision),
                VirtualAutomationOperation::NewRun
            )
            .is_err()
    );
    assert!(
        owner
            .control(
                failed.token,
                Some(failed.revision),
                VirtualAutomationOperation::Start
            )
            .is_err()
    );
    let discarded = owner
        .discard_recording(failed.token, failed.revision)
        .unwrap();
    assert_eq!(discarded.recording.as_ref().unwrap().state, "discarded");
    assert!(
        owner
            .control(
                discarded.token,
                Some(discarded.revision),
                VirtualAutomationOperation::Start
            )
            .is_err()
    );
    owner
        .control(
            discarded.token,
            Some(discarded.revision),
            VirtualAutomationOperation::NewRun,
        )
        .unwrap();
    std::fs::remove_file(&root).unwrap();
    let running = apply(&mut owner, VirtualAutomationOperation::Start); // Explicit fresh attempt, never a job retry.
    assert_eq!(owner.recordings().unwrap().len(), 2);
    assert_ne!(
        running.recording.as_ref().unwrap().id,
        failed.recording.as_ref().unwrap().id
    );
    let stopped = apply(&mut owner, VirtualAutomationOperation::Stop);
    let artifact = std::fs::read_dir(&root)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    std::fs::create_dir(artifact.join("manifest.v1")).unwrap();
    let admitted = owner
        .save_recording(stopped.token, Some(stopped.revision))
        .unwrap();
    assert_eq!(
        settle(&mut owner, &admitted.job.unwrap().id).state,
        "failed"
    );
    let failed_save = owner.current().unwrap();
    assert_eq!(failed_save.state.phase, MotorWorkspacePhase::Stopped);
    assert_eq!(failed_save.recording.as_ref().unwrap().state, "failed");
    std::fs::remove_dir(artifact.join("manifest.v1")).unwrap();
    assert!(
        owner
            .save_recording(failed_save.token, Some(failed_save.revision))
            .is_err()
    );
    assert_eq!(failed_save, owner.current().unwrap());
    assert!(
        owner
            .open(definition(), Some(failed_save.revision))
            .is_err()
    );
    let discarded = owner
        .discard_recording(failed_save.token, failed_save.revision)
        .unwrap();
    assert_eq!(discarded.recording.as_ref().unwrap().state, "discarded");
    let open = owner
        .open_recording(&failed_save.recording.unwrap().id)
        .unwrap();
    assert!(matches!(
        settle(&mut owner, &open.id).page.unwrap().disposition(),
        LocalRecordingDisposition::RecoverableUncleanPrefix { .. }
    ));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn changed_artifact_refuses_old_reader_and_new_open_exposes_only_verified_prefix() {
    let root = directory();
    let mut owner = BackgroundVirtualWorkspace::default();
    owner.bind_recording_directory(root.clone()).unwrap();
    owner.open(definition(), Some(0)).unwrap();
    apply(&mut owner, VirtualAutomationOperation::Start);
    apply(
        &mut owner,
        VirtualAutomationOperation::Action {
            action_id: "high".into(),
        },
    );
    apply(
        &mut owner,
        VirtualAutomationOperation::Advance { delta_ms: 100 },
    );
    let stopped = apply(&mut owner, VirtualAutomationOperation::Stop);
    let save = owner
        .save_recording(stopped.token, Some(stopped.revision))
        .unwrap();
    settle(&mut owner, &save.job.unwrap().id);
    let recording = owner.current().unwrap().recording.unwrap();
    let opening = owner.open_recording(&recording.id).unwrap();
    let opened = settle(&mut owner, &opening.id);
    let artifact = std::fs::read_dir(&root)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    std::fs::remove_file(artifact.join("chunks/00000000000000000005.chunk")).unwrap();
    let before = owner.current().unwrap();
    let read = owner
        .read_recording(opened.inspection_id.as_ref().unwrap(), 1, 256)
        .unwrap();
    let rejected = settle(&mut owner, &read.id);
    assert_eq!(rejected.state, "failed");
    assert!(rejected.page.is_none());
    assert_eq!(before, owner.current().unwrap());
    let open = owner.open_recording(&recording.id).unwrap();
    let prefix = settle(&mut owner, &open.id);
    assert!(matches!(
        prefix.page.as_ref().unwrap().disposition(),
        LocalRecordingDisposition::RecoverableUncleanPrefix { fact_count: 4, .. }
    ));
    assert_eq!(prefix.page.as_ref().unwrap().facts().len(), 4);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_background_advance_returns_partial_original_owner_and_unclean_prefix() {
    let root = directory();
    let mut spec = definition().spec().clone();
    spec.status_period_ms = 10;
    let mut owner = BackgroundVirtualWorkspace::default();
    owner.bind_recording_directory(root.clone()).unwrap();
    owner
        .open(MotorWorkspaceDefinition::validate(spec).unwrap(), Some(0))
        .unwrap();
    apply(&mut owner, VirtualAutomationOperation::Start);
    let before = apply(
        &mut owner,
        VirtualAutomationOperation::Action {
            action_id: "high".into(),
        },
    );
    let artifact = std::fs::read_dir(&root)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let obstruction = artifact.join("chunks/00000000000000000010.chunk");
    std::fs::create_dir(&obstruction).unwrap();
    let admitted = owner
        .control(
            before.token,
            Some(before.revision),
            VirtualAutomationOperation::Advance { delta_ms: 100 },
        )
        .unwrap();
    let job = settle(&mut owner, &admitted.job.unwrap().id);
    assert_eq!(job.state, "failed");
    let failed = owner.current().unwrap();
    assert_eq!(failed.instance_id, before.instance_id);
    assert_eq!(failed.token, before.token);
    assert_eq!(failed.state.phase, MotorWorkspacePhase::Faulted);
    assert!(
        failed.state.virtual_time_ns > 0,
        "failed I/O never rolls back admitted source work"
    );
    assert!(failed.state.total_observations > before.state.total_observations);
    assert_eq!(failed.recording.as_ref().unwrap().completed_fact_writes, 9);
    assert_eq!(failed.recording.as_ref().unwrap().state, "failed");
    assert!(
        owner
            .save_recording(failed.token, Some(failed.revision))
            .is_err()
    );
    assert!(owner.open(definition(), Some(failed.revision)).is_err());
    let discarded = owner
        .discard_recording(failed.token, failed.revision)
        .unwrap();
    assert_eq!(discarded.recording.as_ref().unwrap().state, "discarded");
    let replacement = owner
        .control(
            discarded.token,
            Some(discarded.revision),
            VirtualAutomationOperation::NewRun,
        )
        .unwrap();
    assert_ne!(replacement.token, failed.token);
    std::fs::remove_dir(obstruction).unwrap();
    let opening = owner.open_recording(&failed.recording.unwrap().id).unwrap();
    let prefix = settle(&mut owner, &opening.id);
    assert!(matches!(
        prefix.page.as_ref().unwrap().disposition(),
        LocalRecordingDisposition::RecoverableUncleanPrefix { fact_count: 9, .. }
    ));
    assert_eq!(prefix.page.as_ref().unwrap().facts().len(), 9);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn closing_inspections_releases_capacity_without_changing_live_run_or_files() {
    let root = directory();
    let mut owner = BackgroundVirtualWorkspace::default();
    owner.bind_recording_directory(root.clone()).unwrap();
    owner.open(definition(), Some(0)).unwrap();
    apply(&mut owner, VirtualAutomationOperation::Start);
    apply(
        &mut owner,
        VirtualAutomationOperation::Advance { delta_ms: 100 },
    );
    let stopped = apply(&mut owner, VirtualAutomationOperation::Stop);
    let save = owner
        .save_recording(stopped.token, Some(stopped.revision))
        .unwrap();
    settle(&mut owner, &save.job.unwrap().id);
    let original = owner.current().unwrap();
    let id = original.recording.as_ref().unwrap().id.clone();
    for _ in 0..6 {
        let job = owner.open_recording(&id).unwrap();
        let opened = settle(&mut owner, &job.id);
        let inspection = opened.inspection_id.unwrap();
        assert!(
            owner
                .close_recording_inspection("foreign:inspection:1")
                .is_err()
        );
        owner.close_recording_inspection(&inspection).unwrap();
        owner.close_recording_inspection(&inspection).unwrap();
        assert!(owner.read_recording(&inspection, 1, 1).is_err());
        assert_eq!(owner.current().unwrap(), original);
    }
    assert!(std::fs::read_dir(&root).unwrap().next().is_some());
    std::fs::remove_dir_all(root).unwrap();
}
