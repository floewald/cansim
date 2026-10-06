use std::cell::Cell;

use cansim_application::{
    DeviceCandidate, DeviceDiscovery, DeviceDiscoveryError, MAX_DISCOVERED_DEVICES,
    UsbDeviceMetadata, discover_devices,
};

struct Inventory {
    provider: &'static str,
    result: Result<Vec<DeviceCandidate>, DeviceDiscoveryError>,
    calls: Cell<usize>,
}

impl DeviceDiscovery for Inventory {
    fn provider_key(&self) -> &'static str {
        self.provider
    }

    fn discover(&self) -> Result<Vec<DeviceCandidate>, DeviceDiscoveryError> {
        self.calls.set(self.calls.get() + 1);
        self.result.clone()
    }
}

fn inventory(provider: &'static str, devices: Vec<DeviceCandidate>) -> Inventory {
    Inventory {
        provider,
        result: Ok(devices),
        calls: Cell::new(0),
    }
}

fn usb(serial_number: Option<&str>) -> UsbDeviceMetadata {
    UsbDeviceMetadata {
        vendor_id: 0x10c4,
        product_id: 0xea60,
        serial_number: serial_number.map(str::to_owned),
        manufacturer: None,
        product: Some("USB UART".into()),
    }
}

#[test]
fn provider_neutral_inventory_preserves_candidates_and_sorts_exact_endpoints() {
    for provider in ["serial", "test-vendor-sdk"] {
        let source = inventory(
            provider,
            vec![
                DeviceCandidate::new("endpoint-b", None),
                DeviceCandidate::new("endpoint-a", Some(usb(None))),
            ],
        );
        let report = discover_devices(&source).unwrap();
        assert_eq!(report.provider_key(), provider);
        assert_eq!(report.devices()[0].endpoint(), "endpoint-a");
        assert_eq!(report.devices()[0].usb(), Some(&usb(None)));
        assert_eq!(report.devices()[1].endpoint(), "endpoint-b");
        assert_eq!(report.devices()[1].usb(), None);
        assert_eq!(source.calls.get(), 1);
    }
}

#[test]
fn usb_serial_is_reported_metadata_not_a_unique_role_or_reconnect_key() {
    // Two USB-UART chips can share a serial number. Never collapse distinct
    // endpoints or use this value to choose gateway versus ECU.
    let source = inventory(
        "serial",
        vec![
            DeviceCandidate::new("port-1", Some(usb(Some("same")))),
            DeviceCandidate::new("port-2", Some(usb(Some("same")))),
            DeviceCandidate::new("port-3", Some(usb(None))),
        ],
    );
    let report = discover_devices(&source).unwrap();
    assert_eq!(report.devices().len(), 3);
    assert_eq!(report.devices()[2].usb().unwrap().serial_number, None);
    let changed = discover_devices(&inventory(
        "serial",
        vec![DeviceCandidate::new("port-new", Some(usb(Some("same"))))],
    ))
    .unwrap();
    assert_eq!(changed.devices().len(), 1);
    assert_eq!(changed.devices()[0].endpoint(), "port-new");
    assert_eq!(
        report.devices()[0].endpoint(),
        "port-1",
        "prior snapshot is unchanged"
    );
}

#[test]
fn empty_inventory_is_not_a_failed_provider() {
    assert!(
        discover_devices(&inventory("serial", vec![]))
            .unwrap()
            .devices()
            .is_empty()
    );
    let failure = DeviceDiscoveryError::BackendUnavailable {
        detail: "driver unavailable".into(),
    };
    let source = Inventory {
        provider: "serial",
        result: Err(failure.clone()),
        calls: Cell::new(0),
    };
    assert_eq!(discover_devices(&source), Err(failure));
    assert_eq!(source.calls.get(), 1, "no automatic retry");
}

#[test]
fn exact_capacity_is_accepted_and_overflow_is_not_truncated_success() {
    let mut devices: Vec<_> = (0..MAX_DISCOVERED_DEVICES)
        .map(|index| DeviceCandidate::new(format!("port-{index}"), None))
        .collect();
    assert_eq!(
        discover_devices(&inventory("serial", devices.clone()))
            .unwrap()
            .devices()
            .len(),
        MAX_DISCOVERED_DEVICES
    );
    devices.push(DeviceCandidate::new("another-port", None));
    assert_eq!(
        discover_devices(&inventory("serial", devices)),
        Err(DeviceDiscoveryError::CapacityExceeded {
            maximum: MAX_DISCOVERED_DEVICES,
            reported: MAX_DISCOVERED_DEVICES + 1,
        })
    );
}

#[test]
fn ambiguous_or_blank_endpoints_and_blank_provider_are_rejected() {
    assert_eq!(
        discover_devices(&inventory("serial", vec![DeviceCandidate::new("  ", None)])),
        Err(DeviceDiscoveryError::InvalidEndpoint)
    );
    assert_eq!(
        discover_devices(&inventory(
            "serial",
            vec![
                DeviceCandidate::new("same-port", None),
                DeviceCandidate::new("same-port", Some(usb(None))),
            ]
        )),
        Err(DeviceDiscoveryError::DuplicateEndpoint {
            endpoint: "same-port".into()
        })
    );
    assert_eq!(
        discover_devices(&inventory("", vec![])),
        Err(DeviceDiscoveryError::InvalidProviderKey)
    );
}
