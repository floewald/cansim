//! Wire-era selection is independent of application authority. Keep metadata
//! raw until typed validation so duplicate fields cannot select a weaker path.

use serde::Deserialize;
use serde_json::{Value, json, value::RawValue};

pub const MODERN_VERSION: &str = "2026-07-28";

#[derive(Deserialize)]
struct Envelope {
    #[serde(default, deserialize_with = "present_raw")]
    _meta: Option<Box<RawValue>>,
}

fn present_raw<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Box<RawValue>>, D::Error> {
    // Explicit null is present, not a request to fall back to legacy mode.
    Box::<RawValue>::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
struct Metadata {
    #[serde(rename = "io.modelcontextprotocol/protocolVersion")]
    version: String,
    #[serde(rename = "io.modelcontextprotocol/clientCapabilities")]
    capabilities: Value,
    #[serde(rename = "io.modelcontextprotocol/clientInfo")]
    client_info: Option<Implementation>,
}

#[derive(Deserialize)]
struct Implementation {
    name: String,
    version: String,
}

pub enum MetadataError {
    Invalid(String),
    Unsupported(String),
}

pub fn is_modern(raw: Option<&RawValue>) -> Result<bool, MetadataError> {
    let envelope: Envelope = serde_json::from_str(raw.map_or("{}", RawValue::get))
        .map_err(|error| MetadataError::Invalid(error.to_string()))?;
    let Some(raw) = envelope._meta else {
        return Ok(false);
    };
    let metadata: Metadata = serde_json::from_str(raw.get())
        .map_err(|error| MetadataError::Invalid(error.to_string()))?;
    if !metadata.capabilities.is_object()
        || metadata.version.len() > 32
        || metadata.client_info.is_some_and(|info| {
            info.name.is_empty()
                || info.name.len() > 128
                || info.version.is_empty()
                || info.version.len() > 128
        })
    {
        return Err(MetadataError::Invalid("invalid request metadata".into()));
    }
    if metadata.version != MODERN_VERSION {
        return Err(MetadataError::Unsupported(metadata.version));
    }
    Ok(true)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModernEmpty {
    _meta: Box<RawValue>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModernToolCall {
    _meta: Box<RawValue>,
    pub name: String,
    #[serde(default = "super::empty_raw")]
    pub arguments: Box<RawValue>,
}

pub fn complete(mut result: Value) -> Value {
    // All implemented methods return objects. This is the protocol envelope,
    // never part of a tool's structuredContent or equivalent text evidence.
    let object = result.as_object_mut().expect("MCP result object");
    object.insert("resultType".into(), json!("complete"));
    object.insert(
        "_meta".into(),
        json!({
            "io.modelcontextprotocol/serverInfo": {
                "name":"cansim-virtual", "version":env!("CARGO_PKG_VERSION")
            }
        }),
    );
    result
}
