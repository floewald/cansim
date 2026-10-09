//! Passive DBC projection for the fixed `motor-v1` virtual observation lane.
//!
//! It deliberately owns neither a file picker nor a workspace import. The
//! embedded Cansim fixture is parsed into a bounded derived view while the raw
//! [`MotorTraceObservation`] remains the evidence and source of provenance.

use std::error::Error;
use std::fmt;

use cansim_definition::{
    DbcImportError, DecodedMessage, DefinitionBundle, FrameDecodeOutcome, StructuralRejection,
    import_dbc,
};
use cansim_motor_v1::MotorScenario;

use crate::{
    MotorTraceCursor, MotorTraceObservation, MotorTracePage, MotorTraceQuery, query_motor_v1_trace,
};

/// Stable identity for this Cansim-owned, embedded definition revision.
///
/// It is intentionally not a general file hash or workspace import identity;
/// F4/F7 decide those later. It lets this tracer distinguish its samples from
/// fixture-local interpretations and gives the future chart a stable key.
pub const MOTOR_V1_COMMAND_DBC_REVISION: &str = "cansim.motor-v1-command.dbc:v0";

const MOTOR_V1_COMMAND_DBC: &str = include_str!("../../../fixtures/dbc/motor-v1-command-v0.dbc");

/// One catalog entry that a workbench can offer for selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorDbcSignalCatalogEntry {
    definition_revision: &'static str,
    message_name: String,
    signal_name: String,
    unit: String,
}

impl MotorDbcSignalCatalogEntry {
    /// Returns the exact definition revision that owns this signal identity.
    #[must_use]
    pub const fn definition_revision(&self) -> &'static str {
        self.definition_revision
    }

    /// Returns the imported message name.
    #[must_use]
    pub fn message_name(&self) -> &str {
        &self.message_name
    }

    /// Returns the imported signal name.
    #[must_use]
    pub fn signal_name(&self) -> &str {
        &self.signal_name
    }

    /// Returns the imported engineering unit.
    #[must_use]
    pub fn unit(&self) -> &str {
        &self.unit
    }
}

/// One bounded raw observation plus its DBC-derived outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorDbcTraceObservation {
    source: MotorTraceObservation,
    definition_revision: &'static str,
    decode: MotorDbcTraceDecode,
}

impl MotorDbcTraceObservation {
    /// Returns the original immutable raw-observation envelope and its source
    /// sequence/time. This projection never replaces it.
    #[must_use]
    pub fn source(&self) -> &MotorTraceObservation {
        &self.source
    }

    /// Returns this sample set's fixed included-definition revision.
    #[must_use]
    pub const fn definition_revision(&self) -> &'static str {
        self.definition_revision
    }

    /// Returns the complete DBC outcome for the source frame.
    #[must_use]
    pub const fn decode(&self) -> &MotorDbcTraceDecode {
        &self.decode
    }
}

/// DBC outcome retained beside every raw trace row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotorDbcTraceDecode {
    /// No message in the included standard Classic-CAN profile matched.
    NoMatchingMessage,
    /// A matching numeric standard identifier could not be decoded because its
    /// form or exact payload length differs from the profile.
    StructuralRejection {
        /// Matching imported message name.
        message_name: String,
        /// Exact structural reason from the pure definition decoder.
        reason: StructuralRejection,
    },
    /// Imported message and signal samples decoded from immutable raw bytes.
    Decoded(DecodedMessage),
}

/// Bounded page of raw-linked DBC projection results.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorDbcTracePage {
    observations: Vec<MotorDbcTraceObservation>,
    signal_catalog: Vec<MotorDbcSignalCatalogEntry>,
    definition_revision: &'static str,
    next_cursor: MotorTraceCursor,
    has_more: bool,
}

impl MotorDbcTracePage {
    /// Returns raw-linked outcomes in original source journal order.
    #[must_use]
    pub fn observations(&self) -> &[MotorDbcTraceObservation] {
        &self.observations
    }

    /// Returns the selectable signals declared by the included profile.
    #[must_use]
    pub fn signal_catalog(&self) -> &[MotorDbcSignalCatalogEntry] {
        &self.signal_catalog
    }

    /// Returns the definition revision used for every sample in this page.
    #[must_use]
    pub const fn definition_revision(&self) -> &'static str {
        self.definition_revision
    }

    /// Returns the raw-trace continuation cursor after this page.
    #[must_use]
    pub const fn next_cursor(&self) -> MotorTraceCursor {
        self.next_cursor
    }

    /// Returns whether later raw observations existed at read time.
    #[must_use]
    pub const fn has_more(&self) -> bool {
        self.has_more
    }
}

/// Failure while constructing the fixed embedded DBC projection.
#[derive(Debug)]
pub enum MotorDbcTraceError {
    /// The checked-in Cansim-owned profile stopped satisfying its own parser.
    EmbeddedProfile(DbcImportError),
}

impl fmt::Display for MotorDbcTraceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmbeddedProfile(error) => {
                write!(formatter, "embedded motor-v1 DBC invalid: {error}")
            }
        }
    }
}

impl Error for MotorDbcTraceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::EmbeddedProfile(error) => Some(error),
        }
    }
}

/// Reads one bounded raw trace page and derives signal samples from the
/// included DBC profile. It is passive: it does not advance the motor scenario,
/// mutate a frame, persist results, or authorize transmission.
pub fn query_motor_v1_dbc_trace(
    scenario: &MotorScenario,
    query: MotorTraceQuery,
) -> Result<MotorDbcTracePage, MotorDbcTraceError> {
    let definition = embedded_motor_v1_definition()?;
    let raw_page = query_motor_v1_trace(scenario, query);
    Ok(project_page(raw_page, &definition))
}

fn project_page(raw_page: MotorTracePage, definition: &DefinitionBundle) -> MotorDbcTracePage {
    let observations = raw_page
        .observations()
        .iter()
        .cloned()
        .map(|source| MotorDbcTraceObservation {
            decode: projection_outcome(definition.decode(source.frame())),
            source,
            definition_revision: MOTOR_V1_COMMAND_DBC_REVISION,
        })
        .collect();
    let signal_catalog = motor_v1_signal_catalog(definition);

    MotorDbcTracePage {
        observations,
        signal_catalog,
        definition_revision: MOTOR_V1_COMMAND_DBC_REVISION,
        next_cursor: raw_page.next_cursor(),
        has_more: raw_page.has_more(),
    }
}

// The project and trace must share the same imported source and declaration
// order; an independently maintained UI catalog could advertise absent signals.
pub(crate) fn embedded_motor_v1_definition() -> Result<DefinitionBundle, MotorDbcTraceError> {
    import_dbc(MOTOR_V1_COMMAND_DBC).map_err(MotorDbcTraceError::EmbeddedProfile)
}

pub(crate) fn motor_v1_signal_catalog(
    definition: &DefinitionBundle,
) -> Vec<MotorDbcSignalCatalogEntry> {
    definition
        .messages()
        .iter()
        .flat_map(|message| {
            message
                .signals()
                .iter()
                .map(move |signal| MotorDbcSignalCatalogEntry {
                    definition_revision: MOTOR_V1_COMMAND_DBC_REVISION,
                    message_name: message.name().to_owned(),
                    signal_name: signal.name().to_owned(),
                    unit: signal.unit().to_owned(),
                })
        })
        .collect()
}

fn projection_outcome(outcome: FrameDecodeOutcome) -> MotorDbcTraceDecode {
    match outcome {
        FrameDecodeOutcome::NoMatchingMessage => MotorDbcTraceDecode::NoMatchingMessage,
        FrameDecodeOutcome::Rejected {
            message_name,
            reason,
        } => MotorDbcTraceDecode::StructuralRejection {
            message_name,
            reason,
        },
        FrameDecodeOutcome::Decoded(message) => MotorDbcTraceDecode::Decoded(message),
    }
}
