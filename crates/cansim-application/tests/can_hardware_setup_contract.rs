use cansim_application::{
    CanChannelBinding, CanHardwareSetup, CanSetupError, CanSetupProvider, MAX_CAN_SETUP_BINDINGS,
};

// No transport API exists on this port. The non-USB policy deliberately uses
// different channels/rates and the same opaque locator as another provider.
struct Provider(&'static str, u8, u32);
impl CanSetupProvider for Provider {
    fn provider_key(&self) -> &'static str {
        self.0
    }
    fn validate_intent(&self, binding: &CanChannelBinding) -> Result<(), CanSetupError> {
        if binding.channel() >= self.1 || binding.nominal_bitrate_bps() != self.2 {
            Err(CanSetupError::UnsupportedProfile)
        } else {
            Ok(())
        }
    }
}
fn binding(
    network: &str,
    provider: &str,
    endpoint: &str,
    channel: u8,
    rate: u32,
) -> CanChannelBinding {
    CanChannelBinding::new(network, provider, endpoint, channel, rate).unwrap()
}
#[test]
fn setup_is_provider_namespaced_and_copies_intent_without_hardware_authority() {
    let serial = Provider("serial-example", 1, 500_000);
    let other = Provider("test-non-usb", 4, 250_000);
    let providers: &[&dyn CanSetupProvider] = &[&serial, &other];
    let mut setup = CanHardwareSetup::default();
    setup
        .set(
            0,
            binding("CAN A", serial.0, "opaque:7", 0, 500_000),
            providers,
        )
        .unwrap();
    setup
        .set(
            1,
            binding("CAN B", other.0, "opaque:7", 2, 250_000),
            providers,
        )
        .unwrap();
    let selected = setup.resolve(2, "CAN B", providers).unwrap();
    assert_eq!(selected.provider_key(), other.0);
    assert_eq!(selected.endpoint(), "opaque:7");
    assert_eq!(selected.channel(), 2);
    assert_eq!(selected.nominal_bitrate_bps(), 250_000);
    assert_eq!(setup.bindings().len(), 2);
    setup
        .set(
            2,
            binding("CAN B", other.0, "new opaque locator", 1, 250_000),
            providers,
        )
        .unwrap();
    assert_eq!(
        selected.endpoint(),
        "opaque:7",
        "an old attempt keeps its immutable start intent"
    );
    assert!(matches!(
        setup.resolve(2, "CAN B", providers),
        Err(CanSetupError::StaleRevision)
    ));
    setup.remove(3, "CAN B").unwrap();
    assert_eq!(setup.revision(), 4);
    assert!(matches!(
        setup.resolve(4, "CAN B", providers),
        Err(CanSetupError::UnknownNetwork)
    ));
    assert!(matches!(
        setup.resolve(4, "CAN A", &[&other]),
        Err(CanSetupError::ProviderUnavailable)
    ));
}
#[test]
fn refusal_is_atomic_for_stale_colliding_unknown_and_unsupported_bindings() {
    let provider = Provider("test", 2, 500_000);
    let providers: &[&dyn CanSetupProvider] = &[&provider];
    let mut setup = CanHardwareSetup::default();
    setup
        .set(
            0,
            binding("CAN A", "test", "endpoint", 0, 500_000),
            providers,
        )
        .unwrap();
    for (revision, row, reason) in [
        (
            0,
            binding("CAN B", "test", "second", 0, 500_000),
            CanSetupError::StaleRevision,
        ),
        (
            1,
            binding("CAN B", "test", "endpoint", 0, 500_000),
            CanSetupError::ChannelAlreadyBound,
        ),
        (
            1,
            binding("CAN B", "missing", "second", 0, 500_000),
            CanSetupError::ProviderUnavailable,
        ),
        (
            1,
            binding("CAN A", "test", "endpoint", 2, 500_000),
            CanSetupError::UnsupportedProfile,
        ),
        (
            1,
            binding("CAN A", "test", "endpoint", 0, 250_000),
            CanSetupError::UnsupportedProfile,
        ),
    ] {
        let before = setup.clone();
        assert_eq!(setup.set(revision, row, providers), Err(reason));
        assert_eq!(setup, before);
    }
    assert_eq!(
        setup.resolve(1, "CAN A", &[&provider, &provider]),
        Err(CanSetupError::AmbiguousProvider)
    );
    assert_eq!(setup.remove(0, "CAN A"), Err(CanSetupError::StaleRevision));
    assert_eq!(
        setup.remove(1, "missing"),
        Err(CanSetupError::UnknownNetwork)
    );
    // A distinct channel of the same device is not a duplicate channel.
    setup
        .set(
            1,
            binding("CAN B", "test", "endpoint", 1, 500_000),
            providers,
        )
        .unwrap();
}
#[test]
fn generic_fields_and_setup_size_are_bounded_without_endpoint_inference() {
    for (network, provider, endpoint, rate) in [
        ("", "test", "opaque", 500_000),
        (" CAN", "test", "opaque", 500_000),
        ("CAN", "bad key", "opaque", 500_000),
        ("CAN", "test", "\n", 500_000),
        ("CAN", "test", " opaque", 500_000),
        ("CAN", "test", "opaque", 0),
    ] {
        assert!(CanChannelBinding::new(network, provider, endpoint, 0, rate).is_err());
    }
    assert!(CanChannelBinding::new("CAN", "test", "x".repeat(257), 0, 500_000).is_err());
    let provider = Provider("test", 1, 500_000);
    let mut setup = CanHardwareSetup::default();
    for n in 0..MAX_CAN_SETUP_BINDINGS {
        setup
            .set(
                n as u64,
                binding(
                    &format!("CAN {n}"),
                    "test",
                    &format!("opaque {n}"),
                    0,
                    500_000,
                ),
                &[&provider],
            )
            .unwrap();
    }
    let before = setup.clone();
    assert_eq!(
        setup.set(
            setup.revision(),
            binding("overflow", "test", "new", 0, 500_000),
            &[&provider]
        ),
        Err(CanSetupError::CapacityExceeded)
    );
    assert_eq!(setup, before);
    setup
        .set(
            setup.revision(),
            binding("CAN 0", "test", "replacement", 0, 500_000),
            &[&provider],
        )
        .unwrap();
    assert_eq!(setup.bindings().len(), MAX_CAN_SETUP_BINDINGS);
}

#[test]
fn whole_setup_replacement_is_atomic_and_invalidates_previous_selection_once() {
    let provider = Provider("test", 2, 500_000);
    let providers: &[&dyn CanSetupProvider] = &[&provider];
    let a = binding("A", "test", "old", 0, 500_000);
    let b = binding("B", "test", "new", 0, 500_000);
    let mut setup = CanHardwareSetup::default();
    setup.set(0, a.clone(), providers).unwrap();
    let selected = setup.resolve(1, "A", providers).unwrap();
    for rows in [
        vec![b.clone(), b.clone()],
        vec![b.clone(), binding("C", "test", "new", 0, 500_000)],
        vec![b.clone(), binding("C", "missing", "other", 0, 500_000)],
        vec![b.clone(), binding("C", "test", "other", 2, 500_000)],
        vec![b.clone(); MAX_CAN_SETUP_BINDINGS + 1],
    ] {
        let before = setup.clone();
        assert!(setup.replace_all(1, rows, providers).is_err());
        assert_eq!(setup, before);
    }
    assert_eq!(
        setup.replace_all(0, vec![b.clone()], providers),
        Err(CanSetupError::StaleRevision)
    );
    setup.replace_all(1, vec![b], providers).unwrap();
    assert_eq!(setup.revision(), 2);
    assert_eq!(setup.bindings().len(), 1);
    assert_eq!(setup.resolve(2, "B", providers).unwrap().endpoint(), "new");
    assert_eq!(
        selected.endpoint(),
        "old",
        "active attempt's copied target survives load"
    );
    assert!(setup.resolve(1, "A", providers).is_err());
    setup.replace_all(2, vec![], providers).unwrap();
    assert!(setup.bindings().is_empty());
    assert_eq!(setup.revision(), 3);
}

#[test]
fn fd_intent_preserves_both_rates_and_does_not_change_classic_construction() {
    let classic = binding("CAN", "example", "opaque", 0, 500_000);
    assert_eq!(classic.data_bitrate_bps(), None);
    let fd = CanChannelBinding::new_fd("FD", "example", "opaque", 0, 500_000, 2_000_000).unwrap();
    assert_eq!(fd.nominal_bitrate_bps(), 500_000);
    assert_eq!(fd.data_bitrate_bps(), Some(2_000_000));
    assert_eq!(
        CanChannelBinding::new_fd("FD", "example", "opaque", 0, 500_000, 0),
        Err(CanSetupError::InvalidField("data bitrate"))
    );
    assert!(CanChannelBinding::new_fd("FD", "example", "opaque", 0, 0, 2_000_000).is_err());
}
