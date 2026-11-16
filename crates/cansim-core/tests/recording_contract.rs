use cansim_core::{
    CanEndpointId, CanFdFlags, CanFrame, CanIdentifier, CanJournalEntry, CanJournalFactSink,
    CanJournalFactSinkAppend, CanJournalFactTap, CanJournalFactTapError,
    CanJournalFactTapStartError, CanJournalPayload, CanTxRejectReason, ErrorStateIndicator,
    RecordingId, RecordingWriteFailure, VirtualActorId, VirtualCanSession,
    VirtualRecordingCapacity, VirtualRecordingCoordinator, VirtualRecordingCoordinatorError,
    VirtualRecordingHealth, VirtualTransmitResult,
};

const ENDPOINT: CanEndpointId = CanEndpointId::new(91);
const SENDER: VirtualActorId = VirtualActorId::new(92);
const RECEIVER: VirtualActorId = VirtualActorId::new(93);

#[test]
fn recording_tap_receives_every_typed_fact_once_in_canonical_order() {
    let mut session = ready_session();
    let mut tap = CanJournalFactTap::for_new_virtual_session(session.journal()).unwrap();
    session
        .transmit(ENDPOINT, SENDER, classic_frame())
        .expect("the virtual transmission must succeed");
    let journal_before = session.journal().entries().to_vec();
    let time_before = session.now();
    let mailbox_before = session
        .received_by(ENDPOINT, RECEIVER)
        .expect("the receiver must exist")
        .to_vec();

    let mut sink = CollectingSink::default();

    assert_eq!(tap.pump_into(session.journal(), &mut sink).unwrap(), 4);
    assert_eq!(sink.entries, journal_before);
    assert_eq!(tap.pump_into(session.journal(), &mut sink).unwrap(), 0);
    assert_eq!(session.now(), time_before);
    assert_eq!(session.journal().entries(), journal_before.as_slice());
    assert_eq!(
        session
            .received_by(ENDPOINT, RECEIVER)
            .expect("the receiver must exist"),
        mailbox_before.as_slice()
    );
}

#[test]
fn recording_tap_does_not_advance_past_a_failed_writer_append() {
    let mut session = ready_session();
    let mut tap = CanJournalFactTap::for_new_virtual_session(session.journal()).unwrap();
    session
        .transmit(ENDPOINT, SENDER, classic_frame())
        .expect("the virtual transmission must succeed");
    let expected = session.journal().entries().to_vec();
    let mut sink = CollectingSink {
        fail_once_on_call: Some(2),
        ..CollectingSink::default()
    };

    assert_eq!(
        tap.pump_into(session.journal(), &mut sink),
        Err(CanJournalFactTapError::Rejected(
            TestSinkError::InjectedFailure
        ))
    );
    assert_eq!(sink.entries, expected[..1]);

    assert_eq!(tap.pump_into(session.journal(), &mut sink).unwrap(), 3);
    assert_eq!(sink.entries, expected);
}

#[test]
fn recording_tap_rejects_a_different_journal_and_mid_session_start() {
    let first_session = ready_session();
    let second_session = ready_session();
    let mut tap = CanJournalFactTap::for_new_virtual_session(first_session.journal()).unwrap();
    let mut sink = CollectingSink::default();

    assert_eq!(
        tap.pump_into(second_session.journal(), &mut sink),
        Err(CanJournalFactTapError::<TestSinkError>::SourceChanged)
    );

    let mut already_running = ready_session();
    already_running
        .transmit(ENDPOINT, SENDER, classic_frame())
        .expect("the virtual transmission must succeed");
    assert!(matches!(
        CanJournalFactTap::for_new_virtual_session(already_running.journal()),
        Err(CanJournalFactTapStartError::JournalAlreadyContainsFacts)
    ));
}

#[test]
fn recording_tap_stops_after_a_writer_reports_an_indeterminate_append() {
    let mut session = ready_session();
    let mut tap = CanJournalFactTap::for_new_virtual_session(session.journal()).unwrap();
    session
        .transmit(ENDPOINT, SENDER, classic_frame())
        .expect("the virtual transmission must succeed");
    let mut sink = CollectingSink {
        indeterminate_once_on_call: Some(1),
        ..CollectingSink::default()
    };

    assert_eq!(
        tap.pump_into(session.journal(), &mut sink),
        Err(CanJournalFactTapError::Indeterminate(
            TestSinkError::InjectedFailure
        ))
    );
    assert_eq!(sink.entries.len(), 1);
    assert_eq!(
        tap.pump_into(session.journal(), &mut sink),
        Err(CanJournalFactTapError::<TestSinkError>::IndeterminatePreviousAppend)
    );
    assert_eq!(sink.entries.len(), 1);
}

#[test]
fn virtual_recorder_pre_admission_leaves_the_source_unchanged_then_resumes_after_drain() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::for_new_virtual_session(
        session.journal(),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    )
    .unwrap();

    let first = recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .expect("one four-fact Classic transmission must fit exactly");
    assert_eq!(first.tx_id().value(), 1);
    let journal_before_rejection = session.journal().entries().to_vec();
    let time_before_rejection = session.now();
    let mailbox_before_rejection = session.received_by(ENDPOINT, RECEIVER).unwrap().to_vec();

    assert_eq!(
        recorder.transmit(&mut session, ENDPOINT, SENDER, classic_frame()),
        Err(VirtualRecordingCoordinatorError::Backpressured {
            required_events: 4,
            available_events: 0,
            required_bytes: 260,
            available_bytes: 0,
        })
    );
    assert_eq!(recorder.health(), VirtualRecordingHealth::Backpressured);
    assert_eq!(session.now(), time_before_rejection);
    assert_eq!(
        session.journal().entries(),
        journal_before_rejection.as_slice()
    );
    assert_eq!(
        session.received_by(ENDPOINT, RECEIVER).unwrap(),
        mailbox_before_rejection
    );

    let mut sink = CollectingSink::default();
    assert_eq!(recorder.drain_into(&mut sink).unwrap(), 4);
    assert_eq!(recorder.health(), VirtualRecordingHealth::Healthy);

    let second = recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .expect("draining must make capacity available again");
    assert_eq!(second.tx_id().value(), 2);
    assert_eq!(recorder.drain_into(&mut sink).unwrap(), 4);
    assert_eq!(recorder.queued_event_count(), 0);
    assert_eq!(recorder.queued_byte_count(), 0);

    let unknown_endpoint = CanEndpointId::new(94);
    let unknown_result = recorder
        .transmit(&mut session, unknown_endpoint, SENDER, classic_frame())
        .unwrap();
    assert!(matches!(
        unknown_result,
        VirtualTransmitResult::Rejected {
            reason: CanTxRejectReason::UnknownEndpoint,
            ..
        }
    ));
    assert_eq!(recorder.queued_event_count(), 2);
    assert_eq!(recorder.queued_byte_count(), 130);
    assert_eq!(recorder.drain_into(&mut sink).unwrap(), 2);
    assert_eq!(recorder.queued_event_count(), 0);
    assert_eq!(recorder.queued_byte_count(), 0);
    assert_eq!(sink.entries, session.journal().entries());
}

#[test]
fn virtual_recorder_uses_exact_fd_and_unknown_endpoint_preflight_footprints() {
    let mut exact_session = ready_session();
    let mut exact_recorder = VirtualRecordingCoordinator::for_new_virtual_session(
        exact_session.journal(),
        VirtualRecordingCapacity::new(4, 384).unwrap(),
    )
    .unwrap();
    exact_recorder
        .transmit(&mut exact_session, ENDPOINT, SENDER, fd_64_byte_frame())
        .expect("four facts with two 64-byte payload copies must fit exactly");
    assert_eq!(exact_recorder.queued_event_count(), 4);
    assert_eq!(exact_recorder.queued_byte_count(), 384);

    let mut one_byte_short_session = ready_session();
    let mut one_byte_short_recorder = VirtualRecordingCoordinator::for_new_virtual_session(
        one_byte_short_session.journal(),
        VirtualRecordingCapacity::new(4, 383).unwrap(),
    )
    .unwrap();
    let time_before = one_byte_short_session.now();
    assert_eq!(
        one_byte_short_recorder.transmit(
            &mut one_byte_short_session,
            ENDPOINT,
            SENDER,
            fd_64_byte_frame()
        ),
        Err(VirtualRecordingCoordinatorError::Backpressured {
            required_events: 4,
            available_events: 4,
            required_bytes: 384,
            available_bytes: 383,
        })
    );
    assert_eq!(one_byte_short_session.now(), time_before);
    assert!(one_byte_short_session.journal().entries().is_empty());

    let mut rejected_session = ready_session();
    let mut rejected_recorder = VirtualRecordingCoordinator::for_new_virtual_session(
        rejected_session.journal(),
        VirtualRecordingCapacity::new(2, 130).unwrap(),
    )
    .unwrap();
    let result = rejected_recorder
        .transmit(
            &mut rejected_session,
            CanEndpointId::new(94),
            SENDER,
            classic_frame(),
        )
        .unwrap();
    assert!(matches!(
        result,
        VirtualTransmitResult::Rejected {
            reason: CanTxRejectReason::UnknownEndpoint,
            ..
        }
    ));
    assert_eq!(rejected_recorder.queued_event_count(), 2);
    assert_eq!(rejected_recorder.queued_byte_count(), 130);
    let mut sink = CollectingSink::default();
    assert_eq!(rejected_recorder.drain_into(&mut sink).unwrap(), 2);
    assert_eq!(rejected_recorder.queued_event_count(), 0);
    assert_eq!(rejected_recorder.queued_byte_count(), 0);
}

#[test]
fn virtual_recorder_enforces_byte_capacity_before_the_source_changes() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::for_new_virtual_session(
        session.journal(),
        VirtualRecordingCapacity::new(8, 259).unwrap(),
    )
    .unwrap();
    let journal_before = session.journal().entries().to_vec();
    let time_before = session.now();

    assert_eq!(
        recorder.transmit(&mut session, ENDPOINT, SENDER, classic_frame()),
        Err(VirtualRecordingCoordinatorError::Backpressured {
            required_events: 4,
            available_events: 8,
            required_bytes: 260,
            available_bytes: 259,
        })
    );
    assert_eq!(session.now(), time_before);
    assert_eq!(session.journal().entries(), journal_before.as_slice());
    assert_eq!(recorder.queued_event_count(), 0);
    assert_eq!(recorder.queued_byte_count(), 0);
}

#[test]
fn virtual_recorder_distinguishes_retryable_and_indeterminate_sink_outcomes() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::for_new_virtual_session(
        session.journal(),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    )
    .unwrap();
    recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .unwrap();

    let mut retryable_sink = CollectingSink {
        fail_once_on_call: Some(1),
        ..CollectingSink::default()
    };
    assert_eq!(
        recorder.drain_into(&mut retryable_sink),
        Err(VirtualRecordingCoordinatorError::SinkRejected(
            TestSinkError::InjectedFailure
        ))
    );
    assert_eq!(recorder.health(), VirtualRecordingHealth::SinkRejected);
    assert_eq!(recorder.drain_into(&mut retryable_sink).unwrap(), 4);
    assert_eq!(recorder.health(), VirtualRecordingHealth::Healthy);

    let indeterminate_recorder = VirtualRecordingCoordinator::for_new_virtual_session(
        session.journal(),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    );
    assert!(matches!(
        indeterminate_recorder,
        Err(CanJournalFactTapStartError::JournalAlreadyContainsFacts)
    ));

    let mut other_session = ready_session();
    let mut indeterminate_recorder = VirtualRecordingCoordinator::for_new_virtual_session(
        other_session.journal(),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    )
    .unwrap();
    indeterminate_recorder
        .transmit(&mut other_session, ENDPOINT, SENDER, classic_frame())
        .unwrap();
    let mut indeterminate_sink = CollectingSink {
        indeterminate_once_on_call: Some(1),
        ..CollectingSink::default()
    };
    assert_eq!(
        indeterminate_recorder.drain_into(&mut indeterminate_sink),
        Err(VirtualRecordingCoordinatorError::SinkIndeterminate(
            TestSinkError::InjectedFailure
        ))
    );
    assert_eq!(
        indeterminate_recorder.health(),
        VirtualRecordingHealth::Indeterminate
    );
    assert_eq!(
        indeterminate_recorder.drain_into(&mut indeterminate_sink),
        Err(VirtualRecordingCoordinatorError::<TestSinkError>::IndeterminatePreviousAppend)
    );
}

#[test]
fn virtual_recorder_records_its_identity_and_ordered_backpressure_transitions() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(101),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    )
    .unwrap();
    assert!(matches!(
        session.journal().entries().first().map(CanJournalEntry::payload),
        Some(CanJournalPayload::RecordingStarted(started)) if started.recording_id() == RecordingId::new(101)
    ));
    assert_eq!(recorder.status().pending_fact_count(), 1);

    let mut sink = CollectingSink::default();
    assert_eq!(
        recorder
            .drain_into_recording(&mut session, &mut sink)
            .unwrap(),
        1
    );
    recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .unwrap();
    assert_eq!(recorder.status().pending_fact_count(), 4);
    assert!(matches!(
        recorder.transmit(&mut session, ENDPOINT, SENDER, classic_frame()),
        Err(VirtualRecordingCoordinatorError::Backpressured { .. })
    ));
    assert_eq!(recorder.health(), VirtualRecordingHealth::Backpressured);
    assert!(matches!(
        session.journal().entries().last().map(CanJournalEntry::payload),
        Some(CanJournalPayload::RecordingBackpressureChanged(change)) if change.is_backpressured()
    ));

    assert_eq!(
        recorder
            .drain_into_recording(&mut session, &mut sink)
            .unwrap(),
        5
    );
    recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .unwrap();
    assert_eq!(recorder.health(), VirtualRecordingHealth::Healthy);
    assert!(matches!(
        &session.journal().entries()[6].payload(),
        CanJournalPayload::RecordingBackpressureChanged(change) if !change.is_backpressured()
    ));
    assert_eq!(
        recorder
            .drain_into_recording(&mut session, &mut sink)
            .unwrap(),
        5
    );
    assert_eq!(sink.entries, session.journal().entries());
}

#[test]
fn virtual_recorder_preserves_a_retryable_write_failure_as_ordered_degraded_evidence() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(102),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    )
    .unwrap();
    let mut sink = CollectingSink::default();
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .unwrap();

    sink.fail_once_on_call = Some(sink.calls + 1);
    assert_eq!(
        recorder.drain_into_recording(&mut session, &mut sink),
        Err(VirtualRecordingCoordinatorError::SinkRejected(
            TestSinkError::InjectedFailure
        ))
    );
    assert_eq!(recorder.health(), VirtualRecordingHealth::Degraded);
    assert!(matches!(
        session.journal().entries().last().map(CanJournalEntry::payload),
        Some(CanJournalPayload::RecordingWriteFailed(failed))
            if failed.failure() == RecordingWriteFailure::SinkRejected
    ));

    assert_eq!(
        recorder
            .drain_into_recording(&mut session, &mut sink)
            .unwrap(),
        5
    );
    assert_eq!(sink.entries, session.journal().entries());
}

#[test]
fn virtual_recorder_fails_unfinalized_after_an_indeterminate_writer_outcome() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(103),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    )
    .unwrap();
    let mut sink = CollectingSink::default();
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .unwrap();
    sink.indeterminate_once_on_call = Some(sink.calls + 1);

    assert_eq!(
        recorder.drain_into_recording(&mut session, &mut sink),
        Err(VirtualRecordingCoordinatorError::SinkIndeterminate(
            TestSinkError::InjectedFailure
        ))
    );
    assert_eq!(recorder.health(), VirtualRecordingHealth::Failed);
    assert!(matches!(
        session.journal().entries().last().map(CanJournalEntry::payload),
        Some(CanJournalPayload::RecordingWriteFailed(failed))
            if failed.failure() == RecordingWriteFailure::SinkIndeterminate
    ));
    assert_eq!(
        recorder.drain_into_recording(&mut session, &mut sink),
        Err(VirtualRecordingCoordinatorError::<TestSinkError>::RecordingUnfinalized)
    );
}

#[test]
fn virtual_recorder_reports_only_confirmed_canonical_persistence_gaps() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(104),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    )
    .unwrap();
    let mut sink = CollectingSink::default();
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .unwrap();
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    let first_transport_sequence = session.journal().entries()[1].sequence();
    let last_transport_sequence = session.journal().entries()[4].sequence();

    recorder
        .report_confirmed_persistence_gap(
            &mut session,
            first_transport_sequence,
            last_transport_sequence,
        )
        .unwrap();
    assert_eq!(recorder.health(), VirtualRecordingHealth::Degraded);
    assert!(matches!(
        session.journal().entries().last().map(CanJournalEntry::payload),
        Some(CanJournalPayload::RecordingPersistenceGap(gap))
            if gap.first_missing() == first_transport_sequence && gap.last_missing() == last_transport_sequence
    ));
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    assert_eq!(sink.entries, session.journal().entries());

    assert!(matches!(
        recorder.report_confirmed_persistence_gap(
            &mut session,
            last_transport_sequence,
            first_transport_sequence,
        ),
        Err(VirtualRecordingCoordinatorError::InvalidPersistenceGapRange { .. })
    ));
}

#[test]
fn virtual_recorder_becomes_unclean_when_its_protected_start_fact_cannot_be_retained() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(105),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    )
    .unwrap();
    assert_eq!(
        recorder.transmit(&mut session, ENDPOINT, SENDER, classic_frame()),
        Err(VirtualRecordingCoordinatorError::RecordingStartPending)
    );
    assert_eq!(session.journal().entries().len(), 1);
    let mut rejecting_sink = CollectingSink {
        fail_once_on_call: Some(1),
        ..CollectingSink::default()
    };

    assert_eq!(
        recorder.drain_into_recording(&mut session, &mut rejecting_sink),
        Err(VirtualRecordingCoordinatorError::SinkRejected(
            TestSinkError::InjectedFailure
        ))
    );
    assert_eq!(recorder.health(), VirtualRecordingHealth::Unclean);
    assert_eq!(session.journal().entries().len(), 1);
}

#[test]
fn identified_recorder_rejects_zero_id_without_claiming_sink_continuity() {
    let mut zero_recording_session = ready_session();
    assert!(matches!(
        VirtualRecordingCoordinator::start_new_virtual_session(
            &mut zero_recording_session,
            RecordingId::new(0),
            VirtualRecordingCapacity::new(4, 260).unwrap(),
        ),
        Err(cansim_core::VirtualRecordingStartError::ZeroRecordingId)
    ));

    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(107),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    )
    .unwrap();
    let mut sink_a = CollectingSink::default();
    recorder
        .drain_into_recording(&mut session, &mut sink_a)
        .unwrap();
    recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .unwrap();
    let mut sink_b = CollectingSink::default();
    assert_eq!(
        recorder
            .drain_into_recording(&mut session, &mut sink_b)
            .unwrap(),
        4
    );
    assert_eq!(recorder.health(), VirtualRecordingHealth::Healthy);
    assert_eq!(recorder.status().pending_fact_count(), 0);
}

#[test]
fn identified_recorder_fails_closed_when_the_session_gains_unmanaged_facts() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(108),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    )
    .unwrap();
    let mut sink = CollectingSink::default();
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();

    session.transmit(ENDPOINT, SENDER, classic_frame()).unwrap();
    assert_eq!(
        recorder.status_for_session(&session),
        Err(VirtualRecordingCoordinatorError::UnmanagedJournalFactsPresent)
    );
    assert_eq!(recorder.health(), VirtualRecordingHealth::Unclean);
    assert_eq!(
        recorder.drain_into_recording(&mut session, &mut sink),
        Err(VirtualRecordingCoordinatorError::UnmanagedJournalFactsPresent)
    );
}

fn ready_session() -> VirtualCanSession {
    let mut session = VirtualCanSession::new();
    session.add_bus(ENDPOINT).unwrap();
    session.register_receiver(ENDPOINT, RECEIVER).unwrap();
    session
}

fn classic_frame() -> CanFrame {
    CanFrame::classic_data(CanIdentifier::standard(0x512).unwrap(), &[0xCA, 0xFE]).unwrap()
}

fn fd_64_byte_frame() -> CanFrame {
    CanFrame::fd_data(
        CanIdentifier::extended(0x18FF_5000).unwrap(),
        &[0x55; 64],
        CanFdFlags::new(true, ErrorStateIndicator::ErrorActive),
    )
    .unwrap()
}

#[derive(Default)]
struct CollectingSink {
    entries: Vec<CanJournalEntry>,
    calls: usize,
    fail_once_on_call: Option<usize>,
    indeterminate_once_on_call: Option<usize>,
}

impl CanJournalFactSink for CollectingSink {
    type Error = TestSinkError;

    fn append(&mut self, entry: &CanJournalEntry) -> CanJournalFactSinkAppend<Self::Error> {
        self.calls += 1;
        if self.fail_once_on_call == Some(self.calls) {
            self.fail_once_on_call = None;
            return CanJournalFactSinkAppend::Rejected(TestSinkError::InjectedFailure);
        }
        self.entries.push(entry.clone());
        if self.indeterminate_once_on_call == Some(self.calls) {
            self.indeterminate_once_on_call = None;
            return CanJournalFactSinkAppend::Indeterminate(TestSinkError::InjectedFailure);
        }
        CanJournalFactSinkAppend::Accepted
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TestSinkError {
    InjectedFailure,
}

#[test]
fn accepted_prefix_release_preserves_global_identity_and_rejects_stale_taps() {
    let mut session = ready_session();
    let mut stale = CanJournalFactTap::for_new_virtual_session(session.journal()).unwrap();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(42),
        VirtualRecordingCapacity::new(8, 4096).unwrap(),
    )
    .unwrap();
    let mut sink = CollectingSink::default();
    assert!(recorder.release_accepted_prefix(&mut session).is_err());
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    assert_eq!(recorder.release_accepted_prefix(&mut session).unwrap(), 1);
    assert_eq!(session.journal().released_count(), 1);
    assert_eq!(session.journal().appended_count(), 1);
    assert!(matches!(
        CanJournalFactTap::for_new_virtual_session(session.journal()),
        Err(CanJournalFactTapStartError::JournalAlreadyContainsFacts)
    ));
    assert_eq!(
        stale.pump_into(session.journal(), &mut CollectingSink::default()),
        Err(CanJournalFactTapError::HistoryUnavailable)
    );
    for i in 0..1200 {
        let frame = if i % 2 == 0 {
            classic_frame()
        } else {
            fd_64_byte_frame()
        };
        let result = recorder
            .transmit(&mut session, ENDPOINT, SENDER, frame)
            .unwrap();
        assert_eq!(result.tx_id().value(), i + 1);
        assert_eq!(session.journal().entries().len(), 4);
        recorder
            .drain_into_recording(&mut session, &mut sink)
            .unwrap();
        assert_eq!(recorder.release_accepted_prefix(&mut session).unwrap(), 4);
        assert!(session.journal().entries().is_empty());
    }
    assert_eq!(session.journal().appended_count(), 4801);
    assert_eq!(session.journal().released_count(), 4801);
    assert_eq!(sink.entries.len(), 4801);
    for (index, entry) in sink.entries.iter().enumerate() {
        assert_eq!(entry.sequence().value(), index as u64 + 1);
    }
    assert_eq!(session.received_by(ENDPOINT, RECEIVER).unwrap().len(), 1200);
}

#[test]
fn prefix_release_refuses_unmanaged_pending_and_failed_recordings() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(55),
        VirtualRecordingCapacity::new(8, 4096).unwrap(),
    )
    .unwrap();
    let mut sink = CollectingSink::default();
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .unwrap();
    assert!(recorder.release_accepted_prefix(&mut session).is_err());
    assert_eq!(session.journal().released_count(), 0);
    let mut rejecting = CollectingSink {
        indeterminate_once_on_call: Some(1),
        ..Default::default()
    };
    assert!(
        recorder
            .drain_into_recording(&mut session, &mut rejecting)
            .is_err()
    );
    assert!(recorder.release_accepted_prefix(&mut session).is_err());
    assert_eq!(session.journal().released_count(), 0);
    assert!(!session.journal().entries().is_empty());
    let mut legacy_session = ready_session();
    let mut legacy = VirtualRecordingCoordinator::for_new_virtual_session(
        legacy_session.journal(),
        VirtualRecordingCapacity::new(8, 4096).unwrap(),
    )
    .unwrap();
    legacy
        .transmit(&mut legacy_session, ENDPOINT, SENDER, classic_frame())
        .unwrap();
    legacy.drain_into(&mut sink).unwrap();
    assert!(legacy.release_accepted_prefix(&mut legacy_session).is_err());
}

#[test]
fn prefix_release_never_accepts_wrong_session_unmanaged_or_legacy_drain() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(56),
        VirtualRecordingCapacity::new(8, 4096).unwrap(),
    )
    .unwrap();
    let mut sink = CollectingSink::default();
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    let mut other = ready_session();
    assert!(matches!(
        recorder.release_accepted_prefix(&mut other),
        Err(VirtualRecordingCoordinatorError::SourceChanged)
    ));
    session.transmit(ENDPOINT, SENDER, classic_frame()).unwrap();
    assert!(matches!(
        recorder.release_accepted_prefix(&mut session),
        Err(VirtualRecordingCoordinatorError::UnmanagedJournalFactsPresent)
    ));
    assert_eq!(session.journal().released_count(), 0);

    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(57),
        VirtualRecordingCapacity::new(8, 4096).unwrap(),
    )
    .unwrap();
    recorder.drain_into(&mut sink).unwrap();
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    assert!(recorder.release_accepted_prefix(&mut session).is_err());
    assert_eq!(session.journal().released_count(), 0);
}

#[test]
fn release_keeps_degraded_health_fact_and_empty_journal_gap_is_safe() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(58),
        VirtualRecordingCapacity::new(8, 4096).unwrap(),
    )
    .unwrap();
    let mut sink = CollectingSink::default();
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    recorder.release_accepted_prefix(&mut session).unwrap();
    let first = cansim_core::JournalSequence::from_recorded(1).unwrap();
    recorder
        .report_confirmed_persistence_gap(&mut session, first, first)
        .unwrap();
    assert_eq!(recorder.health(), VirtualRecordingHealth::Degraded);
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    assert!(recorder.release_accepted_prefix(&mut session).is_err());
    assert_eq!(session.journal().released_count(), 1);
    assert_eq!(session.journal().entries().len(), 1);
}

#[test]
fn caught_up_secondary_tap_survives_each_release() {
    let mut session = ready_session();
    let mut secondary = CanJournalFactTap::for_new_virtual_session(session.journal()).unwrap();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(59),
        VirtualRecordingCapacity::new(8, 4096).unwrap(),
    )
    .unwrap();
    let mut durable = CollectingSink::default();
    let mut other = CollectingSink::default();
    recorder
        .drain_into_recording(&mut session, &mut durable)
        .unwrap();
    assert_eq!(
        secondary.pump_into(session.journal(), &mut other).unwrap(),
        1
    );
    recorder.release_accepted_prefix(&mut session).unwrap();
    for i in 0..5 {
        recorder
            .transmit(
                &mut session,
                ENDPOINT,
                SENDER,
                if i % 2 == 0 {
                    classic_frame()
                } else {
                    fd_64_byte_frame()
                },
            )
            .unwrap();
        assert_eq!(
            secondary.pump_into(session.journal(), &mut other).unwrap(),
            4
        );
        recorder
            .drain_into_recording(&mut session, &mut durable)
            .unwrap();
        recorder.release_accepted_prefix(&mut session).unwrap();
        assert_eq!(
            secondary.pump_into(session.journal(), &mut other).unwrap(),
            0
        );
    }
    assert_eq!(other.entries, durable.entries);
    for (index, fact) in other.entries.iter().enumerate() {
        assert_eq!(fact.sequence().value(), index as u64 + 1);
    }
}

#[test]
fn backpressure_blocks_release_until_transition_recovers_and_is_accepted() {
    let mut session = ready_session();
    let mut recorder = VirtualRecordingCoordinator::start_new_virtual_session(
        &mut session,
        RecordingId::new(60),
        VirtualRecordingCapacity::new(4, 260).unwrap(),
    )
    .unwrap();
    let mut sink = CollectingSink::default();
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .unwrap();
    assert!(matches!(
        recorder.transmit(&mut session, ENDPOINT, SENDER, classic_frame()),
        Err(VirtualRecordingCoordinatorError::Backpressured { .. })
    ));
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    let before = session.journal().entries().to_vec();
    assert!(recorder.release_accepted_prefix(&mut session).is_err());
    assert_eq!(session.journal().entries(), before);
    assert_eq!(session.journal().released_count(), 0);
    recorder
        .transmit(&mut session, ENDPOINT, SENDER, classic_frame())
        .unwrap();
    assert_eq!(recorder.health(), VirtualRecordingHealth::Healthy);
    assert!(recorder.release_accepted_prefix(&mut session).is_err());
    recorder
        .drain_into_recording(&mut session, &mut sink)
        .unwrap();
    assert_eq!(
        recorder.release_accepted_prefix(&mut session).unwrap(),
        sink.entries.len()
    );
    assert_eq!(
        session.journal().released_count(),
        sink.entries.len() as u64
    );
}
