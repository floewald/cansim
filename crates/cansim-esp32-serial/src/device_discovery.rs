//! Passive OS enumeration, separate from the explicit-port gateway transports.

use cansim_application::{
    DeviceCandidate, DeviceDiscovery, DeviceDiscoveryError, UsbDeviceMetadata,
};
use serialport::{SerialPortInfo, SerialPortType};

/// Lists serial candidates using OS metadata. It neither opens ports nor sends
/// a firmware probe; USB-UART descriptors cannot distinguish gateway from ECU.
#[derive(Debug, Default)]
pub struct SerialDeviceDiscovery;

impl DeviceDiscovery for SerialDeviceDiscovery {
    fn provider_key(&self) -> &'static str {
        "serial"
    }

    fn discover(&self) -> Result<Vec<DeviceCandidate>, DeviceDiscoveryError> {
        // Keep serialport default features disabled: its libudev branch can
        // open serial8250 ports to probe them. Recheck on dependency changes.
        enumerate_with(serialport::available_ports)
    }
}

fn enumerate_with(
    enumerate: impl FnOnce() -> serialport::Result<Vec<SerialPortInfo>> + std::panic::UnwindSafe,
) -> Result<Vec<DeviceCandidate>, DeviceDiscoveryError> {
    // Pinned Linux enumeration expects readable sysfs. Contain that library
    // panic here in unwind builds, without mutating global panic hooks or
    // presenting unavailable enumeration as a successful empty inventory.
    let ports = std::panic::catch_unwind(enumerate)
        .map_err(|_| DeviceDiscoveryError::BackendUnavailable {
            detail: "serial metadata enumeration panicked".into(),
        })?
        .map_err(|error| DeviceDiscoveryError::BackendUnavailable {
            detail: error.to_string(),
        })?;
    Ok(ports
        .into_iter()
        .map(|port| {
            let usb = match port.port_type {
                SerialPortType::UsbPort(info) => Some(UsbDeviceMetadata {
                    vendor_id: info.vid,
                    product_id: info.pid,
                    serial_number: info.serial_number,
                    manufacturer: info.manufacturer,
                    product: info.product,
                }),
                _ => None,
            };
            DeviceCandidate::new(port.port_name, usb)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serialport::{Error, ErrorKind, SerialPortInfo, SerialPortType, UsbPortInfo};

    #[test]
    fn serial_device_discovery_preserves_usb_metadata_and_unknown_ports_without_guessing_roles() {
        let devices = enumerate_with(|| {
            Ok(vec![
                SerialPortInfo {
                    port_name: "port-a".into(),
                    port_type: SerialPortType::UsbPort(UsbPortInfo {
                        vid: 0x10c4,
                        pid: 0xea60,
                        serial_number: Some("shared".into()),
                        manufacturer: None,
                        product: Some("UART".into()),
                    }),
                },
                SerialPortInfo {
                    port_name: "port-b".into(),
                    port_type: SerialPortType::Unknown,
                },
                SerialPortInfo {
                    port_name: "port-c".into(),
                    port_type: SerialPortType::BluetoothPort,
                },
                SerialPortInfo {
                    port_name: "port-d".into(),
                    port_type: SerialPortType::PciPort,
                },
            ])
        })
        .unwrap();
        assert_eq!(devices.len(), 4);
        assert_eq!(devices[0].endpoint(), "port-a");
        assert_eq!(devices[0].usb().unwrap().vendor_id, 0x10c4);
        assert_eq!(devices[0].usb().unwrap().product_id, 0xea60);
        assert_eq!(
            devices[0].usb().unwrap().serial_number.as_deref(),
            Some("shared")
        );
        assert_eq!(devices[0].usb().unwrap().manufacturer, None);
        assert_eq!(devices[0].usb().unwrap().product.as_deref(), Some("UART"));
        assert!(devices[1..].iter().all(|device| device.usb().is_none()));
    }

    #[test]
    fn serial_device_discovery_empty_error_and_library_panic_are_distinct() {
        assert!(enumerate_with(|| Ok(vec![])).unwrap().is_empty());
        let failure = enumerate_with(|| Err(Error::new(ErrorKind::Unknown, "enumeration failed")));
        assert!(matches!(
            failure,
            Err(DeviceDiscoveryError::BackendUnavailable { .. })
        ));
        // serialport's non-libudev Linux enumeration currently expects sysfs
        // to be readable. A missing directory must not crash the workbench or
        // look like no devices are attached. No global panic hook is changed.
        let panic = enumerate_with(|| panic!("missing sysfs metadata"));
        assert!(matches!(
            panic,
            Err(DeviceDiscoveryError::BackendUnavailable { .. })
        ));
    }
}
