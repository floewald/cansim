//! Read-only matrix inspection has no dependency on the virtual run owner.

const FD_EXAMPLE: &str = include_str!("../../../../examples/arxml/virtual-fd-probe.arxml");
const EXAMPLE: &str = include_str!("../../../../examples/arxml/virtual-servo.arxml");

fn inspect_source(source: Option<&str>) -> Result<serde_json::Value, String> {
    let matrix = cansim_application::inspect_arxml_matrix(source.unwrap_or(EXAMPLE))?;
    Ok(serde_json::json!({
        "profile": matrix.profile,
        "sourceDigest": matrix.source_digest,
        "channel": {
            "name": matrix.channel.name,
            "path": matrix.channel.path,
            "messages": matrix.channel.messages.into_iter().map(|message| serde_json::json!({
                "name": message.name, "identifier": message.identifier, "payloadLength": message.payload_length, "frameForm": message.frame_form,
                "signals": message.signals.into_iter().map(|signal| serde_json::json!({
                    "name": signal.name, "startBit": signal.start_bit, "bitLength": signal.bit_length,
                    "encoding": signal.encoding, "rawMinimum": signal.raw_minimum, "rawMaximum": signal.raw_maximum,
                    "conversion": signal.conversion.map(|conversion| serde_json::json!({
                        "offsetNumerator": conversion.offset_numerator.to_string(),
                        "factorNumerator": conversion.factor_numerator.to_string(),
                        "denominator": conversion.denominator.to_string(),
                        "unit": conversion.unit
                    })),
                    "namedValues": signal.named_values.into_iter().map(|value| serde_json::json!({
                        "rawValue": value.raw_value, "label": value.label
                    })).collect::<Vec<_>>()
                })).collect::<Vec<_>>()
            })).collect::<Vec<_>>()
        }
    }))
}

#[tauri::command]
pub(crate) async fn inspect_servo_arxml_matrix(
    source: Option<String>,
) -> Result<serde_json::Value, String> {
    // Parsing may be slow on a loaded host; do not block the native UI thread.
    tauri::async_runtime::spawn_blocking(move || inspect_source(source.as_deref()))
        .await
        .map_err(|error| format!("Matrix inspection worker failed: {error}"))?
}

#[tauri::command]
pub(crate) async fn inspect_virtual_fd_example_matrix() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(|| inspect_source(Some(FD_EXAMPLE)))
        .await
        .map_err(|error| format!("Matrix inspection worker failed: {error}"))?
}

#[cfg(test)]
mod tests {
    #[test]
    fn wide_fd_file_keeps_absolute_signal_position_in_the_desktop_projection() {
        let source = include_str!("../../../../examples/arxml/wide-fd-matrix.arxml");
        let matrix = super::inspect_source(Some(source)).unwrap();
        let expected: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/wide-fd-matrix-explorer.json"
        ))
        .unwrap();
        assert_eq!(matrix, expected);
        let message = &matrix["channel"]["messages"][0];
        assert_eq!(message["payloadLength"], 64);
        assert_eq!(message["frameForm"], "fd_data");
        assert_eq!(message["signals"][0]["startBit"], 496);
    }

    #[test]
    fn bundled_matrix_is_the_frontend_contract_fixture() {
        let actual = super::inspect_source(None).unwrap();
        let expected: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/matrix-explorer.json"))
                .unwrap();
        assert_eq!(actual, expected);
        let fd = super::inspect_source(Some(super::FD_EXAMPLE)).unwrap();
        let expected_fd: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/fd-matrix-explorer.json"))
                .unwrap();
        assert_eq!(fd, expected_fd);
        assert_eq!(
            fd["sourceDigest"],
            cansim_application::virtual_fd_arxml_demo()
                .unwrap()
                .definition_digest
        );
        assert_eq!(fd["channel"]["messages"][0]["frameForm"], "fd_data");
        assert_eq!(
            actual["channel"]["messages"][0]["frameForm"],
            "classic_data"
        );
        assert!(super::inspect_source(Some("not ARXML")).is_err());
        let with_bom = format!("\u{feff}{}", super::EXAMPLE);
        let bom_matrix = super::inspect_source(Some(&with_bom)).unwrap();
        assert_ne!(bom_matrix["sourceDigest"], actual["sourceDigest"]);
        assert_eq!(bom_matrix["channel"], actual["channel"]);
    }
}
