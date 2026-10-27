use cansim_application::{
    MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspacePhase, MotorWorkspaceSession,
    MotorWorkspaceSpec,
};
use cansim_core::{CanJournalPayload, RecordingId, VirtualInstant, VirtualRecordingCapacity};
use cansim_motor_target_v1::{MotorTargetScenario, MotorTargetScenarioError, TargetCommand};
use cansim_recording_local::{
    LocalRecordingDisposition, LocalRecordingReader, LocalVirtualRecording, VirtualCaptureProfile,
};
use std::{fs, time::Instant};

fn definition() -> MotorWorkspaceDefinition {
    MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
        version: 1,
        profile: "motor-target-v1".into(),
        mode: "virtual".into(),
        name: "Recorded motor".into(),
        status_period_ms: 10,
        actions: vec![
            MotorWorkspaceAction {
                id: "high".into(),
                target_ticks: 750,
            },
            MotorWorkspaceAction {
                id: "low".into(),
                target_ticks: 250,
            },
        ],
        panel: None,
        cyclic_command: None,
    })
    .unwrap()
}

fn root(label: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "cansim-managed-motor-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&path).unwrap();
    path
}

#[test]
fn interactive_recording_precedes_emissions_and_saves_original_facts_beyond_display_window() {
    let root = root("session");
    let path = root.join("capture");
    let mut run = MotorWorkspaceSession::new(definition());
    assert!(run.start_recorded(&root, RecordingId::new(81)).is_err());
    assert_eq!(run.snapshot().unwrap().phase, MotorWorkspacePhase::Ready);
    run.start_recorded(&path, RecordingId::new(82)).unwrap();
    run.apply_action("high").unwrap();
    run.advance_by_ms(1000).unwrap();
    let live = run.snapshot().unwrap();
    assert!(live.omitted_observations > 0);
    assert!(
        run.save_recording().is_err(),
        "Save must not freeze or finalize a Running run"
    );
    run.stop().unwrap();
    run.save_recording().unwrap();
    let reader = LocalRecordingReader::open(&path).unwrap();
    assert_eq!(reader.profile(), VirtualCaptureProfile::MotorTargetV1);
    assert!(matches!(
        reader.disposition(),
        LocalRecordingDisposition::Finalized { .. }
    ));
    let mut saved = Vec::new();
    let mut at = 1;
    loop {
        let page = reader.page_from(at, 256).unwrap();
        saved.extend_from_slice(page.facts());
        match page.next_sequence() {
            Some(next) => at = next,
            None => break,
        }
    }
    assert!(matches!(
        saved[0].payload(),
        CanJournalPayload::RecordingStarted(_)
    ));
    assert_eq!(
        saved
            .iter()
            .filter(|fact| matches!(fact.payload(), CanJournalPayload::FrameObserved(_)))
            .count(),
        live.total_observations
    );
    for raw in &live.observations {
        let original = saved
            .iter()
            .find(|fact| fact.sequence().value() == raw.sequence)
            .unwrap();
        assert_eq!(original.at().as_nanos(), raw.at_ns);
        assert_eq!(
            original.payload(),
            &CanJournalPayload::FrameObserved(raw.observation.clone())
        );
    }
    assert_eq!(run.snapshot().unwrap(), live_with_stopped_phase(live));
    fs::remove_dir_all(root).unwrap();
}

fn live_with_stopped_phase(
    mut snapshot: cansim_application::MotorWorkspaceSessionSnapshot,
) -> cansim_application::MotorWorkspaceSessionSnapshot {
    snapshot.phase = MotorWorkspacePhase::Stopped;
    snapshot
}

#[test]
fn cyclic_interactive_recording_uses_same_clock_and_application_reader_profile() {
    use cansim_application::{
        LocalRecordingAnalysis, MotorWorkspaceCyclicCommand, MotorWorkspacePanel,
        MotorWorkspaceSignal, MotorWorkspaceWidget,
    };
    let root = root("cyclic-session");
    let path = root.join("capture");
    let mut spec = definition().spec().clone();
    spec.version = 3;
    spec.status_period_ms = 100;
    spec.actions[0].target_ticks = 600;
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
        period_ms: 20,
        signal: MotorWorkspaceSignal {
            name: "Target".into(),
            start_bit: 0,
            bit_length: 16,
            byte_order: "little_endian".into(),
            minimum: 0,
            maximum: 1000,
        },
    });
    let mut run = MotorWorkspaceSession::new(MotorWorkspaceDefinition::validate(spec).unwrap());
    run.start_recorded(&path, RecordingId::new(88)).unwrap();
    run.apply_action("high").unwrap();
    assert_eq!(run.snapshot().unwrap().total_observations, 0);
    run.advance_by_ms(100).unwrap();
    let snapshot = run.snapshot().unwrap();
    assert_eq!(snapshot.transmitted_commands, 5);
    let status = snapshot.latest_status.unwrap();
    assert_eq!((status.target_ticks, status.actual_ticks), (600, 8));
    run.stop().unwrap();
    run.save_recording().unwrap();
    let analysis = LocalRecordingAnalysis::open(&path).unwrap();
    assert_eq!(analysis.profile(), VirtualCaptureProfile::MotorTargetV1);
    let page = analysis.page(None, 256).unwrap();
    assert_eq!(page.facts().len(), 25);
    let saved_status = page
        .facts()
        .iter()
        .find(|fact| fact.sequence().value() == status.raw_sequence)
        .unwrap();
    assert!(
        matches!(saved_status.payload(),CanJournalPayload::FrameObserved(frame) if frame.frame().identifier().raw()==0x101)
    );
    assert_eq!(saved_status.at().as_nanos(), status.at_ns);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_drain_retains_admitted_prefix_and_can_never_claim_clean_save() {
    let root = root("failed-drain");
    let path = root.join("capture");
    let mut run = MotorWorkspaceSession::new(definition());
    run.start_recorded(&path, RecordingId::new(83)).unwrap();
    run.apply_action("high").unwrap();
    // The first status (facts6..9) persists. Obstruct the next original fact,
    // after actual emissions occurred, not merely before Start could create a file.
    fs::create_dir(path.join("chunks").join("00000000000000000010.chunk")).unwrap();
    assert!(run.advance_by_ms(100).is_err());
    let failed = run.snapshot().unwrap();
    assert_eq!(failed.phase, MotorWorkspacePhase::Faulted);
    assert!(failed.total_observations > 2);
    assert!(
        failed.virtual_time_ns > 0,
        "writer failure is not scheduler rollback"
    );
    run.stop().unwrap();
    assert!(run.save_recording().is_err());
    assert!(
        LocalRecordingReader::open(&path).is_err(),
        "unreadable chunks remain hard errors, not invented prefix integrity"
    );
    fs::remove_dir(path.join("chunks").join("00000000000000000010.chunk")).unwrap();
    let reader = LocalRecordingReader::open(&path).unwrap();
    assert!(matches!(
        reader.disposition(),
        LocalRecordingDisposition::RecoverableUncleanPrefix { fact_count: 9, .. }
    ));
    assert!(!path.join("manifest.v1").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_save_does_not_resume_or_retry_the_stopped_engine() {
    let root = root("failed-save");
    let path = root.join("capture");
    let mut run = MotorWorkspaceSession::new(definition());
    run.start_recorded(&path, RecordingId::new(87)).unwrap();
    run.stop().unwrap();
    let stopped = run.snapshot().unwrap();
    fs::create_dir(path.join("manifest.v1")).unwrap();
    assert!(run.save_recording().is_err());
    assert_eq!(run.snapshot().unwrap(), stopped);
    fs::remove_dir(path.join("manifest.v1")).unwrap();
    assert!(
        run.save_recording()
            .unwrap_err()
            .to_string()
            .contains("recording failed"),
        "removing the obstruction cannot silently retry a failed Save"
    );
    assert!(matches!(
        LocalRecordingReader::open(&path).unwrap().disposition(),
        LocalRecordingDisposition::RecoverableUncleanPrefix { fact_count: 1, .. }
    ));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn original_cyclic_emissions_roundtrip_through_existing_writer_at_maximum_step_rate() {
    let root = std::env::temp_dir().join(format!(
        "cansim-managed-motor-probe-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let path = root.join("capture");
    let mut scenario = MotorTargetScenario::with_cyclic_command_ms(10, 10).unwrap();
    let mut recorder = scenario
        .with_recording_session(|session| {
            LocalVirtualRecording::create(
                session,
                &path,
                RecordingId::new(71),
                VirtualCaptureProfile::ClassicAndCanFd,
                VirtualRecordingCapacity::new(1024, 256 * 1024).unwrap(),
            )
        })
        .unwrap();
    scenario
        .with_recording_session(|session| recorder.drain(session))
        .unwrap();
    scenario
        .stage_cyclic_command(TargetCommand::move_to(600).unwrap())
        .unwrap();
    let operation_started = Instant::now();
    scenario
        .advance_to_with(
            VirtualInstant::from_nanos(1_000_000_000),
            &mut |session, endpoint, sender, frame| {
                recorder
                    .transmit(session, endpoint, sender, frame)
                    .map_err(|error| MotorTargetScenarioError::Emission(error.to_string()))
            },
        )
        .unwrap();
    let drain_started = Instant::now();
    let drained = scenario
        .with_recording_session(|session| recorder.drain(session))
        .unwrap();
    let drain_elapsed = drain_started.elapsed();
    let operation_elapsed = operation_started.elapsed();
    let save_started = Instant::now();
    scenario
        .with_recording_session(|session| recorder.finalize(session))
        .unwrap();
    let save_elapsed = save_started.elapsed();
    let reopen_started = Instant::now();
    let reader = LocalRecordingReader::open(&path).unwrap();
    let reopen_elapsed = reopen_started.elapsed();
    assert!(matches!(
        reader.disposition(),
        LocalRecordingDisposition::Finalized {
            fact_count: 809,
            ..
        }
    ));
    let original = scenario.journal().entries();
    let mut read = Vec::new();
    let mut at = 1;
    loop {
        let page = reader.page_from(at, 256).unwrap();
        read.extend_from_slice(page.facts());
        match page.next_sequence() {
            Some(next) => at = next,
            None => break,
        }
    }
    assert_eq!(read.len(), original.len());
    for (saved, live) in read.iter().zip(original) {
        assert_eq!(saved.sequence(), live.sequence());
        assert_eq!(saved.at(), live.at());
        assert_eq!(saved.payload(), live.payload());
    }
    assert_eq!(
        read.iter()
            .filter(|fact| matches!(fact.payload(), CanJournalPayload::FrameObserved(_)))
            .count(),
        202
    );
    println!(
        "managed maximum-rate 1000ms step: drained={drained}, drain_ms={}, operation_ms={}, save_ms={}, reopen_ms={}",
        drain_elapsed.as_millis(),
        operation_elapsed.as_millis(),
        save_elapsed.as_millis(),
        reopen_elapsed.as_millis()
    );
    fs::remove_dir_all(root).unwrap();
}
