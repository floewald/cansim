use cansim_application::PhysicalStreamCapture;
use cansim_cli::parse_arguments;
use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier, RecordingId};
use cansim_physical::recording::PhysicalRecordingContext;
use cansim_physical::{
    DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence, HostDataLoss,
    HostDataLossReason, HostEventMetadata, HostProtocolFault, HostProtocolFaultKind,
    HostReceiptTimeUs, PhysicalAdapterCapabilities, PhysicalCanFrameObserved, PhysicalChannelId,
    PhysicalConfigEpoch, PhysicalDataLossQuantity, PhysicalEventMetadata, PhysicalGatewayEvent,
    PhysicalHistorySource, PhysicalTimeUs,
};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const LARGE: u64 = 9_007_199_254_740_993;
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        Self(std::env::temp_dir().join(format!(
            "cansim-summary-{}-{}-\"ä",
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
fn metadata(sequence: u64) -> PhysicalEventMetadata {
    PhysicalEventMetadata::new(
        AdapterId::new(LARGE),
        PhysicalChannelId::new(7),
        GatewayBootId::new(LARGE + 2),
        PhysicalConfigEpoch::new(3),
        GatewayStreamSequence::new(sequence),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(LARGE + 4),
            DeviceTimestampProvenance::SoftwareReceive,
        ),
        HostReceiptTimeUs::new(LARGE + 6),
    )
}
fn capability() -> PhysicalGatewayEvent {
    PhysicalGatewayEvent::Capabilities(
        PhysicalAdapterCapabilities::new(metadata(10), 500_000, true, false).unwrap(),
    )
}
fn status() -> PhysicalGatewayEvent {
    PhysicalGatewayEvent::CanFrameObserved(
        PhysicalCanFrameObserved::new(
            metadata(11),
            CanCapturePoint::AdapterBusCapture,
            CanFrame::classic_data(
                CanIdentifier::standard(0x101).unwrap(),
                &[0, 0, 0, 0, 4, 1, 100, 0],
            )
            .unwrap(),
        )
        .unwrap(),
    )
}
fn fault() -> PhysicalGatewayEvent {
    PhysicalGatewayEvent::HostProtocolFault(HostProtocolFault::new(
        HostEventMetadata::new(None, HostReceiptTimeUs::new(LARGE)),
        HostProtocolFaultKind::EventBeforeCapabilities,
    ))
}
fn recording(events: Vec<PhysicalGatewayEvent>, finalize: bool) -> Directory {
    let dir = Directory::new();
    let mut capture = PhysicalStreamCapture::create(
        &dir.0,
        PhysicalRecordingContext {
            recording_id: RecordingId::new(LARGE),
            source: PhysicalHistorySource::FakeGatewayTest {
                adapter: AdapterId::new(LARGE),
                channel: PhysicalChannelId::new(7),
            },
        },
    )
    .unwrap();
    for event in events {
        capture.record(event).unwrap();
    }
    if finalize {
        capture.finish().unwrap();
    }
    dir
}
fn inspect(path: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
        .args(["inspect", "physical-stream-v1", "--input"])
        .arg(path)
        .arg("--summary-json")
        .output()
        .unwrap()
}
fn json(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    let value =
        serde_json::from_slice(&output.stdout).expect("stdout must contain one JSON document only");
    assert_decimal_quantities(&value, "$");
    value
}
// Assert the scalar convention across every exercised concern/capability, not
// only the large fields that motivated it. Version is the sole JSON number.
fn assert_decimal_quantities(value: &Value, path: &str) {
    match value {
        Value::Number(_) => assert_eq!(
            path, "$.version",
            "quantities must be exact decimal strings"
        ),
        Value::Object(values) => {
            for (key, value) in values {
                assert_decimal_quantities(value, &format!("{path}.{key}"));
            }
        }
        Value::Array(values) => {
            for (index, value) in values.iter().enumerate() {
                assert_decimal_quantities(value, &format!("{path}[{index}]"));
            }
        }
        _ => {}
    }
}
fn files(path: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut result = Vec::new();
    for entry in std::fs::read_dir(path).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            result.extend(files(&path));
        } else {
            result.push((path.clone(), std::fs::read(path).unwrap()));
        }
    }
    result.sort();
    result
}

#[test]
fn summary_grammar_is_explicit_and_cannot_select_hardware_or_another_family() {
    for argv in [
        vec![
            "inspect",
            "physical-stream-v1",
            "--input",
            "/saved",
            "--summary-json",
        ],
        vec![
            "inspect",
            "physical-stream-v1",
            "--summary-json",
            "--input",
            "/saved",
        ],
    ] {
        assert!(parse_arguments(&argv.into_iter().map(String::from).collect::<Vec<_>>()).is_ok());
    }
    for argv in [
        vec![
            "inspect",
            "physical-stream-v1",
            "--input",
            "/saved",
            "--summary-json",
            "--summary-json",
        ],
        vec![
            "inspect",
            "physical-stream-v1",
            "--input",
            "/saved",
            "--summary-json",
            "--limit",
            "1",
        ],
        vec![
            "inspect",
            "physical-stream-v1",
            "--summary-json",
            "--limit",
            "1",
            "--input",
            "/saved",
        ],
        vec![
            "inspect",
            "physical-snapshot-v1",
            "--input",
            "/saved",
            "--summary-json",
        ],
        vec![
            "inspect",
            "recording-v1",
            "--input",
            "/saved",
            "--summary-json",
        ],
        vec![
            "inspect",
            "physical-stream-v1",
            "--summary-json",
            "--port",
            "/dev/fake",
        ],
        vec!["inspect", "physical-stream-v1", "--summary-json"],
        vec!["inspect", "physical-stream-v1", "--input", "--summary-json"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_cansim-cli"))
            .args(argv)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(
            output.stdout.is_empty(),
            "errors/help cannot corrupt the machine-output channel"
        );
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn summary_preserves_exact_context_host_only_fault_and_historical_capability_without_paths_or_bytes()
 {
    let dir = recording(vec![fault(), capability(), status()], true);
    let before = files(&dir.0);
    let first = inspect(&dir.0);
    let second = inspect(&dir.0);
    assert_eq!(
        first.stdout, second.stdout,
        "offline output must be deterministic"
    );
    let value = json(first);
    assert_eq!(value["schema"], "cansim.physical-stream-diagnostic-summary");
    assert_eq!(value["version"], 1);
    assert_eq!(value["recordingId"], LARGE.to_string());
    assert_eq!(value["source"]["kind"], "fakeGatewayTest");
    assert_eq!(value["source"]["adapter"], LARGE.to_string());
    assert_eq!(value["source"]["channel"], "7");
    assert_eq!(value["disposition"]["kind"], "finalized");
    assert_eq!(value["counts"]["facts"], "3");
    assert_eq!(value["counts"]["canFrames"], "1");
    assert_eq!(value["counts"]["classicDataFrames"], "1");
    assert_eq!(value["concerns"][0]["rawFact"], "1");
    assert_eq!(value["concerns"][0]["detail"]["kind"], "hostProtocolFault");
    assert_eq!(
        value["concerns"][0]["detail"]["reason"],
        "EventBeforeCapabilities"
    );
    assert_eq!(
        value["concerns"][0]["hostMetadata"]["observedAtUs"],
        LARGE.to_string()
    );
    assert!(value["concerns"][0]["gatewayMetadata"].is_null());
    assert!(value["concerns"][0]["hostMetadata"]["lastKnownScope"].is_null());
    let cap = &value["lastHistoricalCapability"];
    assert_eq!(cap["nominalBitrateBps"], "500000");
    assert_eq!(
        value["continuousTailCapability"]["nominalBitrateBps"],
        "500000"
    );
    assert_eq!(cap["rawFact"], "2");
    assert_eq!(cap["metadata"]["scope"]["boot"], (LARGE + 2).to_string());
    assert_eq!(cap["metadata"]["deviceTimeUs"], (LARGE + 4).to_string());
    assert_eq!(cap["metadata"]["hostReceivedAtUs"], (LARGE + 6).to_string());
    assert_eq!(cap["metadata"]["timestampProvenance"], "SoftwareReceive");
    assert_eq!(value["sourceHistoryExhausted"], Value::Null);
    assert_eq!(value["limitations"]["liveReadinessAssessed"], false);
    assert_eq!(value["limitations"]["transmitAuthorityGranted"], false);
    assert_eq!(value["limitations"]["fullAuthorityAuditAvailable"], false);
    assert_eq!(value["limitations"]["firmwareBuildIdentity"], Value::Null);
    assert_eq!(value["historicalFixtureStatus"]["actualTicks"], "0");
    assert_eq!(value["historicalFixtureStatus"]["rawFact"], "3");
    let text = value.to_string();
    assert!(!text.contains(dir.0.to_str().unwrap()));
    assert!(!text.contains("payload"));
    assert_eq!(
        files(&dir.0),
        before,
        "inspection cannot mutate source files"
    );
}

#[test]
fn bounded_concerns_keep_total_counts_unknown_loss_and_actual_loss_unit() {
    let host = HostEventMetadata::new(None, HostReceiptTimeUs::new(1));
    let mut events = vec![
        PhysicalGatewayEvent::HostDataLoss(
            HostDataLoss::new(
                host,
                PhysicalDataLossQuantity::Exact(2),
                HostDataLossReason::GatewaySequenceGap,
            )
            .unwrap(),
        ),
        PhysicalGatewayEvent::HostDataLoss(
            HostDataLoss::new(
                host,
                PhysicalDataLossQuantity::Unknown,
                HostDataLossReason::HostBackpressure,
            )
            .unwrap(),
        ),
    ];
    events.extend((0..20).map(|_| fault()));
    let dir = recording(events, true);
    let value = json(inspect(&dir.0));
    assert_eq!(value["counts"]["facts"], "22");
    assert_eq!(value["totalConcerns"], "22");
    assert_eq!(value["omittedConcerns"], "6");
    assert_eq!(value["concerns"].as_array().unwrap().len(), 16);
    assert_eq!(value["concerns"][0]["detail"]["quantity"]["kind"], "exact");
    assert_eq!(value["concerns"][0]["detail"]["quantity"]["count"], "2");
    assert_eq!(
        value["concerns"][0]["detail"]["quantity"]["unit"],
        "eventStreamFacts"
    );
    assert_eq!(
        value["concerns"][1]["detail"]["quantity"]["kind"],
        "unknown"
    );
    assert!(value["concerns"][1]["detail"]["quantity"]["count"].is_null());
    assert!(value["lastHistoricalCapability"].is_null());
    assert!(value["historicalFixtureStatus"].is_null());
}

#[test]
fn finalized_and_unclean_artifacts_never_become_live_readiness() {
    for finalized in [true, false] {
        let dir = recording(vec![capability(), status()], finalized);
        let value = json(inspect(&dir.0));
        assert_eq!(value["limitations"]["completeBusCaptureProven"], false);
        assert_eq!(
            value["disposition"]["kind"],
            if finalized {
                "finalized"
            } else {
                "recoverableUncleanPrefix"
            }
        );
        assert!(!value["lastHistoricalCapability"].is_null());
        assert_eq!(value["continuousTailCapability"].is_null(), !finalized);
        assert_eq!(value["historicalFixtureStatus"].is_null(), !finalized);
    }
}

#[test]
fn missing_or_invalid_artifact_has_no_json_success_body() {
    let dir = Directory::new();
    let missing = inspect(&dir.0);
    assert!(!missing.status.success());
    assert!(missing.stdout.is_empty());
    std::fs::create_dir(&dir.0).unwrap();
    std::fs::write(dir.0.join("physical_stream_header.v1"), b"not a recording").unwrap();
    let invalid = inspect(&dir.0);
    assert!(!invalid.status.success());
    assert!(invalid.stdout.is_empty());
}

#[test]
fn structured_controller_loss_tx_and_scope_concerns_never_become_ecu_success() {
    use cansim_core::{CanFdFlags, CanTxId, ClassicDlc, ErrorStateIndicator};
    use cansim_physical::{
        CanControllerState, GatewayHealthState, GatewayProtocolFault, GatewayProtocolFaultKind,
        HostGatewayDisconnected, HostTxTerminalResultUnknown, PhysicalControllerStateChanged,
        PhysicalDataLoss, PhysicalDataLossReason, PhysicalEventScope, PhysicalGatewayHealth,
        PhysicalTxAccepted, PhysicalTxControllerFailure, PhysicalTxTerminalOutcome,
        PhysicalTxTerminalResult,
    };
    let m = metadata(11);
    let host = HostEventMetadata::new(Some(m.scope()), HostReceiptTimeUs::new(LARGE));
    let changed = HostEventMetadata::new(
        Some(PhysicalEventScope::new(
            m.scope().adapter(),
            m.scope().channel(),
            GatewayBootId::new(LARGE + 3),
            m.scope().configuration(),
        )),
        HostReceiptTimeUs::new(LARGE),
    );
    let mut events = vec![
        capability(),
        status(),
        PhysicalGatewayEvent::DataLoss(
            PhysicalDataLoss::new(
                m,
                PhysicalDataLossQuantity::Exact(3),
                PhysicalDataLossReason::ReceiveOverflow,
            )
            .unwrap(),
        ),
        PhysicalGatewayEvent::ProtocolFault(GatewayProtocolFault::new(
            m,
            GatewayProtocolFaultKind::CrcMismatch,
        )),
        PhysicalGatewayEvent::TxAccepted(PhysicalTxAccepted::new(m, CanTxId::new(LARGE))),
        PhysicalGatewayEvent::TxTerminalResult(PhysicalTxTerminalResult::new(
            m,
            CanTxId::new(LARGE),
            PhysicalTxTerminalOutcome::ControllerReportedFailure(
                PhysicalTxControllerFailure::NoAcknowledgement,
            ),
        )),
        PhysicalGatewayEvent::TxTerminalResult(PhysicalTxTerminalResult::new(
            m,
            CanTxId::new(LARGE + 1),
            PhysicalTxTerminalOutcome::Unknown,
        )),
        PhysicalGatewayEvent::TxTerminalResult(PhysicalTxTerminalResult::new(
            m,
            CanTxId::new(LARGE + 2),
            PhysicalTxTerminalOutcome::ControllerReportedSuccess,
        )),
        PhysicalGatewayEvent::HostTxTerminalResultUnknown(HostTxTerminalResultUnknown::new(
            host,
            CanTxId::new(LARGE),
        )),
        PhysicalGatewayEvent::ControllerStateChanged(PhysicalControllerStateChanged::new(
            m,
            CanControllerState::BusOff,
        )),
        PhysicalGatewayEvent::Health(PhysicalGatewayHealth::new(m, GatewayHealthState::Faulted)),
    ];
    for frame in [
        CanFrame::classic_remote(
            CanIdentifier::standard(0x123).unwrap(),
            ClassicDlc::new(4).unwrap(),
        ),
        CanFrame::fd_data(
            CanIdentifier::extended(0x123).unwrap(),
            &[42; 12],
            CanFdFlags::new(true, ErrorStateIndicator::ErrorPassive),
        )
        .unwrap(),
    ] {
        events.push(PhysicalGatewayEvent::CanFrameObserved(
            PhysicalCanFrameObserved::new(m, CanCapturePoint::AdapterBusCapture, frame).unwrap(),
        ));
    }
    events.push(PhysicalGatewayEvent::HostGatewayDisconnected(
        HostGatewayDisconnected::new(changed),
    ));
    let dir = recording(events, true);
    let value = json(inspect(&dir.0));
    assert_eq!(value["counts"]["classicDataFrames"], "1");
    assert_eq!(value["counts"]["classicRemoteFrames"], "1");
    assert_eq!(value["counts"]["canFdFrames"], "1");
    assert_eq!(value["counts"]["txAccepted"], "1");
    assert_eq!(value["counts"]["txTerminal"], "3");
    let concerns = value["concerns"].as_array().unwrap();
    let detail = |kind| {
        concerns
            .iter()
            .find(|v| v["detail"]["kind"] == kind)
            .unwrap()["detail"]
            .clone()
    };
    assert_eq!(detail("gatewayDataLoss")["quantity"]["count"], "3");
    assert_eq!(detail("gatewayProtocolFault")["reason"], "CrcMismatch");
    assert_eq!(detail("unknownTx")["txId"], LARGE.to_string());
    assert_eq!(
        detail("txNotSuccessful")["outcome"]["kind"],
        "controllerReportedFailure"
    );
    assert_eq!(
        detail("txNotSuccessful")["outcome"]["reason"],
        "NoAcknowledgement"
    );
    assert!(
        concerns
            .iter()
            .any(|v| v["detail"]["outcome"]["kind"] == "unknown")
    );
    assert_eq!(detail("controllerState")["state"], "BusOff");
    assert_eq!(detail("gatewayHealth")["state"], "Faulted");
    assert_eq!(
        detail("scopeChanged")["observed"]["boot"],
        (LARGE + 3).to_string()
    );
    assert!(!detail("gatewayDisconnected").is_null());
    assert!(value["continuousTailCapability"].is_null());
    assert!(value["historicalFixtureStatus"].is_null());
    assert_eq!(value["limitations"]["transmitAuthorityGranted"], false);
}
