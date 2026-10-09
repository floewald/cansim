//! Offline acceptance of bytes actually captured from the isolated ESP bench.
//! This does not reconnect hardware or replay CAN commands.

use cansim_application::{PhysicalDiagnosticConcernKind, PhysicalStreamRecordingAnalysis};
use cansim_core::{AdapterId, RecordingId};
use cansim_physical::{
    HostDataLossReason, HostProtocolFaultKind, PhysicalChannelId, PhysicalDataLossQuantity,
    PhysicalGatewayEvent, PhysicalHistorySource,
};
use std::path::PathBuf;

struct CapturedPrefix(PathBuf);

#[test]
fn real_injected_gateway_fault_retains_framing_loss_and_segmented_recovery() {
    // Original persisted bytes from the actual fault-bench run. This protects
    // offline analysis and provenance; it does not reproduce USB delivery.
    let directory = CapturedPrefix::from_fixture("fault-gateway-2026-10-09-prefix.hex", 8, false);
    let analysis = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert_eq!(analysis.context().recording_id, RecordingId::new(31101));
    assert_eq!(analysis.facts().len(), 8);
    let diagnostics = analysis.diagnostics();
    assert_eq!(diagnostics.counts.capability_reports, 1);
    assert_eq!(diagnostics.counts.can_frames, 5);
    assert_eq!(
        diagnostics.counts.tx_accepted + diagnostics.counts.tx_terminal,
        0
    );
    assert_eq!(diagnostics.total_concerns, 2);
    assert_eq!(diagnostics.concerns[0].raw_fact.value(), 5);
    assert_eq!(
        diagnostics.concerns[0].kind,
        PhysicalDiagnosticConcernKind::HostProtocolFault {
            kind: HostProtocolFaultKind::PacketFramingInvalid,
        }
    );
    assert_eq!(diagnostics.concerns[1].raw_fact.value(), 6);
    assert_eq!(
        diagnostics.concerns[1].kind,
        PhysicalDiagnosticConcernKind::HostDataLoss {
            quantity: PhysicalDataLossQuantity::Exact(1),
            reason: HostDataLossReason::GatewaySequenceGap,
        }
    );
    for (index, host_time) in [(4, 328_912), (5, 337_930)] {
        let event = analysis.facts()[index].event();
        assert!(
            event.gateway_metadata().is_none(),
            "host diagnosis is not a device report"
        );
        let host = event.host_metadata().unwrap();
        assert!(host.last_known_scope().is_some());
        assert_eq!(host.host_observed_at().value(), host_time);
    }
    let recovered = analysis.facts()[6].event().gateway_metadata().unwrap();
    assert_eq!(recovered.stream_sequence().value(), 5);
    assert_eq!(recovered.device_timestamp().time().value(), 10_745_104);
    assert_eq!(recovered.host_received_at().value(), 337_930);
    assert_eq!(
        analysis
            .samples()
            .iter()
            .map(|s| s.raw_event().value())
            .collect::<Vec<_>>(),
        vec![2, 3, 4, 8]
    );
    assert_ne!(
        analysis.samples()[0].segment(),
        analysis.samples()[3].segment(),
        "the chart must not draw a continuous motor trajectory through known loss"
    );
    // Omitted finalization is intentional: a useful historical prefix must
    // never claim a latest value merely because the successor decoded.
    assert!(analysis.current_values().is_none());
    assert_eq!(analysis.source_history_exhausted(), None);
}

impl CapturedPrefix {
    fn new(corrupt_last_chunk: bool) -> Self {
        Self::from_fixture("esp-stream-2026-10-08-prefix.hex", 8, corrupt_last_chunk)
    }

    fn from_fixture(name: &str, chunks: usize, corrupt_last_chunk: bool) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "cansim-real-esp-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&directory).unwrap();
        std::fs::create_dir(directory.join("physical_stream_chunks")).unwrap();
        let fixture = std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../hil/fixtures")
                .join(name),
        )
        .unwrap();
        let lines: Vec<_> = fixture
            .lines()
            .filter(|line| !line.starts_with('#') && !line.is_empty())
            .collect();
        assert_eq!(
            lines.len(),
            chunks + 1,
            "one captured header and the specified original chunks"
        );
        for (index, line) in lines.iter().enumerate() {
            assert_eq!(line.len() % 2, 0);
            let mut bytes: Vec<_> = (0..line.len())
                .step_by(2)
                .map(|offset| u8::from_str_radix(&line[offset..offset + 2], 16).unwrap())
                .collect();
            // This is a deliberately damaged offline copy, not a failure
            // observed during the successful hardware run.
            if corrupt_last_chunk && index == chunks {
                *bytes.last_mut().unwrap() ^= 1;
            }
            let destination = if index == 0 {
                directory.join("physical_stream_header.v1")
            } else {
                directory
                    .join("physical_stream_chunks")
                    .join(format!("{index:020}.chunk.v1"))
            };
            std::fs::write(destination, bytes).unwrap();
        }
        Self(directory)
    }
}

#[test]
fn real_startup_faults_remain_visible_after_late_capability_and_status_arrive() {
    // These are persisted facts from the actual receive-only run, not injected
    // wire errors. They reproduce offline analysis, not the serial fault cause.
    let directory = CapturedPrefix::from_fixture("esp-stream-2026-10-09-prefix.hex", 11, false);
    let analysis = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert_eq!(analysis.context().recording_id, RecordingId::new(10901));
    assert_eq!(analysis.facts().len(), 11);
    let diagnostics = analysis.diagnostics();
    assert_eq!(diagnostics.total_concerns, 8);
    assert_eq!(diagnostics.omitted_concerns, 0);
    assert_eq!(diagnostics.counts.capability_reports, 1);
    assert_eq!(diagnostics.counts.classic_data_frames, 2);
    assert_eq!(
        diagnostics.counts.tx_accepted + diagnostics.counts.tx_terminal,
        0
    );
    let observed_at = [
        6_875, 26_911, 126_974, 226_993, 236_959, 327_027, 427_027, 526_933,
    ];
    for (index, concern) in diagnostics.concerns.iter().enumerate() {
        assert_eq!(concern.raw_fact.value(), index as u64 + 1);
        assert_eq!(
            concern.kind,
            PhysicalDiagnosticConcernKind::HostProtocolFault {
                kind: HostProtocolFaultKind::CorruptPacket,
            }
        );
        let event = analysis.facts()[index].event();
        assert!(
            event.gateway_metadata().is_none(),
            "no invented device clock"
        );
        let host = event.host_metadata().unwrap();
        assert_eq!(host.last_known_scope(), None);
        assert_eq!(host.host_observed_at().value(), observed_at[index]);
    }
    assert_eq!(diagnostics.latest_capability.unwrap().raw_fact.value(), 9);
    let capability = analysis.facts()[8].event().gateway_metadata().unwrap();
    assert_eq!(capability.stream_sequence().value(), 885_653);
    assert_eq!(analysis.samples().len(), 2);
    assert_eq!(analysis.samples()[0].raw_event().value(), 10);
    assert_eq!(analysis.samples()[1].raw_event().value(), 11);
    for sample in analysis.samples() {
        assert_eq!(sample.actual_position_ticks(), 0);
        assert_eq!(sample.target_position_ticks(), 0);
    }
    let status = analysis.facts()[9].event().gateway_metadata().unwrap();
    assert_eq!(status.device_timestamp().time().value(), 83_671_451_188);
    assert_eq!(status.host_received_at().value(), 629_992);
    // A later valid report must not hide the startup concerns or turn this
    // deliberately unfinalized historical prefix into live/current evidence.
    assert!(analysis.current_values().is_none());
    assert_eq!(analysis.source_history_exhausted(), None);
}
impl Drop for CapturedPrefix {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn captured_esp_prefix_preserves_raw_evidence_and_repeated_unchanged_position_samples() {
    let directory = CapturedPrefix::new(false);
    let analysis = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert_eq!(analysis.context().recording_id, RecordingId::new(10801));
    assert_eq!(
        analysis.context().source,
        PhysicalHistorySource::LiveEsp32Gateway {
            adapter: AdapterId::new(1),
            channel: PhysicalChannelId::new(0)
        }
    );
    assert_eq!(analysis.facts().len(), 8);
    assert_eq!(
        analysis.samples().len(),
        6,
        "heartbeat must not become a position sample; unchanged status must not disappear"
    );
    assert!(
        analysis.current_values().is_none(),
        "the deliberately extracted prefix has no finalization manifest"
    );
    assert_eq!(analysis.source_history_exhausted(), None);
    let counts = analysis.diagnostics().counts;
    assert_eq!(counts.capability_reports, 1);
    assert_eq!(counts.can_frames, 7);
    assert_eq!(counts.classic_data_frames, 7);
    assert_eq!(counts.can_fd_frames, 0);
    assert_eq!(counts.tx_accepted + counts.tx_terminal, 0);
    assert!(matches!(
        analysis.facts()[0].event(),
        PhysicalGatewayEvent::Capabilities(_)
    ));
    for (index, fact) in analysis.facts().iter().enumerate() {
        assert_eq!(fact.append_sequence().value(), index as u64 + 1);
        assert_eq!(
            fact.event()
                .gateway_metadata()
                .unwrap()
                .stream_sequence()
                .value(),
            index as u64
        );
    }
    assert_eq!(
        analysis
            .samples()
            .iter()
            .map(|sample| sample.raw_event().value())
            .collect::<Vec<_>>(),
        vec![2, 3, 4, 5, 6, 8]
    );
    for sample in analysis.samples() {
        assert_eq!(sample.actual_position_ticks(), 0);
        assert_eq!(sample.target_position_ticks(), 0);
        assert_eq!(sample.segment(), 0);
    }
    // Both clocks and source bytes must survive the container reader and motor
    // projection. A flat chart is not an absence of incoming frames.
    let first = analysis.facts()[1].event().gateway_metadata().unwrap();
    assert_eq!(first.device_timestamp().time().value(), 9_865_696_196);
    assert_eq!(first.host_received_at().value(), 118_080);
    let last = analysis.facts()[7].event().gateway_metadata().unwrap();
    assert_eq!(last.device_timestamp().time().value(), 9_866_196_188);
    assert_eq!(last.host_received_at().value(), 617_880);
    let first_page = analysis.page(None, 3).unwrap();
    let second_page = analysis.page(first_page.next_cursor(), 3).unwrap();
    assert_eq!(second_page.facts()[0].append_sequence().value(), 4);
}

#[test]
fn damaged_copy_of_real_esp_prefix_retains_only_verified_samples_and_never_latest_status() {
    let directory = CapturedPrefix::new(true);
    let analysis = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    assert_eq!(
        analysis.facts().len(),
        7,
        "CRC-damaged eighth chunk cannot become evidence"
    );
    assert_eq!(analysis.samples().len(), 5);
    assert!(analysis.current_values().is_none());
    assert_eq!(analysis.samples().last().unwrap().raw_event().value(), 6);
    assert_eq!(analysis.diagnostics().counts.can_frames, 6);
}
