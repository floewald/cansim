//! Device listing is not protocol negotiation or permission to open hardware.
//! Provider endpoints are opaque; their names and USB metadata cannot establish
//! firmware, CAN capability, ECU roles or a permanent reconnect identity.

use std::collections::BTreeSet;
use std::fmt;

/// Fixed application admission bound, not an OS enumeration completeness claim.
pub const MAX_DISCOVERED_DEVICES: usize = 256;

/// USB metadata reported by the OS, not an authenticated device identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsbDeviceMetadata {
    pub vendor_id: u16,
    pub product_id: u16,
    pub serial_number: Option<String>,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
}

/// One possible endpoint. Presence does not prove it can be opened or speaks CAN.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCandidate {
    endpoint: String,
    usb: Option<UsbDeviceMetadata>,
}

impl DeviceCandidate {
    /// Constructs a provider candidate; admission is checked by discovery.
    pub fn new(endpoint: impl Into<String>, usb: Option<UsbDeviceMetadata>) -> Self {
        Self {
            endpoint: endpoint.into(),
            usb,
        }
    }

    /// Exact provider locator; not a persistent physical device ID.
    #[must_use]
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    #[must_use]
    pub const fn usb(&self) -> Option<&UsbDeviceMetadata> {
        self.usb.as_ref()
    }
}

/// Small inward-owned port. It deliberately exposes no open/probe/configure/TX.
pub trait DeviceDiscovery {
    /// Provider namespace used with each opaque endpoint, not an adapter ID.
    fn provider_key(&self) -> &'static str;
    fn discover(&self) -> Result<Vec<DeviceCandidate>, DeviceDiscoveryError>;
}

/// Validated single-provider snapshot. No provider handles are retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInventory {
    provider: &'static str,
    devices: Vec<DeviceCandidate>,
}

impl DeviceInventory {
    #[must_use]
    pub const fn provider_key(&self) -> &'static str {
        self.provider
    }

    #[must_use]
    pub fn devices(&self) -> &[DeviceCandidate] {
        &self.devices
    }
}

/// Refusal is explicit: an unavailable or ambiguous list is not an empty list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceDiscoveryError {
    BackendUnavailable { detail: String },
    InvalidProviderKey,
    InvalidEndpoint,
    DuplicateEndpoint { endpoint: String },
    CapacityExceeded { maximum: usize, reported: usize },
}

impl fmt::Display for DeviceDiscoveryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BackendUnavailable { detail } => {
                write!(formatter, "device provider unavailable: {detail:?}")
            }
            Self::InvalidProviderKey => write!(formatter, "device provider key is blank"),
            Self::InvalidEndpoint => write!(formatter, "device endpoint is blank"),
            Self::DuplicateEndpoint { endpoint } => write!(
                formatter,
                "device provider reported an ambiguous duplicate endpoint: {endpoint:?}"
            ),
            Self::CapacityExceeded { maximum, reported } => write!(
                formatter,
                "device inventory refused {reported} candidates (maximum {maximum}); no truncated list returned"
            ),
        }
    }
}

impl std::error::Error for DeviceDiscoveryError {}

/// Lists once, validates and sorts without selecting, matching or opening a device.
pub fn discover_devices(
    provider: &impl DeviceDiscovery,
) -> Result<DeviceInventory, DeviceDiscoveryError> {
    let key = provider.provider_key();
    if key.trim().is_empty() {
        return Err(DeviceDiscoveryError::InvalidProviderKey);
    }
    let mut devices = provider.discover()?;
    if devices.len() > MAX_DISCOVERED_DEVICES {
        return Err(DeviceDiscoveryError::CapacityExceeded {
            maximum: MAX_DISCOVERED_DEVICES,
            reported: devices.len(),
        });
    }
    let mut endpoints = BTreeSet::new();
    for device in &devices {
        if device.endpoint.trim().is_empty() {
            return Err(DeviceDiscoveryError::InvalidEndpoint);
        }
        // USB serial numbers may be absent or duplicated. Only exact endpoint
        // collisions within this provider snapshot make selection ambiguous.
        if !endpoints.insert(device.endpoint()) {
            return Err(DeviceDiscoveryError::DuplicateEndpoint {
                endpoint: device.endpoint.clone(),
            });
        }
    }
    devices.sort_by(|left, right| left.endpoint.cmp(&right.endpoint));
    Ok(DeviceInventory {
        provider: key,
        devices,
    })
}
