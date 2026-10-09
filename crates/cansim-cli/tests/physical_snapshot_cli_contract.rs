use cansim_application::{
    PhysicalRecordingAnalysis, PhysicalSessionInspection, save_physical_history_snapshot,
};
use cansim_cli::{
    CliCommand, parse_arguments, render_physical_recording_inspection,
    render_physical_recording_summary,
};
use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier, RecordingId};
use cansim_physical::{
    DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence, HostDataLoss,
    HostDataLossReason, HostEventMetadata, HostReceiptTimeUs, PhysicalCanFrameObserved,
    PhysicalChannelId, PhysicalConfigEpoch, PhysicalDataLossQuantity, PhysicalEventMetadata,
    PhysicalGatewayEvent, PhysicalTimeUs,
};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).into()).collect()
}

fn receive_args() -> Vec<String> {
    args(&[
        "receive",
        "gateway-h1",
        "--port",
        "/explicit/gateway",
        "--adapter",
        "1",
        "--channel",
        "0",
        "--duration-ms",
        "5000",
    ])
}

#[test]
fn snapshot_is_an_explicit_paired_option_and_old_receive_still_works() {
    assert!(matches!(
        parse_arguments(&receive_args()),
        Ok(CliCommand::ReceiveGatewayH1 { snapshot: None, .. })
    ));
    let mut input = receive_args();
    input.extend(args(&["--snapshot", "/new/trace", "--recording-id", "17"]));
    let Ok(CliCommand::ReceiveGatewayH1 {
        snapshot: Some(snapshot),
        ..
    }) = parse_arguments(&input)
    else {
        panic!("snapshot should parse")
    };
    assert_eq!(snapshot.output, std::path::PathBuf::from("/new/trace"));
    assert_eq!(snapshot.recording_id, 17);
}

#[test]
fn invalid_receive_options_are_rejected_before_any_device_is_opened() {
    for extra in [
        vec!["--snapshot", "/new/trace"],
        vec!["--recording-id", "17"],
        vec!["--snapshot", "", "--recording-id", "17"],
        vec!["--snapshot", "/new/trace", "--recording-id", "0"],
        vec!["--snapshot", "/new/trace", "--recording-id", "bad"],
        vec![
            "--snapshot",
            "/new/trace",
            "--recording-id",
            "17",
            "--snapshot",
            "/other",
        ],
        vec![
            "--snapshot",
            "/new/trace",
            "--recording-id",
            "17",
            "--recording-id",
            "18",
        ],
    ] {
        let mut input = receive_args();
        input.extend(args(&extra));
        assert!(parse_arguments(&input).is_err(), "{input:?}");
    }
    for (option, invalid) in [
        ("--port", ""),
        ("--adapter", "bad"),
        ("--channel", "65536"),
        ("--duration-ms", "60001"),
    ] {
        let mut input = receive_args();
        let position = input.iter().position(|value| value == option).unwrap();
        input[position + 1] = invalid.into();
        // An invalid first occurrence must not be repaired by repeating it.
        input.extend(args(&[option, "1"]));
        assert!(parse_arguments(&input).is_err());
    }
}

#[test]
fn physical_inspection_is_distinct_from_virtual_and_has_bounded_limits() {
    let input = args(&[
        "inspect",
        "physical-snapshot-v1",
        "--input",
        "/saved/trace",
        "--limit",
        "2",
    ]);
    assert!(matches!(
        parse_arguments(&input),
        Ok(CliCommand::InspectPhysicalSnapshotV1 { limit: 2, .. })
    ));
    for invalid in ["0", "257", "bad"] {
        assert!(
            parse_arguments(&args(&[
                "inspect",
                "physical-snapshot-v1",
                "--input",
                "/saved/trace",
                "--limit",
                invalid
            ]))
            .is_err()
        );
    }
    assert!(parse_arguments(&args(&["inspect", "physical-snapshot-v1", "--input", ""])).is_err());
    assert!(
        parse_arguments(&args(&[
            "inspect",
            "physical-snapshot-v1",
            "--input",
            "/saved/trace",
            "--limit",
            "2",
            "--limit",
            "3"
        ]))
        .is_err()
    );
}

#[test]
fn reopened_inspection_keeps_source_loss_and_finalization_distinct() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    for live in [false, true] {
        let directory = std::env::temp_dir().join(format!("cansim-cli-physical-{nonce}-{live}"));
        let adapter = AdapterId::new(1);
        let channel = PhysicalChannelId::new(0);
        let mut inspection = if live {
            PhysicalSessionInspection::live_esp32_gateway(adapter, channel, 1)
        } else {
            PhysicalSessionInspection::fake_gateway(adapter, channel, 1)
        }
        .unwrap();
        let loss = PhysicalGatewayEvent::HostDataLoss(
            HostDataLoss::new(
                HostEventMetadata::new(None, HostReceiptTimeUs::new(23)),
                PhysicalDataLossQuantity::Exact(2),
                HostDataLossReason::GatewaySequenceGap,
            )
            .unwrap(),
        );
        inspection.ingest(loss.clone()).unwrap();
        assert!(inspection.ingest(loss).is_err());
        save_physical_history_snapshot(&inspection, &directory, RecordingId::new(17)).unwrap();
        let analysis = PhysicalRecordingAnalysis::open(&directory).unwrap();
        assert_eq!(analysis.snapshot(), &inspection.snapshot());
        let rendered = render_physical_recording_inspection(&analysis.page(None, 1).unwrap());
        assert!(rendered.contains("read-only; serial: not opened; CAN transmission: unavailable"));
        assert!(rendered.contains(if live {
            "LiveEsp32Gateway"
        } else {
            "FakeGatewayTest"
        }));
        assert!(rendered.contains("Finalized"));
        assert!(rendered.contains("source retention exhausted: true"));
        assert!(rendered.contains("HostDataLoss"));
        assert!(rendered.contains("Exact(2)"));
        // A finalized file is not a promise of complete physical capture.
        assert!(rendered.contains("not proof of complete bus capture"));
        assert!(
            render_physical_recording_summary(&analysis)
                .contains("historical fixture status: unavailable")
        );
        let offline = std::process::Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
            .args(["inspect", "physical-snapshot-v1", "--input"])
            .arg(&directory)
            .output()
            .unwrap();
        assert!(offline.status.success());
        assert!(
            String::from_utf8(offline.stdout)
                .unwrap()
                .contains("HostDataLoss")
        );

        // An existing destination must be rejected before this invalid serial
        // port is opened; checking just the storage adapter would not prove it.
        let refusal = std::process::Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
            .args([
                "receive",
                "gateway-h1",
                "--port",
                "/nonexistent/serial",
                "--adapter",
                "1",
                "--channel",
                "0",
                "--duration-ms",
                "1",
                "--snapshot",
            ])
            .arg(&directory)
            .args(["--recording-id", "18"])
            .output()
            .unwrap();
        assert!(!refusal.status.success());
        let error = String::from_utf8(refusal.stderr).unwrap();
        assert!(error.contains("snapshot output already exists"));
        assert!(!error.contains("could not open"));
        assert_eq!(
            PhysicalRecordingAnalysis::open(&directory)
                .unwrap()
                .snapshot(),
            analysis.snapshot()
        );
        assert!(
            save_physical_history_snapshot(&inspection, &directory, RecordingId::new(18)).is_err()
        );
        std::fs::remove_dir_all(directory).unwrap();
    }
}

#[test]
fn offline_status_is_fixture_derived_and_never_invented_for_a_near_miss() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    for (extended, lose_continuity) in [(false, false), (true, false), (false, true)] {
        let directory = std::env::temp_dir().join(format!(
            "cansim-cli-status-{nonce}-{extended}-{lose_continuity}"
        ));
        let mut inspection = PhysicalSessionInspection::live_esp32_gateway(
            AdapterId::new(1),
            PhysicalChannelId::new(0),
            2,
        )
        .unwrap();
        let id = if extended {
            CanIdentifier::extended(0x101)
        } else {
            CanIdentifier::standard(0x101)
        }
        .unwrap();
        let metadata = PhysicalEventMetadata::new(
            AdapterId::new(1),
            PhysicalChannelId::new(0),
            GatewayBootId::new(1),
            PhysicalConfigEpoch::new(1),
            GatewayStreamSequence::new(1),
            DeviceTimestamp::new(
                PhysicalTimeUs::new(10),
                DeviceTimestampProvenance::SoftwareReceive,
            ),
            HostReceiptTimeUs::new(20),
        );
        let frame = CanFrame::classic_data(id, &[0xf4, 1, 0xd5, 2, 1, 1, 100, 0]).unwrap();
        inspection
            .ingest(PhysicalGatewayEvent::CanFrameObserved(
                PhysicalCanFrameObserved::new(metadata, CanCapturePoint::AdapterBusCapture, frame)
                    .unwrap(),
            ))
            .unwrap();
        if lose_continuity {
            inspection
                .ingest(PhysicalGatewayEvent::HostDataLoss(
                    HostDataLoss::new(
                        HostEventMetadata::new(Some(metadata.scope()), HostReceiptTimeUs::new(21)),
                        PhysicalDataLossQuantity::Exact(1),
                        HostDataLossReason::GatewaySequenceGap,
                    )
                    .unwrap(),
                ))
                .unwrap();
        }
        save_physical_history_snapshot(&inspection, &directory, RecordingId::new(17)).unwrap();
        let result = std::process::Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
            .args(["inspect", "physical-snapshot-v1", "--input"])
            .arg(&directory)
            .output()
            .unwrap();
        assert!(result.status.success());
        let rendered = String::from_utf8(result.stdout).unwrap();
        assert!(rendered.contains("recording id: 17"));
        assert!(rendered.contains(if extended || lose_continuity {
            "historical fixture status: unavailable"
        } else {
            "historical fixture status: actual=500 ticks; target=725 ticks"
        }));
        assert!(rendered.contains("not measured shaft position"));
        std::fs::remove_dir_all(directory).unwrap();
    }
}
