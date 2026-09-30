use cansim_application::{
    DevelopmentRecordingInspectionError, DevelopmentRecordingInspectionWorkspace,
    LocalRecordingAnalysis, LocalRecordingAnalysisError, MAX_RECORDING_ANALYSIS_PAGE_FACTS,
    run_recording_demo,
};

fn unique_directory(label: &str) -> std::path::PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("cansim-analysis-{label}-{nonce}"))
}

#[test]
fn application_pages_one_immutable_recording_without_replaying_or_writing_it() {
    let directory = unique_directory("page");
    let created = run_recording_demo(&directory).unwrap();
    let analysis = LocalRecordingAnalysis::open(directory.clone()).unwrap();
    let first = analysis.page(None, 2).unwrap();
    assert_eq!(first.recording_id().value(), created.recording_id());
    assert_eq!(first.facts().len(), 2);
    assert!(first.has_more());
    let rest = analysis
        .page(first.next_cursor(), MAX_RECORDING_ANALYSIS_PAGE_FACTS)
        .unwrap();
    assert_eq!(
        first.facts().len() + rest.facts().len(),
        created.fact_count() as usize
    );
    assert!(!rest.has_more());
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn application_rejects_a_cursor_from_another_inspection_even_for_same_artifact() {
    let directory = unique_directory("foreign-cursor");
    run_recording_demo(&directory).unwrap();
    let first_analysis = LocalRecordingAnalysis::open(directory.clone()).unwrap();
    let foreign_cursor = first_analysis.page(None, 1).unwrap().next_cursor().unwrap();
    let second_analysis = LocalRecordingAnalysis::open(directory.clone()).unwrap();
    assert!(matches!(
        second_analysis.page(Some(foreign_cursor), 1),
        Err(LocalRecordingAnalysisError::ForeignCursor)
    ));
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn fixed_development_workspace_owns_opaque_inspection_cursors_not_paths() {
    let directory = unique_directory("development-workspace");
    let created = run_recording_demo(&directory).unwrap();
    let mut workspace = DevelopmentRecordingInspectionWorkspace::new(directory.clone());

    let started = workspace.open_fixture(2).unwrap();
    assert_eq!(
        started.page().recording_id().value(),
        created.recording_id()
    );
    assert_eq!(started.page().facts().len(), 2);
    let next = workspace.next_page(started.inspection_id(), 256).unwrap();
    assert_eq!(
        started.page().facts().len() + next.facts().len(),
        created.fact_count() as usize
    );
    assert!(matches!(
        workspace.next_page(
            DevelopmentRecordingInspectionWorkspace::inspection_id_from_token(999).unwrap(),
            1
        ),
        Err(DevelopmentRecordingInspectionError::UnknownInspection { .. })
    ));
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn fixed_development_workspace_explains_an_absent_fixture_without_creating_it() {
    let directory = unique_directory("missing-development-fixture");
    let mut workspace = DevelopmentRecordingInspectionWorkspace::new(directory.clone());

    assert!(matches!(
        workspace.open_fixture(1),
        Err(DevelopmentRecordingInspectionError::FixtureUnavailable)
    ));
    assert!(!directory.exists());
}
