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
