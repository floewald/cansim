use cansim_application::PhysicalStreamCapture;
use cansim_cli::{CliCommand, parse_arguments};
use cansim_core::{AdapterId, RecordingId};
use cansim_physical::recording::PhysicalRecordingContext;
use cansim_physical::{
    HostEventMetadata, HostProtocolFault, HostProtocolFaultKind, HostReceiptTimeUs,
    PhysicalChannelId, PhysicalGatewayEvent, PhysicalHistorySource,
};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).into()).collect()
}
fn receive_args() -> Vec<String> {
    args(&[
        "receive",
        "gateway-h1",
        "--port",
        "/not-a-serial-device",
        "--adapter",
        "1",
        "--channel",
        "0",
        "--duration-ms",
        "1",
    ])
}
struct Directory(std::path::PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Self(std::env::temp_dir().join(format!(
            "cansim-cli-stream-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )))
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn record_is_paired_exclusive_and_validated_before_hardware_effects() {
    let mut input = receive_args();
    input.extend(args(&["--record", "/new/stream", "--recording-id", "17"]));
    assert!(matches!(
        parse_arguments(&input),
        Ok(CliCommand::ReceiveGatewayH1 {
            recording: Some(_),
            snapshot: None,
            ..
        })
    ));
    for extra in [
        vec!["--record", "/new"],
        vec!["--record", "", "--recording-id", "1"],
        vec!["--record", "/new", "--recording-id", "0"],
        vec![
            "--record",
            "/new",
            "--snapshot",
            "/other",
            "--recording-id",
            "1",
        ],
        vec![
            "--record",
            "/new",
            "--record",
            "/other",
            "--recording-id",
            "1",
        ],
    ] {
        let mut input = receive_args();
        input.extend(args(&extra));
        assert!(parse_arguments(&input).is_err());
    }
    assert!(matches!(
        parse_arguments(&args(&[
            "inspect",
            "physical-stream-v1",
            "--input",
            "/saved"
        ])),
        Ok(CliCommand::InspectPhysicalStreamV1 { .. })
    ));
    assert!(
        parse_arguments(&args(&[
            "inspect",
            "physical-stream-v1",
            "--input",
            "/saved",
            "--limit",
            "257"
        ]))
        .is_err()
    );
}

#[test]
fn offline_binary_exposes_raw_evidence_and_unknown_source_retention_without_serial() {
    let directory = Directory::new();
    let context = PhysicalRecordingContext {
        recording_id: RecordingId::new(17),
        source: PhysicalHistorySource::FakeGatewayTest {
            adapter: AdapterId::new(1),
            channel: PhysicalChannelId::new(0),
        },
    };
    let mut capture = PhysicalStreamCapture::create(&directory.0, context).unwrap();
    capture
        .record(PhysicalGatewayEvent::HostProtocolFault(
            HostProtocolFault::new(
                HostEventMetadata::new(None, HostReceiptTimeUs::new(123)),
                HostProtocolFaultKind::CorruptPacket,
            ),
        ))
        .unwrap();
    capture.finish().unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
        .args(["inspect", "physical-stream-v1", "--input"])
        .arg(&directory.0)
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    for required in [
        "serial: not opened",
        "recording id: 17",
        "FakeGatewayTest",
        "Finalized",
        "source retention: unknown",
        "observed CAN frames: 0",
        "HostProtocolFault",
        "historical fixture status: unavailable",
    ] {
        assert!(text.contains(required), "missing {required}: {text}");
    }
}

#[test]
fn existing_output_is_refused_before_serial_and_port_failure_leaves_an_unclean_artifact() {
    let directory = Directory::new();
    std::fs::create_dir(&directory.0).unwrap();
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_cansim-cli"));
    command
        .args(receive_args())
        .arg("--record")
        .arg(&directory.0)
        .args(["--recording-id", "18"]);
    let output = command.output().unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("output already exists")
    );
    assert_eq!(std::fs::read_dir(&directory.0).unwrap().count(), 0);
    let empty = Directory::new();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
        .args(receive_args())
        .arg("--record")
        .arg(&empty.0)
        .args(["--recording-id", "19"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("not finalized")
    );
    let recovered = std::process::Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
        .args(["inspect", "physical-stream-v1", "--input"])
        .arg(&empty.0)
        .output()
        .unwrap();
    assert!(recovered.status.success());
    assert!(
        String::from_utf8(recovered.stdout)
            .unwrap()
            .contains("RecoverableUncleanPrefix")
    );
}

#[test]
fn offline_diagnostics_count_beyond_the_page_and_report_bounded_concerns() {
    let directory = Directory::new();
    let context = PhysicalRecordingContext {
        recording_id: RecordingId::new(23),
        source: PhysicalHistorySource::FakeGatewayTest {
            adapter: AdapterId::new(1),
            channel: PhysicalChannelId::new(0),
        },
    };
    let mut capture = PhysicalStreamCapture::create(&directory.0, context).unwrap();
    for _ in 0..20 {
        capture
            .record(PhysicalGatewayEvent::HostProtocolFault(
                HostProtocolFault::new(
                    HostEventMetadata::new(None, HostReceiptTimeUs::new(10)),
                    HostProtocolFaultKind::CorruptPacket,
                ),
            ))
            .unwrap();
    }
    capture.finish().unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
        .args(["inspect", "physical-stream-v1", "--input"])
        .arg(&directory.0)
        .args(["--limit", "1"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("FakeGatewayTest"));
    assert!(text.contains("facts returned: 1; has more: true"));
    assert!(text.contains("diagnostic concerns: 20; shown: 16; omitted: 4"));
    assert!(text.contains("concern raw #16: HostProtocolFault"));
    assert!(text.contains("firmware build identity: unavailable"));
    assert!(text.contains("full authority audit: unavailable"));
    assert!(text.contains("historical receive assessment: NoContinuousCapabilityEvidence"));
    assert!(text.contains("not live readiness or TX authority"));
    assert!(!text.contains("lost CAN frames"));
}

#[test]
fn historical_match_and_mismatch_do_not_hide_unclean_capability_evidence() {
    use cansim_physical::{
        DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence,
        PhysicalAdapterCapabilities, PhysicalConfigEpoch, PhysicalEventMetadata, PhysicalTimeUs,
    };
    for (nominal, finalized, expected) in [
        (500_000, true, "ObservedMatch"),
        (250_000, true, "NominalBitrateMismatch"),
        (500_000, false, "NoContinuousCapabilityEvidence"),
    ] {
        let directory = Directory::new();
        let context = PhysicalRecordingContext {
            recording_id: RecordingId::new(24),
            source: PhysicalHistorySource::FakeGatewayTest {
                adapter: AdapterId::new(1),
                channel: PhysicalChannelId::new(0),
            },
        };
        let mut capture = PhysicalStreamCapture::create(&directory.0, context).unwrap();
        let metadata = PhysicalEventMetadata::new(
            context.source.adapter(),
            context.source.channel(),
            GatewayBootId::new(7),
            PhysicalConfigEpoch::new(3),
            GatewayStreamSequence::new(10),
            DeviceTimestamp::new(
                PhysicalTimeUs::new(100),
                DeviceTimestampProvenance::SoftwareReceive,
            ),
            HostReceiptTimeUs::new(200),
        );
        capture
            .record(PhysicalGatewayEvent::Capabilities(
                PhysicalAdapterCapabilities::new(metadata, nominal, true, false).unwrap(),
            ))
            .unwrap();
        if finalized {
            capture.finish().unwrap();
        }
        drop(capture);
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
            .args(["inspect", "physical-stream-v1", "--input"])
            .arg(&directory.0)
            .args(["--limit", "1"])
            .output()
            .unwrap();
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(
            text.contains(&format!("historical receive assessment: {expected}")),
            "{text}"
        );
        assert!(text.contains("last historical capability: raw #1"));
        assert!(
            text.contains(
                "desired fixture receive profile: Classic CAN receive only; 500000 bit/s"
            )
        );
        assert!(text.contains("not live readiness or TX authority"));
        if !finalized {
            assert!(!text.contains("ObservedMatch"));
        }
    }
}
