use std::time::{SystemTime, UNIX_EPOCH};

use cansim_application::run_recording_demo;
use cansim_recording_local::recover;

#[test]
fn recording_demo_creates_a_finalized_private_virtual_classic_and_fd_recording() {
    let directory = std::env::temp_dir().join(format!(
        "cansim-recording-demo-contract-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock must be after the Unix epoch")
            .as_nanos()
    ));
    let report = run_recording_demo(&directory).expect("the fixed virtual recording must finalize");

    assert_eq!(report.recording_id(), 1);
    assert_eq!(report.fact_count(), 9);
    assert_eq!(report.final_sequence(), 9);
    assert!(directory.join("header.v1").is_file());
    assert!(directory.join("manifest.v1").is_file());
    assert!(matches!(
        recover(&directory),
        Ok(cansim_recording_local::LocalRecordingRecovery::Finalized { .. })
    ));

    std::fs::remove_dir_all(&directory).expect("test-owned recording directory must be removable");
}

#[test]
fn recording_demo_refuses_to_overwrite_an_existing_directory() {
    let directory = std::env::temp_dir().join(format!(
        "cansim-recording-demo-existing-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock must be after the Unix epoch")
            .as_nanos()
    ));
    std::fs::create_dir(&directory).expect("test directory must be created");

    let error =
        run_recording_demo(&directory).expect_err("existing directories must never be reused");
    assert!(matches!(
        error,
        cansim_application::RecordingDemoError::Start(_)
    ));
    assert_eq!(
        std::fs::read_dir(&directory)
            .expect("existing directory remains readable")
            .count(),
        0
    );

    std::fs::remove_dir_all(&directory).expect("test-owned directory must be removable");
}
