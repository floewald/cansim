//! Read-only matrix inspection has no dependency on the virtual run owner.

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
                "name": message.name, "identifier": message.identifier, "payloadLength": message.payload_length,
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

#[cfg(test)]
mod tests {
    #[test]
    fn bundled_matrix_is_the_frontend_contract_fixture() {
        let actual = super::inspect_source(None).unwrap();
        let expected: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/fixtures/matrix-explorer.json"))
                .unwrap();
        assert_eq!(actual, expected);
        assert!(super::inspect_source(Some("not ARXML")).is_err());
        let with_bom = format!("\u{feff}{}", super::EXAMPLE);
        let bom_matrix = super::inspect_source(Some(&with_bom)).unwrap();
        assert_ne!(bom_matrix["sourceDigest"], actual["sourceDigest"]);
        assert_eq!(bom_matrix["channel"], actual["channel"]);
    }
}
