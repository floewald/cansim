use cansim_application::{LocalRecordingAnalysis, run_recording_demo};
use cansim_cli::{CliCommand, parse_arguments, render_recording_inspection};

fn unique_directory(label: &str) -> std::path::PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("cansim-cli-inspection-{label}-{nonce}"))
}

#[test]
fn inspection_parser_requires_an_existing_input_and_bounded_limit() {
    let arguments = vec![
        "inspect".into(),
        "recording-v1".into(),
        "--input".into(),
        "/tmp/example".into(),
        "--limit".into(),
        "2".into(),
    ];
    assert!(matches!(
        parse_arguments(&arguments),
        Ok(CliCommand::InspectRecordingV1 { limit: 2, .. })
    ));
    assert!(parse_arguments(&["inspect".into(), "recording-v1".into()]).is_err());
    assert!(
        parse_arguments(&[
            "inspect".into(),
            "recording-v1".into(),
            "--input".into(),
            "/tmp/example".into(),
            "--limit".into(),
            "0".into()
        ])
        .is_err()
    );
}

#[test]
fn inspection_renderer_only_formats_an_application_page() {
    let directory = unique_directory("render");
    run_recording_demo(&directory).unwrap();
    let page = LocalRecordingAnalysis::open(directory.clone())
        .unwrap()
        .page(None, 2)
        .unwrap();
    let rendered = render_recording_inspection(&page);
    assert!(rendered.contains("mode: read-only; hardware: not used"));
    assert!(rendered.contains("facts returned: 2; has more: true"));
    assert!(rendered.contains("RecordingStarted"));
    std::fs::remove_dir_all(directory).unwrap();
}
