//! Desktop projection of inward-owned discovery, not a gateway/session API.

use cansim_application::{DeviceDiscovery, DeviceDiscoveryError, discover_devices};
use cansim_esp32_serial::SerialDeviceDiscovery;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDeviceInventory {
    provider_key: String,
    candidates: Vec<DesktopDeviceCandidate>,
}

#[derive(Debug, Serialize)]
struct DesktopDeviceCandidate {
    endpoint: String,
    usb: Option<DesktopUsbMetadata>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopUsbMetadata {
    vendor_id: u16,
    product_id: u16,
    serial_number: Option<String>,
    manufacturer: Option<String>,
    product: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DesktopDeviceDiscoveryError {
    kind: &'static str,
    message: String,
}

impl From<DeviceDiscoveryError> for DesktopDeviceDiscoveryError {
    fn from(error: DeviceDiscoveryError) -> Self {
        let kind = match &error {
            DeviceDiscoveryError::BackendUnavailable { .. } => "backendUnavailable",
            DeviceDiscoveryError::InvalidProviderKey => "invalidProviderKey",
            DeviceDiscoveryError::InvalidEndpoint => "invalidEndpoint",
            DeviceDiscoveryError::DuplicateEndpoint { .. } => "duplicateEndpoint",
            DeviceDiscoveryError::CapacityExceeded { .. } => "capacityExceeded",
        };
        Self {
            kind,
            message: error.to_string(),
        }
    }
}

fn inventory_from(
    provider: &impl DeviceDiscovery,
) -> Result<DesktopDeviceInventory, DesktopDeviceDiscoveryError> {
    let inventory = discover_devices(provider)?;
    Ok(DesktopDeviceInventory {
        provider_key: inventory.provider_key().to_owned(),
        candidates: inventory
            .devices()
            .iter()
            .map(|candidate| DesktopDeviceCandidate {
                endpoint: candidate.endpoint().to_owned(),
                usb: candidate.usb().map(|usb| DesktopUsbMetadata {
                    vendor_id: usb.vendor_id,
                    product_id: usb.product_id,
                    serial_number: usb.serial_number.clone(),
                    manufacturer: usb.manufacturer.clone(),
                    product: usb.product.clone(),
                }),
            })
            .collect(),
    })
}

/// The composition root selects the installed provider. This command accepts
/// no endpoint or session handle and cannot connect/configure/arm a gateway.
#[tauri::command]
pub async fn list_serial_device_candidates()
-> Result<DesktopDeviceInventory, DesktopDeviceDiscoveryError> {
    // OS enumeration can block; do not perform it on the window event thread
    // or while holding any live session's mutex.
    tauri::async_runtime::spawn_blocking(|| inventory_from(&SerialDeviceDiscovery))
        .await
        .map_err(|error| DesktopDeviceDiscoveryError {
            kind: "backendUnavailable",
            message: format!("device listing task failed: {error}"),
        })?
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_application::{
        DeviceCandidate, DeviceDiscovery, DeviceDiscoveryError, UsbDeviceMetadata,
    };

    struct Provider(Result<Vec<DeviceCandidate>, DeviceDiscoveryError>);
    impl DeviceDiscovery for Provider {
        fn provider_key(&self) -> &'static str {
            "test-vendor"
        }
        fn discover(&self) -> Result<Vec<DeviceCandidate>, DeviceDiscoveryError> {
            self.0.clone()
        }
    }

    #[test]
    fn desktop_inventory_preserves_provider_and_reported_metadata_without_role_inference() {
        let usb = UsbDeviceMetadata {
            vendor_id: 0x10c4,
            product_id: 0xea60,
            serial_number: Some("shared".into()),
            manufacturer: None,
            product: Some("UART <not CAN proof>".into()),
        };
        let dto = inventory_from(&Provider(Ok(vec![
            DeviceCandidate::new("port-c", None),
            DeviceCandidate::new("port-b", Some(usb.clone())),
            DeviceCandidate::new("port-a", Some(usb)),
        ])))
        .unwrap();
        assert_eq!(dto.provider_key, "test-vendor");
        assert_eq!(dto.candidates.len(), 3);
        assert_eq!(dto.candidates[0].endpoint, "port-a");
        for candidate in &dto.candidates[..2] {
            let metadata = candidate.usb.as_ref().unwrap();
            assert_eq!(metadata.vendor_id, 0x10c4);
            assert_eq!(metadata.product_id, 0xea60);
            assert_eq!(metadata.serial_number.as_deref(), Some("shared"));
            assert_eq!(metadata.manufacturer, None);
            assert_eq!(metadata.product.as_deref(), Some("UART <not CAN proof>"));
        }
        assert!(dto.candidates[2].usb.is_none());
        let absent = inventory_from(&Provider(Ok(vec![DeviceCandidate::new(
            "port",
            Some(UsbDeviceMetadata {
                vendor_id: 1,
                product_id: 2,
                serial_number: None,
                manufacturer: None,
                product: None,
            }),
        )])))
        .unwrap();
        assert!(
            absent.candidates[0]
                .usb
                .as_ref()
                .unwrap()
                .serial_number
                .is_none()
        );
    }

    #[test]
    fn desktop_inventory_empty_is_success_and_failures_keep_their_category() {
        assert!(
            inventory_from(&Provider(Ok(vec![])))
                .unwrap()
                .candidates
                .is_empty()
        );
        for (failure, expected) in [
            (
                DeviceDiscoveryError::BackendUnavailable {
                    detail: "driver absent".into(),
                },
                "backendUnavailable",
            ),
            (
                DeviceDiscoveryError::InvalidProviderKey,
                "invalidProviderKey",
            ),
            (DeviceDiscoveryError::InvalidEndpoint, "invalidEndpoint"),
            (
                DeviceDiscoveryError::DuplicateEndpoint {
                    endpoint: "port".into(),
                },
                "duplicateEndpoint",
            ),
            (
                DeviceDiscoveryError::CapacityExceeded {
                    maximum: 256,
                    reported: 257,
                },
                "capacityExceeded",
            ),
        ] {
            let expected_message = failure.to_string();
            let error = inventory_from(&Provider(Err(failure))).unwrap_err();
            assert_eq!(error.kind, expected);
            assert_eq!(error.message, expected_message);
        }
        // The desktop must go through application validation, not render a
        // provider's oversized/ambiguous result directly as a successful list.
        let ambiguous = inventory_from(&Provider(Ok(vec![
            DeviceCandidate::new("same", None),
            DeviceCandidate::new("same", None),
        ])))
        .unwrap_err();
        assert_eq!(ambiguous.kind, "duplicateEndpoint");
        let oversized = inventory_from(&Provider(Ok((0..257)
            .map(|i| DeviceCandidate::new(i.to_string(), None))
            .collect())))
        .unwrap_err();
        assert_eq!(oversized.kind, "capacityExceeded");
    }
}
