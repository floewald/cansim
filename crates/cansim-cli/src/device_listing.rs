use std::fmt::Write;

use cansim_application::DeviceInventory;

/// Human-readable read-only listing. Externally reported strings are quoted
/// and escaped rather than allowed to inject terminal controls or fake rows.
#[must_use]
pub fn render_device_inventory(inventory: &DeviceInventory) -> String {
    let mut output = format!(
        "Cansim device candidates\nprovider: {}\ncandidates: {}\nserial ports opened: none\ngateway identity and CAN capabilities: unverified\nNo automatic selection, probe, configuration or CAN transmission.\n",
        inventory.provider_key(),
        inventory.devices().len(),
    );
    if inventory.devices().is_empty() {
        output.push_str("No device candidates reported by this provider.\n");
    }
    for device in inventory.devices() {
        let _ = writeln!(output, "endpoint: {:?}", device.endpoint());
        if let Some(usb) = device.usb() {
            let _ = writeln!(
                output,
                "  USB VID:PID: {:04X}:{:04X}",
                usb.vendor_id, usb.product_id
            );
            let _ = writeln!(
                output,
                "  serial number: {}",
                reported(usb.serial_number.as_deref())
            );
            let _ = writeln!(
                output,
                "  manufacturer: {}",
                reported(usb.manufacturer.as_deref())
            );
            let _ = writeln!(output, "  product: {}", reported(usb.product.as_deref()));
        } else {
            output.push_str("  USB metadata: not reported\n");
        }
    }
    output
}

fn reported(value: Option<&str>) -> String {
    value.map_or_else(|| "not reported".to_owned(), |value| format!("{value:?}"))
}
