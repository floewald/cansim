use cansim_application::{CanChannelBinding, CanHardwareSetup, CanSetupError};
use cansim_esp32_serial::{ESP32_GUARDED_SETUP_PROVIDER, Esp32GuardedSetupProvider};

#[test]
fn esp_backend_limits_are_not_a_device_capability_or_an_open_operation() {
    let policy = Esp32GuardedSetupProvider;
    let mut setup = CanHardwareSetup::default();
    let row = |channel, rate| {
        CanChannelBinding::new(
            "CAN",
            ESP32_GUARDED_SETUP_PROVIDER,
            "not-an-openable-port",
            channel,
            rate,
        )
        .unwrap()
    };
    for row in [row(1, 500_000), row(0, 250_000)] {
        assert_eq!(
            setup.set(0, row, &[&policy]),
            Err(CanSetupError::UnsupportedProfile)
        );
        assert_eq!(setup.revision(), 0);
    }
    setup.set(0, row(0, 500_000), &[&policy]).unwrap();
    assert_eq!(
        setup.resolve(1, "CAN", &[&policy]).unwrap().endpoint(),
        "not-an-openable-port"
    );
}
