use cansim_core::{
    CanCapturePoint, CanEndpointId, CanFrame, CanIdentifier, CanJournalPayload,
    CanObservationProvenance, CanTransmitOrigin, ClassicDlc, VirtualActorId, VirtualCanSession,
    VirtualDuration, VirtualInstant, VirtualTransmitResult,
};

#[test]
fn virtual_transmission_has_one_observation_and_delivers_to_every_receiver() {
    let endpoint = CanEndpointId::new(7);
    let sender = VirtualActorId::new(10);
    let receiver_a = VirtualActorId::new(20);
    let receiver_b = VirtualActorId::new(30);
    let frame =
        CanFrame::classic_data(CanIdentifier::standard(0x123).unwrap(), &[1, 2, 3]).unwrap();

    let mut session = VirtualCanSession::new();
    session.add_bus(endpoint).unwrap();
    session.register_receiver(endpoint, receiver_a).unwrap();
    session.register_receiver(endpoint, receiver_b).unwrap();

    let VirtualTransmitResult::Delivered(tx_id) =
        session.transmit(endpoint, sender, frame.clone()).unwrap()
    else {
        panic!("a registered virtual bus must deliver a valid raw CAN frame");
    };
    let entries = session.journal().entries();

    assert_eq!(entries.len(), 4);
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.sequence().value())
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4]
    );
    assert!(
        entries
            .iter()
            .all(|entry| entry.at() == VirtualInstant::ZERO)
    );

    let CanJournalPayload::TransmitIntent(intent) = entries[0].payload() else {
        panic!("first virtual journal entry must be the transmit intent");
    };
    assert_eq!(intent.tx_id(), tx_id);
    assert_eq!(intent.endpoint(), endpoint);
    assert_eq!(intent.origin(), CanTransmitOrigin::VirtualActor(sender));
    assert_eq!(intent.frame(), &frame);

    let CanJournalPayload::TransmitAccepted(accepted) = entries[1].payload() else {
        panic!("second virtual journal entry must be acceptance");
    };
    assert_eq!(accepted.tx_id(), tx_id);
    assert_eq!(accepted.endpoint(), endpoint);

    let CanJournalPayload::FrameObserved(observation) = entries[2].payload() else {
        panic!("third virtual journal entry must be the bus-monitor observation");
    };
    assert_eq!(observation.endpoint(), endpoint);
    assert_eq!(observation.frame(), &frame);
    assert_eq!(
        observation.capture_point(),
        CanCapturePoint::VirtualBusMonitor
    );
    assert_eq!(
        observation.provenance(),
        CanObservationProvenance::VirtualActor(sender)
    );
    assert_eq!(observation.caused_by_tx(), Some(tx_id));

    let CanJournalPayload::TransmitCompleted(completed) = entries[3].payload() else {
        panic!("fourth virtual journal entry must be completion");
    };
    assert_eq!(completed.tx_id(), tx_id);

    let observations = session.journal().frame_observations().collect::<Vec<_>>();
    assert_eq!(
        observations.len(),
        1,
        "receivers must not duplicate trace rows"
    );
    assert_eq!(observations[0].frame(), &frame);

    assert_eq!(
        session.received_by(endpoint, receiver_a).unwrap(),
        std::slice::from_ref(&frame)
    );
    assert_eq!(session.received_by(endpoint, receiver_b).unwrap(), &[frame]);
}

#[test]
fn virtual_time_advances_only_when_explicitly_requested() {
    let endpoint = CanEndpointId::new(7);
    let sender = VirtualActorId::new(10);
    let frame = CanFrame::classic_data(CanIdentifier::standard(0x321).unwrap(), &[0xaa]).unwrap();
    let mut session = VirtualCanSession::new();
    session.add_bus(endpoint).unwrap();

    session
        .advance_by(VirtualDuration::from_nanos(100))
        .unwrap();
    session.transmit(endpoint, sender, frame).unwrap();

    assert_eq!(session.now(), VirtualInstant::from_nanos(100));
    assert!(session.advance_to(VirtualInstant::from_nanos(99)).is_err());
    assert_eq!(session.now(), VirtualInstant::from_nanos(100));
    assert!(
        session
            .journal()
            .entries()
            .iter()
            .all(|entry| entry.at() == VirtualInstant::from_nanos(100))
    );
}

#[test]
fn virtual_remote_frame_is_delivered_without_an_implicit_response() {
    let sender = VirtualActorId::new(10);
    let receiver = VirtualActorId::new(20);
    let remote = CanFrame::classic_remote(
        CanIdentifier::standard(0x456).unwrap(),
        ClassicDlc::new(8).unwrap(),
    );
    let endpoint = CanEndpointId::new(7);
    let mut session = VirtualCanSession::new();
    session.add_bus(endpoint).unwrap();
    session.register_receiver(endpoint, receiver).unwrap();

    session.transmit(endpoint, sender, remote.clone()).unwrap();

    assert_eq!(session.received_by(endpoint, receiver).unwrap(), &[remote]);
    assert_eq!(session.journal().frame_observations().count(), 1);
}

#[test]
fn virtual_bus_preserves_a_legal_can_fd_frame_byte_for_byte() {
    let sender = VirtualActorId::new(10);
    let receiver = VirtualActorId::new(20);
    let payload = [0x5a; 16];
    let frame = CanFrame::fd_data(
        CanIdentifier::extended(0x1abcde).unwrap(),
        &payload,
        cansim_core::CanFdFlags::new(true, cansim_core::ErrorStateIndicator::ErrorActive),
    )
    .unwrap();
    let endpoint = CanEndpointId::new(7);
    let mut session = VirtualCanSession::new();
    session.add_bus(endpoint).unwrap();
    session.register_receiver(endpoint, receiver).unwrap();

    session.transmit(endpoint, sender, frame.clone()).unwrap();

    assert_eq!(
        session.received_by(endpoint, receiver).unwrap(),
        std::slice::from_ref(&frame)
    );
    assert_eq!(
        session
            .journal()
            .frame_observations()
            .next()
            .unwrap()
            .frame(),
        &frame
    );
}

#[test]
fn virtual_sender_does_not_receive_its_own_frame_without_an_explicit_loopback_mode() {
    let endpoint = CanEndpointId::new(7);
    let sender = VirtualActorId::new(10);
    let other_receiver = VirtualActorId::new(20);
    let frame = CanFrame::classic_data(CanIdentifier::standard(0x222).unwrap(), &[3]).unwrap();
    let mut session = VirtualCanSession::new();
    session.add_bus(endpoint).unwrap();
    session.register_receiver(endpoint, sender).unwrap();
    session.register_receiver(endpoint, other_receiver).unwrap();

    session.transmit(endpoint, sender, frame.clone()).unwrap();

    assert!(session.received_by(endpoint, sender).unwrap().is_empty());
    assert_eq!(
        session.received_by(endpoint, other_receiver).unwrap(),
        &[frame]
    );
    assert_eq!(session.journal().frame_observations().count(), 1);
}

#[test]
fn draining_a_fixture_mailbox_does_not_mutate_the_canonical_journal() {
    let endpoint = CanEndpointId::new(7);
    let sender = VirtualActorId::new(10);
    let receiver = VirtualActorId::new(20);
    let frame = CanFrame::classic_data(CanIdentifier::standard(0x222).unwrap(), &[3]).unwrap();
    let mut session = VirtualCanSession::new();
    session.add_bus(endpoint).unwrap();
    session.register_receiver(endpoint, receiver).unwrap();
    session.transmit(endpoint, sender, frame.clone()).unwrap();
    let journal_entries_before = session.journal().entries().to_vec();

    let delivered = session.drain_received_by(endpoint, receiver).unwrap();

    assert_eq!(delivered, vec![frame]);
    assert!(session.received_by(endpoint, receiver).unwrap().is_empty());
    assert_eq!(
        session.journal().entries(),
        journal_entries_before.as_slice()
    );
    assert_eq!(session.journal().frame_observations().count(), 1);
}

#[test]
fn virtual_buses_share_one_session_clock_journal_and_transmission_id_space() {
    let first_endpoint = CanEndpointId::new(7);
    let second_endpoint = CanEndpointId::new(8);
    let first_sender = VirtualActorId::new(10);
    let second_sender = VirtualActorId::new(20);
    let first_receiver = VirtualActorId::new(30);
    let second_receiver = VirtualActorId::new(40);
    let first_frame =
        CanFrame::classic_data(CanIdentifier::standard(0x101).unwrap(), &[1]).unwrap();
    let second_frame =
        CanFrame::classic_data(CanIdentifier::standard(0x102).unwrap(), &[2]).unwrap();
    let mut session = VirtualCanSession::new();
    session.add_bus(first_endpoint).unwrap();
    session.add_bus(second_endpoint).unwrap();
    session
        .register_receiver(first_endpoint, first_receiver)
        .unwrap();
    session
        .register_receiver(second_endpoint, second_receiver)
        .unwrap();
    session
        .advance_to(VirtualInstant::from_nanos(1_000))
        .unwrap();

    let first_result = session
        .transmit(first_endpoint, first_sender, first_frame.clone())
        .unwrap();
    let second_result = session
        .transmit(second_endpoint, second_sender, second_frame.clone())
        .unwrap();

    assert_eq!(first_result.tx_id().value(), 1);
    assert_eq!(second_result.tx_id().value(), 2);
    assert_eq!(session.journal().entries().len(), 8);
    assert!(
        session
            .journal()
            .entries()
            .iter()
            .all(|entry| entry.at() == VirtualInstant::from_nanos(1_000))
    );
    assert_eq!(
        session
            .journal()
            .frame_observations()
            .map(|observation| observation.endpoint())
            .collect::<Vec<_>>(),
        vec![first_endpoint, second_endpoint]
    );
    assert_eq!(
        session.received_by(first_endpoint, first_receiver).unwrap(),
        &[first_frame]
    );
    assert_eq!(
        session
            .received_by(second_endpoint, second_receiver)
            .unwrap(),
        &[second_frame]
    );
}

#[test]
fn unknown_virtual_endpoint_is_a_journaled_rejection_without_observation_or_delivery() {
    let known_endpoint = CanEndpointId::new(7);
    let unknown_endpoint = CanEndpointId::new(8);
    let sender = VirtualActorId::new(10);
    let receiver = VirtualActorId::new(20);
    let frame = CanFrame::classic_data(CanIdentifier::standard(0x700).unwrap(), &[0]).unwrap();
    let mut session = VirtualCanSession::new();
    session.add_bus(known_endpoint).unwrap();
    session.register_receiver(known_endpoint, receiver).unwrap();

    let VirtualTransmitResult::Rejected { tx_id, reason } =
        session.transmit(unknown_endpoint, sender, frame).unwrap()
    else {
        panic!("an unknown virtual endpoint must not be silently accepted");
    };

    assert_eq!(tx_id.value(), 1);
    assert_eq!(reason, cansim_core::CanTxRejectReason::UnknownEndpoint);
    assert_eq!(session.journal().entries().len(), 2);
    assert!(matches!(
        session.journal().entries()[0].payload(),
        CanJournalPayload::TransmitIntent(_)
    ));
    assert!(matches!(
        session.journal().entries()[1].payload(),
        CanJournalPayload::TransmitRejected(_)
    ));
    let CanJournalPayload::TransmitIntent(intent) = session.journal().entries()[0].payload() else {
        panic!("rejected transport must still retain its intent");
    };
    let CanJournalPayload::TransmitRejected(rejection) = session.journal().entries()[1].payload()
    else {
        panic!("rejected transport must retain its terminal rejection");
    };
    assert_eq!(intent.tx_id(), rejection.tx_id());
    assert_eq!(session.journal().frame_observations().count(), 0);
    assert!(
        session
            .received_by(known_endpoint, receiver)
            .unwrap()
            .is_empty()
    );
}
