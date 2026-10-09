use cansim_application::{
    DeviceCandidate, DeviceDiscovery, DeviceDiscoveryError, UsbDeviceMetadata, discover_devices,
};
use cansim_cli::{CliCommand, parse_arguments, render_device_inventory};

struct FakeDiscovery(Vec<DeviceCandidate>);
impl DeviceDiscovery for FakeDiscovery {
    fn provider_key(&self) -> &'static str {
        "test-provider"
    }
    fn discover(&self) -> Result<Vec<DeviceCandidate>, DeviceDiscoveryError> {
        Ok(self.0.clone())
    }
}

#[test]
fn listing_grammar_does_not_accept_connection_or_transmit_options() {
    assert_eq!(
        parse_arguments(&["devices".into(), "serial".into()]),
        Ok(CliCommand::ListSerialDevices)
    );
    for tokens in [
        vec!["devices"],
        vec!["devices", "vector"],
        vec!["devices", "serial", "--port", "COM3"],
        vec!["devices", "serial", "--arm"],
    ] {
        let arguments: Vec<_> = tokens.into_iter().map(str::to_owned).collect();
        assert!(
            parse_arguments(&arguments).is_err(),
            "invalid grammar: {arguments:?}"
        );
    }
}

#[test]
fn rendering_distinguishes_candidates_from_confirmed_gateways_and_escapes_metadata() {
    let inventory = discover_devices(&FakeDiscovery(vec![
        DeviceCandidate::new(
            "port\nFORGED\u{1b}[31m",
            Some(UsbDeviceMetadata {
                vendor_id: 0x10c4,
                product_id: 0xea60,
                serial_number: None,
                manufacturer: Some("vendor\rFORGED".into()),
                product: Some("UART\nFORGED".into()),
            }),
        ),
        DeviceCandidate::new("non-usb", None),
    ]))
    .unwrap();
    let output = render_device_inventory(&inventory);
    assert!(output.contains("provider: test-provider"));
    assert!(output.contains("candidates: 2"));
    assert!(output.contains("gateway identity and CAN capabilities: unverified"));
    assert!(output.contains("serial ports opened: none"));
    assert!(output.contains("10C4:EA60"));
    assert!(output.contains("serial number: not reported"));
    assert!(output.contains("USB metadata: not reported"));
    assert!(output.contains(r"port\nFORGED\u{1b}[31m"));
    assert!(!output.contains('\u{1b}'));
    assert!(!output.contains('\r'));
    assert!(!output.lines().any(|line| line.starts_with("FORGED")));
}

#[test]
fn successful_empty_listing_has_an_explicit_no_candidates_message() {
    let inventory = discover_devices(&FakeDiscovery(vec![])).unwrap();
    let output = render_device_inventory(&inventory);
    assert!(output.contains("No device candidates reported by this provider."));
    assert!(output.contains("candidates: 0"));
}
