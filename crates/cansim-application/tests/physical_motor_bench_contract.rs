use cansim_application::{
    DEVELOPMENT_BENCH_ADAPTER, DEVELOPMENT_BENCH_BITRATE, PhysicalSessionSource,
    create_physical_motor_bench_fixture,
};
use cansim_recording_local::PhysicalRecordingDisposition;

fn directory() -> std::path::PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("cansim-physical-motor-bench-{nonce}"))
}

#[test]
fn fake_fixture_reopens_raw_loss_and_segmented_motor_evidence() {
    let directory = directory();
    let fixture = create_physical_motor_bench_fixture(&directory).unwrap();
    let analysis = fixture.analysis();

    assert_eq!(fixture.nominal_bitrate(), DEVELOPMENT_BENCH_BITRATE);
    assert!(matches!(
        analysis.snapshot().source(),
        PhysicalSessionSource::FakeGatewayTest { adapter, .. } if adapter == DEVELOPMENT_BENCH_ADAPTER
    ));
    assert!(matches!(
        analysis.recovery().disposition(),
        PhysicalRecordingDisposition::Finalized { .. }
    ));
    assert!(!analysis.recovery().source_history_exhausted());
    assert_eq!(analysis.page(None, 16).unwrap().facts().len(), 4);
    assert_eq!(analysis.samples().len(), 2);
    assert_ne!(
        analysis.samples()[0].segment(),
        analysis.samples()[1].segment()
    );
    assert_eq!(
        analysis.current_values().unwrap().actual_position_ticks(),
        225
    );

    let report = fixture.report();
    assert_eq!(
        report.source_label(),
        "Fake gateway test — not live hardware"
    );
    assert!(report.finalized());
    assert_eq!(report.facts().len(), 4);
    assert_eq!(report.facts()[2].kind(), "Gateway data loss");
    assert_eq!(report.samples()[1].raw_sequence(), 4);

    std::fs::remove_dir_all(directory).unwrap();
}
