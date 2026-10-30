//! Passive ARXML interpretation of a bounded virtual snapshot.
//!
//! An imported channel is explicitly bound to the fixed motor virtual bus;
//! its name is a definition identity, not independently observed bus evidence.

use cansim_definition::{
    FrameDecodeOutcome,
    arxml::{ArxmlDefinition, import_arxml},
};
use sha2::{Digest, Sha256};

use crate::{MotorWorkspaceObservation, VirtualAutomationSnapshot};

/// Prepared outside the owner lock, then installed only after identity checks.
#[derive(Debug, Clone)]
pub struct PreparedVirtualArxml {
    pub(crate) definition: ArxmlDefinition,
    pub(crate) digest: String,
}

pub fn prepare_virtual_arxml(source: &str) -> Result<PreparedVirtualArxml, String> {
    let definition = import_arxml(source).map_err(|error| error.to_string())?;
    let digest = Sha256::digest(source.as_bytes());
    let digest = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(PreparedVirtualArxml { definition, digest })
}

/// Read-only interpretation of one bounded source, independent of any run.
/// The digest identifies the exact input bytes; it is not a durable binding ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlMatrix {
    pub profile: String,
    pub source_digest: String,
    pub channel: ArxmlMatrixChannel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlMatrixChannel {
    pub name: String,
    pub path: String,
    pub messages: Vec<ArxmlMatrixMessage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlMatrixMessage {
    pub name: String,
    pub identifier: u32,
    pub payload_length: u8,
    /// Expected frame form from the imported triggering, independent of length.
    pub frame_form: String,
    pub signals: Vec<ArxmlMatrixSignal>,
}

/// Layout and representable encoding range, not an imported validity range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlMatrixSignal {
    pub name: String,
    pub start_bit: u8,
    pub bit_length: u8,
    pub encoding: String,
    pub raw_minimum: u64,
    pub raw_maximum: u64,
    /// Explicit labels supplied for individual raw points, not a validity list.
    pub named_values: Vec<ArxmlMatrixNamedValue>,
    /// The exact supported linear conversion, if present; not a validity range.
    pub conversion: Option<ArxmlMatrixConversion>,
}

/// Integer coefficients for `(offset + factor * raw) / denominator`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlMatrixConversion {
    pub offset_numerator: i64,
    pub factor_numerator: i64,
    pub denominator: u64,
    pub unit: Option<String>,
}

/// One imported label for an explicit raw value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlMatrixNamedValue {
    pub raw_value: u64,
    pub label: String,
}

/// Parses and inspects the existing strict ARXML profile without a workspace.
pub fn inspect_arxml_matrix(source: &str) -> Result<ArxmlMatrix, String> {
    let prepared = prepare_virtual_arxml(source)?;
    // The strict parser accepts exactly one CAN channel.
    let channel = &prepared.definition.channels()[0];
    Ok(ArxmlMatrix {
        profile: "cansim-arxml-can-v1".into(),
        source_digest: prepared.digest,
        channel: ArxmlMatrixChannel {
            name: channel.name().into(),
            path: channel.path().into(),
            messages: channel
                .messages()
                .iter()
                .map(|message| ArxmlMatrixMessage {
                    name: message.name().into(),
                    identifier: message.identifier(),
                    payload_length: message.payload_length(),
                    frame_form: match message.frame_form() {
                        cansim_core::CanFrameForm::ClassicData => "classic_data",
                        cansim_core::CanFrameForm::FdData => "fd_data",
                        cansim_core::CanFrameForm::ClassicRemote => {
                            unreachable!("ARXML data profile excludes remote frames")
                        }
                    }
                    .into(),
                    signals: message
                        .signals()
                        .iter()
                        .map(|signal| ArxmlMatrixSignal {
                            name: signal.name().into(),
                            start_bit: signal.start_bit(),
                            bit_length: signal.bit_length(),
                            encoding: "unsigned-little-endian".into(),
                            raw_minimum: 0,
                            raw_maximum: (1_u64 << signal.bit_length()) - 1,
                            named_values: signal
                                .labels()
                                .iter()
                                .map(|(raw_value, label)| ArxmlMatrixNamedValue {
                                    raw_value: *raw_value,
                                    label: label.clone(),
                                })
                                .collect(),
                            conversion: signal.conversion().map(|value| ArxmlMatrixConversion {
                                offset_numerator: value.offset_numerator(),
                                factor_numerator: value.factor_numerator(),
                                denominator: value.denominator(),
                                unit: value.unit().map(str::to_owned),
                            }),
                        })
                        .collect(),
                })
                .collect(),
        },
    })
}

/// Selection revision is independent of virtual run revision; neither one
/// silently advances the other. An empty digest means no current-run binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlSelectionInfo {
    pub revision: u64,
    pub digest: Option<String>,
    pub channel_path: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ArxmlBinding {
    pub(crate) token: u64,
    pub(crate) definition: PreparedVirtualArxml,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlTraceRow {
    pub source: MotorWorkspaceObservation,
    pub decode: FrameDecodeOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlTraceProjection {
    pub instance_id: String,
    pub session_token: u64,
    pub session_revision: u64,
    pub selection_revision: u64,
    pub definition_digest: String,
    pub channel_path: String,
    pub virtual_time_ns: u64,
    pub omitted_observations: usize,
    pub rows: Vec<ArxmlTraceRow>,
}

pub(crate) fn project(
    snapshot: VirtualAutomationSnapshot,
    binding: &ArxmlBinding,
    selection_revision: u64,
) -> ArxmlTraceProjection {
    let rows = snapshot
        .state
        .observations
        .into_iter()
        .map(|source| ArxmlTraceRow {
            decode: binding
                .definition
                .definition
                .decode(source.observation.frame()),
            source,
        })
        .collect();
    ArxmlTraceProjection {
        instance_id: snapshot.instance_id,
        session_token: snapshot.token,
        session_revision: snapshot.revision,
        selection_revision,
        definition_digest: binding.definition.digest.clone(),
        channel_path: binding.definition.definition.channels()[0].path().into(),
        virtual_time_ns: snapshot.state.virtual_time_ns,
        omitted_observations: snapshot.state.omitted_observations,
        rows,
    }
}
