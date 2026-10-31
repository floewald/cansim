use cansim_core::VirtualInstant;
use cansim_lin::{
    LinFact, LinIdentifier, LinParticipant, LinSession, ProtectedIdentifier, enhanced_checksum,
};

#[test]
fn protected_identifiers_match_published_lin_22a_parity_vectors() {
    // Independent reference: LIN 2.2A appendix table 2.4, not the encoder.
    for (id, pid) in [
        (0x00, 0x80),
        (0x01, 0xc1),
        (0x10, 0x50),
        (0x11, 0x11),
        (0x26, 0xa6),
        (0x2a, 0x6a),
    ] {
        let identifier = LinIdentifier::new(id).unwrap();
        assert_eq!(identifier.protected().byte(), pid);
        assert_eq!(
            ProtectedIdentifier::from_byte(pid).unwrap().identifier(),
            identifier
        );
        assert!(ProtectedIdentifier::from_byte(pid ^ 0x40).is_err());
        assert!(ProtectedIdentifier::from_byte(pid ^ 0x80).is_err());
    }
    for reserved in [60, 61, 62, 63, 64, 255] {
        assert!(LinIdentifier::new(reserved).is_err());
    }
}

#[test]
fn enhanced_checksum_folds_carry_and_enforces_response_length() {
    // LIN 2.2A appendix 2.8.3: 4a 55 93 e5 sums to 19 with
    // end-around carry. Adding PID 50 yields 69, complement 96.
    let pid = LinIdentifier::new(0x10).unwrap().protected();
    assert_eq!(
        enhanced_checksum(pid, &[0x4a, 0x55, 0x93, 0xe5]).unwrap(),
        0x96
    );
    assert_eq!(enhanced_checksum(pid, &[0xff]).unwrap(), 0xaf);
    assert_eq!(
        enhanced_checksum(pid, &[1, 2, 3, 4, 5, 6, 7, 8]).unwrap(),
        0x8b
    );
    assert!(enhanced_checksum(pid, &[]).is_err());
    assert!(enhanced_checksum(pid, &[0; 9]).is_err());
    assert!(LinSession::new(LinIdentifier::new(0x10).unwrap(), &[]).is_err());
    assert!(LinSession::new(LinIdentifier::new(0x10).unwrap(), &[0; 9]).is_err());
}

#[test]
fn scheduled_headers_and_linked_responses_are_exact_and_deterministic() {
    let mut run = LinSession::bundled_demo();
    assert!(run.events().is_empty());
    run.advance_to(VirtualInstant::from_nanos(9_999_999))
        .unwrap();
    assert!(run.events().is_empty());
    run.advance_to(VirtualInstant::from_nanos(50_000_000))
        .unwrap();
    assert_eq!(run.now().as_nanos(), 50_000_000);
    assert_eq!(run.events().len(), 10);
    for (cycle, pair) in run.events().chunks_exact(2).enumerate() {
        let seq = (cycle as u64) * 2 + 1;
        assert_eq!(
            (pair[0].sequence, pair[0].at.as_nanos()),
            (seq, (cycle as u64 + 1) * 10_000_000)
        );
        assert_eq!((pair[1].sequence, pair[1].at), (seq + 1, pair[0].at));
        assert!(
            matches!(pair[0].fact, LinFact::Header { identifier, protected_id } if identifier.value() == 0x10 && protected_id.byte() == 0x50)
        );
        assert!(
            matches!(&pair[1].fact, LinFact::Response { header_sequence, responder: LinParticipant::Responder, payload, checksum } if *header_sequence == seq && payload == &[0x4a,0x55,0x93,0xe5] && *checksum == 0x96)
        );
    }
    let mut repeat = LinSession::bundled_demo();
    for t in [3_000_000, 10_000_000, 14_000_000, 35_000_000, 50_000_000] {
        repeat.advance_to(VirtualInstant::from_nanos(t)).unwrap();
    }
    assert_eq!(run.events(), repeat.events());
}

#[test]
fn invalid_time_requests_do_not_mutate_clock_or_facts() {
    let mut run = LinSession::bundled_demo();
    run.advance_to(VirtualInstant::from_nanos(10_000_000))
        .unwrap();
    let before = run.events().to_vec();
    for invalid in [9_999_999, 50_000_001, u64::MAX] {
        assert!(run.advance_to(VirtualInstant::from_nanos(invalid)).is_err());
        assert_eq!(run.now().as_nanos(), 10_000_000);
        assert_eq!(run.events(), before);
    }
}

#[test]
fn clock_free_slots_match_the_standalone_session_exactly() {
    use cansim_lin::LinUnconditionalBehavior;
    let mut behavior = LinUnconditionalBehavior::bundled_demo();
    let mut events = Vec::new();
    for ms in [10_u64, 20, 30, 40, 50] {
        let expected = VirtualInstant::from_nanos(ms * 1_000_000);
        assert_eq!(behavior.next_due(), Some(expected));
        events.extend(behavior.dispatch_due(expected).unwrap());
    }
    assert_eq!(behavior.next_due(), None);
    let mut standalone = LinSession::bundled_demo();
    standalone
        .advance_to(VirtualInstant::from_nanos(50_000_000))
        .unwrap();
    assert_eq!(events, standalone.events());
}

#[test]
fn clock_free_slots_reject_early_late_duplicate_skipped_and_exhausted_work_without_mutation() {
    use cansim_lin::LinUnconditionalBehavior;
    let mut behavior = LinUnconditionalBehavior::bundled_demo();
    let t10 = VirtualInstant::from_nanos(10_000_000);
    let t20 = VirtualInstant::from_nanos(20_000_000);
    for wrong in [
        VirtualInstant::ZERO,
        VirtualInstant::from_nanos(9_999_999),
        t20,
    ] {
        assert!(behavior.dispatch_due(wrong).is_err());
        assert_eq!(behavior.next_due(), Some(t10));
    }
    let [header, response] = behavior.dispatch_due(t10).unwrap();
    assert_eq!((header.sequence, response.sequence), (1, 2));
    assert!(behavior.dispatch_due(t10).is_err());
    assert_eq!(behavior.next_due(), Some(t20));
    for ms in [20_u64, 30, 40, 50] {
        behavior
            .dispatch_due(VirtualInstant::from_nanos(ms * 1_000_000))
            .unwrap();
    }
    assert!(
        behavior
            .dispatch_due(VirtualInstant::from_nanos(60_000_000))
            .is_err()
    );
    assert_eq!(behavior.next_due(), None);
    assert!(LinUnconditionalBehavior::new(LinIdentifier::new(0x10).unwrap(), &[]).is_err());
    assert!(LinUnconditionalBehavior::new(LinIdentifier::new(0x10).unwrap(), &[0; 9]).is_err());
}

#[test]
fn extracted_slots_preserve_nondefault_standalone_frame() {
    use cansim_lin::LinUnconditionalBehavior;
    let id = LinIdentifier::new(0x11).unwrap();
    let mut behavior = LinUnconditionalBehavior::new(id, &[1, 2, 3]).unwrap();
    let mut separate = Vec::new();
    while let Some(due) = behavior.next_due() {
        separate.extend(behavior.dispatch_due(due).unwrap());
    }
    let mut standalone = LinSession::new(id, &[1, 2, 3]).unwrap();
    standalone
        .advance_to(VirtualInstant::from_nanos(50_000_000))
        .unwrap();
    assert_eq!(separate, standalone.events());
    assert!(
        matches!(&separate[1].fact, LinFact::Response { payload, .. } if payload == &[1, 2, 3])
    );
}
