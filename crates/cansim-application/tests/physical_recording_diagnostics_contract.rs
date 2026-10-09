use cansim_application::{
    MAX_PHYSICAL_DIAGNOSTIC_CONCERNS, PhysicalDiagnosticConcernKind, PhysicalRecordingAnalysis,
    PhysicalSessionInspection, PhysicalStreamCapture, PhysicalStreamRecordingAnalysis,
    save_physical_history_snapshot,
};
use cansim_core::{
    AdapterId, CanCapturePoint, CanFdFlags, CanFrame, CanIdentifier, CanTxId, ClassicDlc,
    ErrorStateIndicator, RecordingId,
};
use cansim_physical::recording::PhysicalRecordingContext;
use cansim_physical::{
    CanControllerState, DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId,
    GatewayHealthState, GatewayStreamSequence, HostDataLoss, HostDataLossReason, HostEventMetadata,
    HostGatewayDisconnected, HostProtocolFault, HostProtocolFaultKind, HostReceiptTimeUs,
    HostTxTerminalResultUnknown, PhysicalAdapterCapabilities, PhysicalCanFrameObserved,
    PhysicalChannelId, PhysicalConfigEpoch, PhysicalControllerStateChanged,
    PhysicalDataLossQuantity, PhysicalEventMetadata, PhysicalGatewayEvent, PhysicalGatewayHealth,
    PhysicalHistorySource, PhysicalTimeUs, PhysicalTxAccepted, PhysicalTxTerminalOutcome,
    PhysicalTxTerminalResult,
};

struct Directory(std::path::PathBuf);
impl Directory {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Self(std::env::temp_dir().join(format!(
            "cansim-diagnostics-{}-{nonce}-{}",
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
fn source() -> PhysicalHistorySource {
    PhysicalHistorySource::FakeGatewayTest {
        adapter: AdapterId::new(1),
        channel: PhysicalChannelId::new(0),
    }
}
fn metadata(boot: u64, config: u64, sequence: u64) -> PhysicalEventMetadata {
    PhysicalEventMetadata::new(
        AdapterId::new(1),
        PhysicalChannelId::new(0),
        GatewayBootId::new(boot),
        PhysicalConfigEpoch::new(config),
        GatewayStreamSequence::new(sequence),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(sequence * 100),
            DeviceTimestampProvenance::SoftwareReceive,
        ),
        HostReceiptTimeUs::new(sequence * 10),
    )
}
fn capability(boot: u64, config: u64, sequence: u64) -> PhysicalGatewayEvent {
    PhysicalGatewayEvent::Capabilities(
        PhysicalAdapterCapabilities::new(metadata(boot, config, sequence), 500_000, true, true)
            .unwrap(),
    )
}
fn host() -> HostEventMetadata {
    HostEventMetadata::new(Some(metadata(7, 3, 1).scope()), HostReceiptTimeUs::new(100))
}
fn frame(form: u8, boot: u64, config: u64, sequence: u64) -> PhysicalGatewayEvent {
    let id = CanIdentifier::extended(0x101).unwrap();
    let frame = match form {
        0 => CanFrame::classic_data(id, &[1]).unwrap(),
        1 => CanFrame::classic_remote(id, ClassicDlc::new(8).unwrap()),
        _ => CanFrame::fd_data(
            id,
            &[0xa5; 64],
            CanFdFlags::new(true, ErrorStateIndicator::ErrorPassive),
        )
        .unwrap(),
    };
    PhysicalGatewayEvent::CanFrameObserved(
        PhysicalCanFrameObserved::new(
            metadata(boot, config, sequence),
            CanCapturePoint::AdapterBusCapture,
            frame,
        )
        .unwrap(),
    )
}
fn recorded(events: &[PhysicalGatewayEvent], finalized: bool) -> Directory {
    let directory = Directory::new();
    let mut capture = PhysicalStreamCapture::create(
        &directory.0,
        PhysicalRecordingContext {
            recording_id: RecordingId::new(19),
            source: source(),
        },
    )
    .unwrap();
    for event in events {
        capture.record(event.clone()).unwrap();
    }
    if finalized {
        capture.finish().unwrap();
    }
    directory
}

#[test]
fn counts_use_all_retained_facts_and_loss_keeps_its_actual_unit_and_raw_reference() {
    let events = [
        capability(7, 3, 1),
        frame(0, 7, 3, 2),
        frame(1, 7, 3, 3),
        frame(2, 7, 3, 4),
        PhysicalGatewayEvent::HostDataLoss(
            HostDataLoss::new(
                host(),
                PhysicalDataLossQuantity::Exact(2),
                HostDataLossReason::GatewaySequenceGap,
            )
            .unwrap(),
        ),
        PhysicalGatewayEvent::HostDataLoss(
            HostDataLoss::new(
                host(),
                PhysicalDataLossQuantity::Unknown,
                HostDataLossReason::HostBackpressure,
            )
            .unwrap(),
        ),
    ];
    let directory = recorded(&events, true);
    let analysis = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    let summary = analysis.diagnostics();
    assert_eq!(summary.recording_id.value(), 19);
    assert_eq!(summary.source, source());
    assert_eq!(summary.source_history_exhausted, None);
    assert_eq!(summary.counts.facts, 6);
    assert_eq!(summary.counts.can_frames, 3);
    assert_eq!(
        (
            summary.counts.classic_data_frames,
            summary.counts.classic_remote_frames,
            summary.counts.can_fd_frames
        ),
        (1, 1, 1)
    );
    assert_eq!(summary.counts.capability_reports, 1);
    assert_eq!(summary.concerns[0].raw_fact.value(), 5);
    assert_eq!(
        summary.concerns[0].kind,
        PhysicalDiagnosticConcernKind::HostDataLoss {
            quantity: PhysicalDataLossQuantity::Exact(2),
            reason: HostDataLossReason::GatewaySequenceGap
        }
    );
    assert!(matches!(
        summary.concerns[1].kind,
        PhysicalDiagnosticConcernKind::HostDataLoss {
            quantity: PhysicalDataLossQuantity::Unknown,
            ..
        }
    ));
    assert!(summary.tail_capability.is_none());
    assert_eq!(summary.latest_capability.unwrap().raw_fact.value(), 1);
    assert_eq!(analysis.page(None, 1).unwrap().facts().len(), 1);
    assert_eq!(
        analysis.diagnostics(),
        summary,
        "paging cannot consume or change summary evidence"
    );
}

#[test]
fn concerns_are_bounded_but_late_invalidators_and_raw_history_are_not_hidden() {
    let mut events = vec![capability(7, 3, 1)];
    for _ in 0..40 {
        events.push(PhysicalGatewayEvent::HostProtocolFault(
            HostProtocolFault::new(host(), HostProtocolFaultKind::CorruptPacket),
        ));
    }
    events.push(capability(7, 3, 2));
    events.push(PhysicalGatewayEvent::HostGatewayDisconnected(
        HostGatewayDisconnected::new(host()),
    ));
    let directory = recorded(&events, true);
    let analysis = PhysicalStreamRecordingAnalysis::open(&directory.0).unwrap();
    let summary = analysis.diagnostics();
    assert_eq!(summary.concerns.len(), MAX_PHYSICAL_DIAGNOSTIC_CONCERNS);
    assert_eq!(summary.total_concerns, 41);
    assert_eq!(
        summary.omitted_concerns,
        41 - MAX_PHYSICAL_DIAGNOSTIC_CONCERNS
    );
    assert_eq!(summary.concerns[0].raw_fact.value(), 2);
    assert_eq!(summary.latest_capability.unwrap().raw_fact.value(), 42);
    assert!(
        summary.tail_capability.is_none(),
        "late disconnect must invalidate despite presentation cap"
    );
    assert!(matches!(
        analysis.facts()[42].event(),
        PhysicalGatewayEvent::HostGatewayDisconnected(_)
    ));
}

#[test]
fn scope_changes_require_refreshed_capabilities_and_unclean_tail_cannot_match() {
    for (boot, config) in [(8, 3), (7, 4)] {
        let events = [capability(7, 3, 1), frame(0, boot, config, 2)];
        let directory = recorded(&events, true);
        let summary = PhysicalStreamRecordingAnalysis::open(&directory.0)
            .unwrap()
            .diagnostics();
        assert!(summary.tail_capability.is_none());
        assert!(matches!(
            summary.concerns[0].kind,
            PhysicalDiagnosticConcernKind::ScopeChanged { .. }
        ));
        assert_eq!(summary.concerns[0].raw_fact.value(), 2);
    }
    let events = [capability(7, 3, 1), frame(0, 8, 3, 2), capability(8, 3, 3)];
    let clean = recorded(&events, true);
    let summary = PhysicalStreamRecordingAnalysis::open(&clean.0)
        .unwrap()
        .diagnostics();
    assert_eq!(summary.tail_capability.unwrap().raw_fact.value(), 3);
    let unclean = recorded(&events, false);
    let summary = PhysicalStreamRecordingAnalysis::open(&unclean.0)
        .unwrap()
        .diagnostics();
    assert_eq!(summary.latest_capability.unwrap().raw_fact.value(), 3);
    assert!(summary.tail_capability.is_none());
}

#[test]
fn empty_artifacts_and_snapshot_exhaustion_do_not_invent_readiness_or_build_identity() {
    let directory = recorded(&[], true);
    let summary = PhysicalStreamRecordingAnalysis::open(&directory.0)
        .unwrap()
        .diagnostics();
    assert_eq!(summary.counts.facts, 0);
    assert!(summary.latest_capability.is_none());
    assert!(summary.tail_capability.is_none());
    assert_eq!(summary.firmware_build_identity(), None);
    assert!(!summary.authority_audit_available());

    let directory = Directory::new();
    let mut inspection =
        PhysicalSessionInspection::fake_gateway(AdapterId::new(1), PhysicalChannelId::new(0), 1)
            .unwrap();
    inspection.ingest(capability(7, 3, 1)).unwrap();
    assert!(inspection.ingest(frame(0, 7, 3, 2)).is_err());
    save_physical_history_snapshot(&inspection, &directory.0, RecordingId::new(20)).unwrap();
    let summary = PhysicalRecordingAnalysis::open(&directory.0)
        .unwrap()
        .diagnostics();
    assert_eq!(summary.source_history_exhausted, Some(true));
    assert!(summary.latest_capability.is_some());
    assert!(summary.tail_capability.is_none());
}

#[test]
fn controller_health_and_unknown_tx_are_concerns_not_ecu_success() {
    let m = metadata(7, 3, 2);
    let events = [
        capability(7, 3, 1),
        PhysicalGatewayEvent::TxAccepted(PhysicalTxAccepted::new(m, CanTxId::new(9))),
        PhysicalGatewayEvent::TxTerminalResult(PhysicalTxTerminalResult::new(
            m,
            CanTxId::new(9),
            PhysicalTxTerminalOutcome::ControllerReportedSuccess,
        )),
        PhysicalGatewayEvent::ControllerStateChanged(PhysicalControllerStateChanged::new(
            m,
            CanControllerState::BusOff,
        )),
        PhysicalGatewayEvent::Health(PhysicalGatewayHealth::new(m, GatewayHealthState::Faulted)),
        PhysicalGatewayEvent::HostTxTerminalResultUnknown(HostTxTerminalResultUnknown::new(
            host(),
            CanTxId::new(10),
        )),
    ];
    let directory = recorded(&events, true);
    let summary = PhysicalStreamRecordingAnalysis::open(&directory.0)
        .unwrap()
        .diagnostics();
    assert_eq!(
        (summary.counts.tx_accepted, summary.counts.tx_terminal),
        (1, 1)
    );
    assert_eq!(summary.counts.can_frames, 0);
    assert_eq!(summary.total_concerns, 3);
    assert!(matches!(
        summary.concerns[0].kind,
        PhysicalDiagnosticConcernKind::ControllerState {
            state: CanControllerState::BusOff
        }
    ));
    assert!(matches!(
        summary.concerns[1].kind,
        PhysicalDiagnosticConcernKind::GatewayHealth {
            state: GatewayHealthState::Faulted
        }
    ));
    assert!(
        matches!(summary.concerns[2].kind, PhysicalDiagnosticConcernKind::UnknownTx { tx_id } if tx_id == CanTxId::new(10))
    );
    assert!(summary.tail_capability.is_none());
}

#[test]
fn host_known_scope_transition_is_not_hidden_by_an_earlier_gateway_capability() {
    let changed =
        HostEventMetadata::new(Some(metadata(8, 4, 2).scope()), HostReceiptTimeUs::new(100));
    let directory = recorded(
        &[
            capability(7, 3, 1),
            PhysicalGatewayEvent::HostGatewayDisconnected(HostGatewayDisconnected::new(changed)),
        ],
        true,
    );
    let summary = PhysicalStreamRecordingAnalysis::open(&directory.0)
        .unwrap()
        .diagnostics();
    assert_eq!(summary.total_concerns, 2);
    assert!(
        matches!(summary.concerns[0].kind, PhysicalDiagnosticConcernKind::ScopeChanged { previous, observed }
        if previous == metadata(7, 3, 1).scope() && observed == metadata(8, 4, 2).scope())
    );
    assert!(summary.tail_capability.is_none());
    assert_eq!(
        summary.latest_capability.unwrap().report.metadata().scope(),
        metadata(7, 3, 1).scope()
    );
}
