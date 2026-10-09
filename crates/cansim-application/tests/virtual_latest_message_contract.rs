use cansim_application::{
    MAX_VIRTUAL_LATEST_MESSAGE_ROWS, MotorDemoPreset, MotorDemoSession, MotorTraceQuery,
    VirtualLatestMessageError, query_virtual_latest_messages,
};
use cansim_core::{
    CanEndpointId, CanFdFlags, CanFrame, CanFrameForm, CanIdentifier, CanObservationProvenance,
    ClassicDlc, ErrorStateIndicator, VirtualActorId, VirtualCanSession, VirtualInstant,
};

fn classic(id: u32, payload: &[u8]) -> CanFrame {
    CanFrame::classic_data(CanIdentifier::standard(id).unwrap(), payload).unwrap()
}

fn session() -> VirtualCanSession {
    let mut session = VirtualCanSession::new();
    session.add_bus(CanEndpointId::new(1)).unwrap();
    session.add_bus(CanEndpointId::new(2)).unwrap();
    for actor in [2, 3] {
        session
            .register_receiver(CanEndpointId::new(1), VirtualActorId::new(actor))
            .unwrap();
    }
    session
}

fn send(session: &mut VirtualCanSession, endpoint: u64, frame: CanFrame) {
    session
        .transmit(CanEndpointId::new(endpoint), VirtualActorId::new(1), frame)
        .unwrap();
}

#[test]
fn latest_raw_rows_and_counts_use_the_whole_journal_not_a_trace_page() {
    let mut source = session();
    send(&mut source, 1, classic(0x123, &[1]));
    send(&mut source, 1, classic(0x456, &[9]));
    source.advance_to(VirtualInstant::from_nanos(100)).unwrap();
    send(&mut source, 1, classic(0x123, &[2, 3]));
    send(&mut source, 1, classic(0x123, &[2, 3]));
    let before = source.journal().entries().to_vec();
    let reference = VirtualInstant::from_nanos(250);
    let snapshot = query_virtual_latest_messages(source.journal(), reference, 8).unwrap();
    assert_eq!(snapshot.reference_at(), reference);
    assert_eq!(snapshot.total_observations(), 4);
    assert_eq!(snapshot.omitted_observations(), 0);
    assert_eq!(snapshot.rows().len(), 2);
    let latest = &snapshot.rows()[0];
    assert_eq!(latest.key().identifier().raw(), 0x123);
    assert_eq!(
        latest.observed_count(),
        3,
        "unchanged bytes still represent a received observation"
    );
    assert_eq!(
        latest.latest_observation().frame().payload(),
        Some(&[2, 3][..])
    );
    assert_eq!(latest.latest_observation().frame().data_length_code(), 2);
    assert_eq!(latest.latest_sequence().value(), 15);
    assert_eq!(latest.observed_at(), VirtualInstant::from_nanos(100));
    assert_eq!(latest.age().as_nanos(), 150);
    assert_eq!(snapshot.rows()[1].age().as_nanos(), 250);
    assert_eq!(
        snapshot.journal_head().unwrap().value(),
        16,
        "lifecycle tail is not the last frame"
    );
    assert_eq!(
        snapshot,
        query_virtual_latest_messages(source.journal(), reference, 8).unwrap()
    );
    assert_eq!(source.journal().entries(), before);
    assert_eq!(source.now(), VirtualInstant::from_nanos(100));
    for actor in [2, 3] {
        assert_eq!(
            source
                .received_by(CanEndpointId::new(1), VirtualActorId::new(actor))
                .unwrap()
                .len(),
            4,
            "query neither drains nor counts receiver copies"
        );
    }
}

#[test]
fn identity_distinguishes_format_frame_form_and_endpoint_not_payload_flags_or_sender() {
    let mut source = session();
    let standard = CanIdentifier::standard(0x123).unwrap();
    send(&mut source, 1, classic(0x123, &[1]));
    send(
        &mut source,
        1,
        CanFrame::classic_data(CanIdentifier::extended(0x123).unwrap(), &[1]).unwrap(),
    );
    send(
        &mut source,
        1,
        CanFrame::classic_remote(standard, ClassicDlc::new(4).unwrap()),
    );
    send(
        &mut source,
        1,
        CanFrame::fd_data(
            standard,
            &[0; 12],
            CanFdFlags::new(false, ErrorStateIndicator::ErrorActive),
        )
        .unwrap(),
    );
    let changed = CanFrame::fd_data(
        standard,
        &[7; 16],
        CanFdFlags::new(true, ErrorStateIndicator::ErrorPassive),
    )
    .unwrap();
    send(&mut source, 1, changed.clone());
    send(&mut source, 2, classic(0x123, &[1]));
    // CAN identity does not become ECU identity when two actors use one ID.
    source
        .transmit(
            CanEndpointId::new(1),
            VirtualActorId::new(99),
            classic(0x123, &[8]),
        )
        .unwrap();
    let result = query_virtual_latest_messages(source.journal(), source.now(), 8).unwrap();
    assert_eq!(result.rows().len(), 5);
    assert_eq!(result.total_observations(), 7);
    let fd = result
        .rows()
        .iter()
        .find(|row| row.key().form() == CanFrameForm::FdData)
        .unwrap();
    assert_eq!(fd.observed_count(), 2);
    assert_eq!(fd.latest_observation().frame(), &changed);
    assert_eq!(result.rows()[0].observed_count(), 2);
    assert_eq!(
        result.rows()[0].latest_observation().provenance(),
        CanObservationProvenance::VirtualActor(VirtualActorId::new(99)),
        "merged identities still preserve the latest observation's sender evidence"
    );
    assert_eq!(result.rows()[1].key().endpoint(), CanEndpointId::new(2));
    let remote = result
        .rows()
        .iter()
        .find(|row| row.key().form() == CanFrameForm::ClassicRemote)
        .unwrap();
    assert_eq!(remote.latest_observation().frame().payload(), None);
    assert_eq!(
        remote
            .latest_observation()
            .frame()
            .requested_dlc()
            .unwrap()
            .value(),
        4
    );
    assert_eq!(
        result
            .rows()
            .iter()
            .filter(|row| row.key().identifier().is_extended())
            .count(),
        1
    );
}

#[test]
fn bounded_recent_rows_keep_complete_counts_and_explicit_excluded_observations() {
    let mut source = session();
    for id in 0..=128 {
        send(&mut source, 1, classic(id, &[0]));
    }
    send(&mut source, 1, classic(128, &[1]));
    send(&mut source, 1, classic(0, &[2]));
    let one = query_virtual_latest_messages(source.journal(), source.now(), 1).unwrap();
    assert_eq!(one.rows()[0].key().identifier().raw(), 0);
    assert_eq!(
        one.rows()[0].observed_count(),
        2,
        "count includes the older occurrence before all excluded IDs"
    );
    assert_eq!(one.omitted_observations(), 129);
    assert_eq!(one.total_observations(), 131);
    let maximum = query_virtual_latest_messages(
        source.journal(),
        source.now(),
        MAX_VIRTUAL_LATEST_MESSAGE_ROWS,
    )
    .unwrap();
    assert_eq!(maximum.rows().len(), 128);
    assert_eq!(maximum.rows()[1].key().identifier().raw(), 128);
    assert_eq!(maximum.rows()[1].observed_count(), 2);
    assert_eq!(maximum.omitted_observations(), 1);
    assert_eq!(
        maximum
            .rows()
            .iter()
            .map(|row| row.observed_count())
            .sum::<usize>()
            + maximum.omitted_observations(),
        maximum.total_observations()
    );
}

#[test]
fn empty_sources_and_rejected_tx_do_not_invent_observations_or_rows() {
    let mut source = session();
    let empty = query_virtual_latest_messages(source.journal(), VirtualInstant::ZERO, 1).unwrap();
    assert!(empty.rows().is_empty());
    assert_eq!(empty.journal_head(), None);
    assert_eq!(empty.total_observations(), 0);
    send(&mut source, 99, classic(0x123, &[1]));
    let rejected = query_virtual_latest_messages(source.journal(), source.now(), 1).unwrap();
    assert!(rejected.rows().is_empty());
    assert!(rejected.journal_head().is_some());
    assert_eq!(rejected.total_observations(), 0);
    assert_eq!(rejected.omitted_observations(), 0);
}

#[test]
fn invalid_limits_and_pre_tail_reference_are_explicit_errors() {
    let mut source = session();
    for limit in [0, MAX_VIRTUAL_LATEST_MESSAGE_ROWS + 1] {
        assert!(
            matches!(query_virtual_latest_messages(source.journal(), source.now(), limit), Err(VirtualLatestMessageError::InvalidRowLimit { requested, .. }) if requested == limit)
        );
    }
    send(&mut source, 1, classic(0x123, &[1]));
    source.advance_to(VirtualInstant::from_nanos(10)).unwrap();
    // A later rejected intent still establishes that this is not a snapshot
    // at virtual time zero. No saturating subtraction may pretend otherwise.
    send(&mut source, 99, classic(0x456, &[1]));
    assert!(matches!(
        query_virtual_latest_messages(source.journal(), VirtualInstant::ZERO, 1),
        Err(VirtualLatestMessageError::ReferenceBeforeJournalFact { .. })
    ));
}

#[test]
fn completed_demo_queries_do_not_depend_on_paged_trace_or_other_sessions() {
    let source = MotorDemoSession::start(MotorDemoPreset::Forward).unwrap();
    let before = source.summary();
    let _partial = source.query_trace(MotorTraceQuery::first(1).unwrap());
    let full = source.latest_messages(8).unwrap();
    assert_eq!(full.total_observations(), 11);
    assert_eq!(full.rows().len(), 2);
    assert_eq!(full.rows()[0].observed_count(), 10);
    assert_eq!(full.rows()[0].age().as_nanos(), 0);
    assert_eq!(full.rows()[1].age().as_nanos(), 1_000_000_000);
    assert_eq!(source.summary(), before);
    assert_eq!(source.latest_messages(8).unwrap(), full);
    let empty = session();
    assert!(
        query_virtual_latest_messages(empty.journal(), empty.now(), 8)
            .unwrap()
            .rows()
            .is_empty(),
        "a different source cannot inherit prior counts"
    );
    let mut second = session();
    send(&mut second, 1, classic(0x100, &[9]));
    let independent = query_virtual_latest_messages(second.journal(), second.now(), 8).unwrap();
    assert_eq!(independent.rows()[0].observed_count(), 1);
    assert_eq!(
        independent.rows()[0].latest_observation().frame().payload(),
        Some(&[9][..]),
        "reused endpoint/ID values do not refer to the first source"
    );
}

#[test]
fn growing_source_recomputes_counts_without_changing_an_older_snapshot() {
    let mut source = session();
    send(&mut source, 1, classic(0x123, &[1]));
    let earlier = query_virtual_latest_messages(source.journal(), source.now(), 1).unwrap();
    source.advance_to(VirtualInstant::from_nanos(10)).unwrap();
    send(&mut source, 1, classic(0x456, &[2]));
    send(&mut source, 1, classic(0x123, &[3]));
    let later = query_virtual_latest_messages(source.journal(), source.now(), 1).unwrap();
    assert_eq!(later.rows()[0].observed_count(), 2);
    assert_eq!(later.total_observations(), 3);
    assert_eq!(later.omitted_observations(), 1);
    assert_eq!(later.rows()[0].age().as_nanos(), 0);
    assert_eq!(earlier.rows()[0].observed_count(), 1);
    assert_eq!(earlier.total_observations(), 1);
    assert_eq!(
        earlier.rows()[0].latest_observation().frame().payload(),
        Some(&[1][..])
    );
}
