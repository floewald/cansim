use cansim_core::{
    CanFdFlags, CanFrame, CanFrameForm, CanIdentifier, ClassicDlc, ErrorStateIndicator,
    FdDataLength,
};

#[test]
fn typed_identifiers_enforce_standard_and_extended_bounds() {
    let standard = CanIdentifier::standard(0x7ff).expect("highest standard identifier is valid");
    let extended =
        CanIdentifier::extended(0x1fff_ffff).expect("highest extended identifier is valid");

    assert!(standard.is_standard());
    assert!(!standard.is_extended());
    assert_eq!(standard.raw(), 0x7ff);
    assert!(extended.is_extended());
    assert!(!extended.is_standard());
    assert_eq!(extended.raw(), 0x1fff_ffff);

    assert_ne!(
        CanIdentifier::standard(0x123).unwrap(),
        CanIdentifier::extended(0x123).unwrap(),
        "the same number has different CAN wire meaning in each identifier format"
    );

    assert!(CanIdentifier::standard(0x800).is_err());
    assert!(CanIdentifier::extended(0x2000_0000).is_err());
}

#[test]
fn classic_data_is_limited_to_eight_bytes() {
    let identifier = CanIdentifier::standard(0x123).unwrap();
    let empty = CanFrame::classic_data(identifier, &[]).unwrap();
    let frame = CanFrame::classic_data(identifier, &[0, 1, 2, 3, 4, 5, 6, 7]).unwrap();

    assert_eq!(empty.data_length_code(), 0);
    assert_eq!(frame.form(), CanFrameForm::ClassicData);
    assert_eq!(frame.payload(), Some(&[0, 1, 2, 3, 4, 5, 6, 7][..]));
    assert_eq!(frame.data_length_code(), 8);
    assert_eq!(frame.fd_flags(), None);
    assert!(CanFrame::classic_data(identifier, &[0; 9]).is_err());
}

#[test]
fn classic_remote_has_a_requested_dlc_but_no_payload() {
    let identifier = CanIdentifier::extended(0x1abcde).unwrap();
    let requested_dlc = ClassicDlc::new(6).unwrap();
    let frame = CanFrame::classic_remote(identifier, requested_dlc);

    assert_eq!(frame.form(), CanFrameForm::ClassicRemote);
    assert_eq!(frame.identifier(), identifier);
    assert_eq!(frame.payload(), None);
    assert_eq!(frame.requested_dlc(), Some(requested_dlc));
    assert_eq!(frame.data_length_code(), 6);
    assert_eq!(frame.fd_flags(), None);
    assert!(ClassicDlc::new(0).is_ok());
    assert!(ClassicDlc::new(8).is_ok());
    assert!(ClassicDlc::new(9).is_err());
}

#[test]
fn fd_payload_lengths_follow_the_can_fd_dlc_mapping() {
    let identifier = CanIdentifier::standard(0x321).unwrap();
    let flags = CanFdFlags::new(true, ErrorStateIndicator::ErrorActive);

    for (payload_length, expected_dlc) in [
        (0, 0),
        (1, 1),
        (2, 2),
        (3, 3),
        (4, 4),
        (5, 5),
        (6, 6),
        (7, 7),
        (8, 8),
        (12, 9),
        (16, 10),
        (20, 11),
        (24, 12),
        (32, 13),
        (48, 14),
        (64, 15),
    ] {
        let payload = vec![0x5a; payload_length];
        let frame = CanFrame::fd_data(identifier, &payload, flags).unwrap();

        assert_eq!(frame.form(), CanFrameForm::FdData);
        assert_eq!(frame.payload(), Some(payload.as_slice()));
        assert_eq!(frame.data_length_code(), expected_dlc);
        assert_eq!(frame.fd_flags(), Some(flags));
        let data_length = FdDataLength::from_payload_length(payload_length).unwrap();
        assert_eq!(data_length.payload_length(), payload_length);
        assert_eq!(data_length.dlc(), expected_dlc);
        let CanFrame::FdData(fd_frame) = &frame else {
            panic!("fd_data always constructs the FdData variant");
        };
        assert_eq!(fd_frame.data_length(), data_length);
    }
}

#[test]
fn fd_dlc_mapping_accepts_only_the_complete_legal_length_set() {
    let identifier = CanIdentifier::standard(0x321).unwrap();
    let flags = CanFdFlags::new(false, ErrorStateIndicator::ErrorPassive);
    let legal_lengths = [0_usize, 1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 20, 24, 32, 48, 64];

    for payload_length in 0..=65 {
        let payload = vec![0; payload_length];
        if legal_lengths.contains(&payload_length) {
            assert!(FdDataLength::from_payload_length(payload_length).is_ok());
            assert!(CanFrame::fd_data(identifier, &payload, flags).is_ok());
        } else {
            assert!(FdDataLength::from_payload_length(payload_length).is_err());
            assert!(CanFrame::fd_data(identifier, &payload, flags).is_err());
        }
    }
}

#[test]
fn fd_data_preserves_an_extended_identifier_and_every_fd_flag_combination() {
    let identifier = CanIdentifier::extended(0x1abcde).unwrap();

    for bit_rate_switch in [false, true] {
        for error_state_indicator in [
            ErrorStateIndicator::ErrorActive,
            ErrorStateIndicator::ErrorPassive,
        ] {
            let flags = CanFdFlags::new(bit_rate_switch, error_state_indicator);
            let frame = CanFrame::fd_data(identifier, &[0; 16], flags).unwrap();

            assert_eq!(frame.identifier(), identifier);
            assert_eq!(frame.fd_flags(), Some(flags));
            assert_eq!(frame.payload(), Some(&[0; 16][..]));
        }
    }
}

#[test]
fn a_frame_copies_payload_bytes_and_exposes_only_an_immutable_view() {
    let identifier = CanIdentifier::standard(0x55).unwrap();
    let mut source = vec![0x11, 0x22];
    let frame = CanFrame::classic_data(identifier, &source).unwrap();

    source[0] = 0xff;

    assert_eq!(frame.payload(), Some(&[0x11, 0x22][..]));
}
