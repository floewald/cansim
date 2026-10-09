use cansim_core::{AdapterId, RecordingId};
use cansim_physical::recording::{
    PhysicalRecordingConfigError, PhysicalRecordingContext, PhysicalRecordingCoordinator,
    PhysicalRecordingError, PhysicalRecordingFailure, PhysicalRecordingSink,
    PhysicalRecordingSinkResult, PhysicalRecordingState,
};
use cansim_physical::{
    DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayHealthState,
    GatewayStreamSequence, HostDataLoss, HostDataLossReason, HostEventMetadata, HostReceiptTimeUs,
    PhysicalChannelId, PhysicalConfigEpoch, PhysicalDataLossQuantity, PhysicalEventMetadata,
    PhysicalEventScope, PhysicalGatewayEvent, PhysicalGatewayHealth, PhysicalHistoryFact,
    PhysicalHistorySequence, PhysicalHistorySource, PhysicalTimeUs,
};

#[derive(Default)]
struct TestSink {
    facts: Vec<(PhysicalRecordingContext, PhysicalHistoryFact)>,
    append_calls: usize,
    finish_calls: usize,
    finished_count: Option<u64>,
    append_failure: Option<bool>,
    finish_failure: Option<bool>,
}

impl PhysicalRecordingSink for TestSink {
    type Error = &'static str;

    fn append(
        &mut self,
        context: PhysicalRecordingContext,
        fact: &PhysicalHistoryFact,
    ) -> PhysicalRecordingSinkResult<Self::Error> {
        self.append_calls += 1;
        match self.append_failure {
            Some(false) => PhysicalRecordingSinkResult::Rejected("append rejected"),
            Some(true) => {
                // The write might already have happened: retrying duplicates facts.
                self.facts.push((context, fact.clone()));
                PhysicalRecordingSinkResult::Indeterminate("append uncertain")
            }
            None => {
                self.facts.push((context, fact.clone()));
                PhysicalRecordingSinkResult::Accepted
            }
        }
    }

    fn finish(
        &mut self,
        _context: PhysicalRecordingContext,
        fact_count: u64,
    ) -> PhysicalRecordingSinkResult<Self::Error> {
        self.finish_calls += 1;
        self.finished_count = Some(fact_count);
        match self.finish_failure {
            Some(false) => PhysicalRecordingSinkResult::Rejected("finish rejected"),
            Some(true) => PhysicalRecordingSinkResult::Indeterminate("finish uncertain"),
            None => PhysicalRecordingSinkResult::Accepted,
        }
    }
}

fn context() -> PhysicalRecordingContext {
    PhysicalRecordingContext {
        recording_id: RecordingId::new(42),
        source: PhysicalHistorySource::FakeGatewayTest {
            adapter: AdapterId::new(1),
            channel: PhysicalChannelId::new(0),
        },
    }
}

fn fact(sequence: u64, adapter: u64) -> PhysicalHistoryFact {
    // Source gaps are real facts, not failures of the recorder's own writer.
    let scope = PhysicalEventScope::new(
        AdapterId::new(adapter),
        PhysicalChannelId::new(0),
        GatewayBootId::new(8),
        PhysicalConfigEpoch::new(3),
    );
    let loss = HostDataLoss::new(
        HostEventMetadata::new(Some(scope), HostReceiptTimeUs::new(99)),
        PhysicalDataLossQuantity::Exact(2),
        HostDataLossReason::GatewaySequenceGap,
    )
    .unwrap();
    PhysicalHistoryFact::new(
        PhysicalHistorySequence::from_recorded(sequence).unwrap(),
        PhysicalGatewayEvent::HostDataLoss(loss),
    )
}

fn recorder(capacity: usize) -> PhysicalRecordingCoordinator<TestSink> {
    PhysicalRecordingCoordinator::new(context(), capacity, TestSink::default()).unwrap()
}

#[test]
fn zero_capacity_is_refused() {
    assert!(matches!(
        PhysicalRecordingCoordinator::new(context(), 0, TestSink::default()),
        Err(PhysicalRecordingConfigError::ZeroCapacity)
    ));
}

#[test]
fn admission_is_not_writer_acceptance_and_stop_drains_immutable_facts() {
    let mut recorder = recorder(2);
    let facts = [fact(1, 1), fact(2, 1)];
    for fact in &facts {
        recorder.accept(fact).unwrap();
    }
    assert_eq!(recorder.status().admitted_facts, 2);
    assert_eq!(recorder.status().sink_accepted_facts, 0);
    assert_eq!(recorder.status().pending_facts, 2);
    assert_eq!(recorder.sink().append_calls, 0);
    assert_eq!(recorder.finish(), Err(PhysicalRecordingError::InvalidState));
    recorder.stop().unwrap();
    assert_eq!(recorder.status().state, PhysicalRecordingState::Stopping);
    assert_eq!(
        recorder.accept(&fact(3, 1)),
        Err(PhysicalRecordingError::InvalidState)
    );
    assert_eq!(recorder.finish(), Err(PhysicalRecordingError::PendingFacts));
    assert_eq!(recorder.sink().finish_calls, 0);
    assert!(recorder.pump_one().unwrap());
    assert_eq!(recorder.status().pending_facts, 1);
    assert!(recorder.pump_one().unwrap());
    assert!(!recorder.pump_one().unwrap());
    recorder.finish().unwrap();
    assert_eq!(recorder.status().state, PhysicalRecordingState::Complete);
    assert_eq!(recorder.status().sink_accepted_facts, 2);
    assert_eq!(recorder.sink().facts, facts.map(|f| (context(), f)));
    assert_eq!(recorder.sink().finished_count, Some(2));
    assert_eq!(recorder.finish(), Err(PhysicalRecordingError::InvalidState));
    assert_eq!(
        recorder.pump_one(),
        Err(PhysicalRecordingError::InvalidState)
    );
    assert_eq!(recorder.sink().finish_calls, 1);
}

#[test]
fn overflow_latches_first_refusal_and_never_finishes_cleanly() {
    let mut recorder = recorder(1);
    recorder.accept(&fact(1, 1)).unwrap();
    assert_eq!(
        recorder.accept(&fact(2, 1)),
        Err(PhysicalRecordingError::QueueFull)
    );
    assert_eq!(
        recorder.status().state,
        PhysicalRecordingState::Failed(PhysicalRecordingFailure::QueueOverflow)
    );
    assert_eq!(recorder.status().first_refused_sequence.unwrap().value(), 2);
    assert_eq!(
        recorder.accept(&fact(3, 1)),
        Err(PhysicalRecordingError::InvalidState)
    );
    assert!(recorder.pump_one().unwrap());
    assert_eq!(recorder.status().pending_facts, 0);
    assert_eq!(recorder.status().admitted_facts, 1);
    assert_eq!(recorder.stop(), Err(PhysicalRecordingError::InvalidState));
    assert_eq!(recorder.finish(), Err(PhysicalRecordingError::InvalidState));
    assert_eq!(recorder.sink().finish_calls, 0);
}

#[test]
fn queue_capacity_is_reused_without_changing_append_order() {
    let mut recorder = recorder(1);
    for sequence in 1..=20 {
        recorder.accept(&fact(sequence, 1)).unwrap();
        assert_eq!(recorder.status().pending_facts, 1);
        recorder.pump_one().unwrap();
    }
    recorder.stop().unwrap();
    recorder.finish().unwrap();
    assert_eq!(recorder.status().sink_accepted_facts, 20);
    assert_eq!(recorder.sink().facts.len(), 20);
}

#[test]
fn invalid_host_source_and_noncontiguous_sequences_do_not_mutate_admission() {
    let mut recorder = recorder(1);
    let before = recorder.status();
    assert_eq!(
        recorder.accept(&fact(1, 2)),
        Err(PhysicalRecordingError::ForeignSource)
    );
    assert_eq!(recorder.status(), before);
    for sequence in [2, 10] {
        assert!(matches!(
            recorder.accept(&fact(sequence, 1)),
            Err(PhysicalRecordingError::NonContiguousSequence { .. })
        ));
        assert_eq!(recorder.status(), before);
    }
    recorder.accept(&fact(1, 1)).unwrap();
    let before = recorder.status();
    assert!(matches!(
        recorder.accept(&fact(1, 1)),
        Err(PhysicalRecordingError::NonContiguousSequence { .. })
    ));
    assert_eq!(recorder.status(), before);
}

#[test]
fn append_failures_latch_and_never_retry_uncertain_writes() {
    for indeterminate in [false, true] {
        let sink = TestSink {
            append_failure: Some(indeterminate),
            ..TestSink::default()
        };
        let mut recorder = PhysicalRecordingCoordinator::new(context(), 1, sink).unwrap();
        recorder.accept(&fact(1, 1)).unwrap();
        let expected = if indeterminate {
            PhysicalRecordingError::WriterIndeterminate("append uncertain")
        } else {
            PhysicalRecordingError::WriterRejected("append rejected")
        };
        assert_eq!(recorder.pump_one(), Err(expected));
        assert_eq!(recorder.status().sink_accepted_facts, 0);
        assert_eq!(recorder.status().pending_facts, 1);
        assert_eq!(
            recorder.pump_one(),
            Err(PhysicalRecordingError::InvalidState)
        );
        assert_eq!(recorder.finish(), Err(PhysicalRecordingError::InvalidState));
        assert_eq!(recorder.sink().append_calls, 1);
        assert_eq!(recorder.sink().finish_calls, 0);
        assert_eq!(recorder.sink().facts.len(), usize::from(indeterminate));
        assert_eq!(
            recorder.status().state,
            PhysicalRecordingState::Failed(if indeterminate {
                PhysicalRecordingFailure::AppendIndeterminate
            } else {
                PhysicalRecordingFailure::AppendRejected
            })
        );
    }
}

#[test]
fn finalization_failure_is_not_completion_and_is_not_retried() {
    for indeterminate in [false, true] {
        let sink = TestSink {
            finish_failure: Some(indeterminate),
            ..TestSink::default()
        };
        let mut recorder = PhysicalRecordingCoordinator::new(context(), 1, sink).unwrap();
        recorder.stop().unwrap();
        assert!(recorder.finish().is_err());
        assert_eq!(
            recorder.status().state,
            PhysicalRecordingState::Failed(if indeterminate {
                PhysicalRecordingFailure::FinishIndeterminate
            } else {
                PhysicalRecordingFailure::FinishRejected
            })
        );
        assert_eq!(recorder.finish(), Err(PhysicalRecordingError::InvalidState));
        assert_eq!(recorder.sink().finish_calls, 1);
    }
}

#[test]
fn an_empty_capture_can_finish_but_does_not_prove_bus_communication() {
    let mut recorder = recorder(1);
    recorder.stop().unwrap();
    recorder.finish().unwrap();
    assert_eq!(recorder.status().state, PhysicalRecordingState::Complete);
    assert_eq!(recorder.sink().finished_count, Some(0));
    assert_eq!(recorder.sink().append_calls, 0);
}

#[test]
fn gateway_scope_checks_channel_and_retains_boot_configuration_and_clocks() {
    let gateway_fact = |adapter, channel, boot, config| {
        let metadata = PhysicalEventMetadata::new(
            AdapterId::new(adapter),
            PhysicalChannelId::new(channel),
            GatewayBootId::new(boot),
            PhysicalConfigEpoch::new(config),
            GatewayStreamSequence::new(246),
            DeviceTimestamp::new(
                PhysicalTimeUs::new(454290516),
                DeviceTimestampProvenance::SoftwareReceive,
            ),
            HostReceiptTimeUs::new(20423100),
        );
        PhysicalHistoryFact::new(
            PhysicalHistorySequence::from_recorded(1).unwrap(),
            PhysicalGatewayEvent::Health(PhysicalGatewayHealth::new(
                metadata,
                GatewayHealthState::Degraded,
            )),
        )
    };
    let mut recorder = recorder(1);
    let before = recorder.status();
    for wrong in [gateway_fact(2, 0, 9, 7), gateway_fact(1, 1, 9, 7)] {
        assert_eq!(
            recorder.accept(&wrong),
            Err(PhysicalRecordingError::ForeignSource)
        );
        assert_eq!(recorder.status(), before);
    }
    let accepted = gateway_fact(1, 0, 9, 7);
    recorder.accept(&accepted).unwrap();
    recorder.pump_one().unwrap();
    assert_eq!(recorder.sink().facts, vec![(context(), accepted)]);
}

#[test]
fn writer_failure_during_overflow_drain_keeps_refusal_and_disables_replay() {
    let sink = TestSink {
        append_failure: Some(true),
        ..TestSink::default()
    };
    let mut recorder = PhysicalRecordingCoordinator::new(context(), 1, sink).unwrap();
    recorder.accept(&fact(1, 1)).unwrap();
    assert_eq!(
        recorder.accept(&fact(2, 1)),
        Err(PhysicalRecordingError::QueueFull)
    );
    assert_eq!(
        recorder.pump_one(),
        Err(PhysicalRecordingError::WriterIndeterminate(
            "append uncertain"
        ))
    );
    assert_eq!(recorder.status().first_refused_sequence.unwrap().value(), 2);
    assert_eq!(
        recorder.status().state,
        PhysicalRecordingState::Failed(PhysicalRecordingFailure::AppendIndeterminate)
    );
    assert_eq!(
        recorder.pump_one(),
        Err(PhysicalRecordingError::InvalidState)
    );
    assert_eq!(recorder.finish(), Err(PhysicalRecordingError::InvalidState));
    assert_eq!(recorder.sink().append_calls, 1);
    assert_eq!(recorder.sink().finish_calls, 0);
}
