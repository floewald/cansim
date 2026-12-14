//! Passive ARXML interpretation of a bounded virtual snapshot.
//!
//! An imported channel is explicitly bound to the fixed motor virtual bus;
//! its name is a definition identity, not independently observed bus evidence.

use cansim_definition::{
    DecodedSignalSample, FrameDecodeOutcome, StructuralRejection,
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
    pub start_bit: u16,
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

/// A latest successfully decoded value linked to its original retained frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlWatchSample {
    pub source: MotorWorkspaceObservation,
    pub sample: DecodedSignalSample,
}

/// A later matching-ID frame that could not be decoded; never a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlWatchRejection {
    pub source: MotorWorkspaceObservation,
    pub reason: StructuralRejection,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlWatchItem {
    pub identifier: u32,
    pub frame_form: cansim_core::CanFrameForm,
    pub message_name: String,
    pub signal_name: String,
    pub sample: Option<ArxmlWatchSample>,
    pub later_rejection: Option<ArxmlWatchRejection>,
}

/// A bounded passive catalogue over one exact run and ARXML selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlWatchProjection {
    pub instance_id: String,
    pub session_token: u64,
    pub session_revision: u64,
    pub selection_revision: u64,
    pub definition_digest: String,
    pub channel_path: String,
    pub virtual_time_ns: u64,
    pub omitted_observations: usize,
    pub items: Vec<ArxmlWatchItem>,
}

pub(crate) fn watch(
    projection: ArxmlTraceProjection,
    binding: &ArxmlBinding,
) -> ArxmlWatchProjection {
    let channel = &binding.definition.definition.channels()[0];
    let mut items = Vec::new();
    for message in channel.messages() {
        for signal in message.signals() {
            let mut sample = None;
            let mut later_rejection = None;
            for row in &projection.rows {
                let frame = row.source.observation.frame();
                if frame.identifier().is_extended()
                    || frame.identifier().raw() != message.identifier()
                {
                    continue;
                }
                match &row.decode {
                    FrameDecodeOutcome::Decoded(decoded)
                        if frame.form() == message.frame_form()
                            && decoded.message_name() == message.name() =>
                    {
                        if let Some(value) = decoded
                            .samples()
                            .iter()
                            .find(|value| value.signal_name() == signal.name())
                        {
                            sample = Some(ArxmlWatchSample {
                                source: row.source.clone(),
                                sample: value.clone(),
                            });
                            later_rejection = None;
                        }
                    }
                    FrameDecodeOutcome::Rejected {
                        message_name,
                        reason,
                    } if message_name == message.name() => {
                        later_rejection = Some(ArxmlWatchRejection {
                            source: row.source.clone(),
                            reason: reason.clone(),
                        });
                    }
                    _ => (),
                }
            }
            items.push(ArxmlWatchItem {
                identifier: message.identifier(),
                frame_form: message.frame_form(),
                message_name: message.name().into(),
                signal_name: signal.name().into(),
                sample,
                later_rejection,
            });
        }
    }
    ArxmlWatchProjection {
        instance_id: projection.instance_id,
        session_token: projection.session_token,
        session_revision: projection.session_revision,
        selection_revision: projection.selection_revision,
        definition_digest: projection.definition_digest,
        channel_path: projection.channel_path,
        virtual_time_ns: projection.virtual_time_ns,
        omitted_observations: projection.omitted_observations,
        items,
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        MotorWorkspaceAction, MotorWorkspaceDefinition, MotorWorkspaceSpec, SharedVirtualWorkspace,
        VirtualAutomationOperation,
    };
    use cansim_core::{
        CanCapturePoint, CanEndpointId, CanFrame, CanFrameObserved, CanIdentifier,
        CanObservationProvenance, VirtualActorId,
    };

    #[test]
    fn later_rejection_is_separate_and_extended_near_miss_cannot_replace_a_value() {
        let definition =
            prepare_virtual_arxml(include_str!("../../../examples/arxml/virtual-servo.arxml"))
                .unwrap();
        let mut owner = SharedVirtualWorkspace::default();
        let workspace = MotorWorkspaceDefinition::validate(MotorWorkspaceSpec {
            version: 1,
            profile: "motor-target-v1".into(),
            mode: "virtual".into(),
            name: "Servo".into(),
            status_period_ms: 100,
            actions: vec![
                MotorWorkspaceAction {
                    id: "low".into(),
                    target_ticks: 400,
                },
                MotorWorkspaceAction {
                    id: "high".into(),
                    target_ticks: 600,
                },
            ],
            panel: None,
            cyclic_command: None,
        })
        .unwrap();
        let ready = owner.open(workspace, Some(0)).unwrap();
        owner
            .install_arxml(ready.token, ready.revision, 0, definition.clone())
            .unwrap();
        let started = owner
            .control(
                ready.token,
                Some(ready.revision),
                VirtualAutomationOperation::Start,
            )
            .unwrap();
        let advanced = owner
            .control(
                ready.token,
                Some(started.revision),
                VirtualAutomationOperation::Advance { delta_ms: 100 },
            )
            .unwrap();
        let binding = ArxmlBinding {
            token: ready.token,
            definition,
        };
        let mut projection = owner.project_arxml().unwrap();
        let original_seq = advanced.state.latest_status.unwrap().raw_sequence;
        let make_row = |frame: CanFrame, seq: u64| ArxmlTraceRow {
            decode: binding.definition.definition.decode(&frame),
            source: MotorWorkspaceObservation {
                sequence: seq,
                at_ns: 200_000_000 + seq,
                observation: CanFrameObserved::new(
                    CanEndpointId::new(2),
                    frame,
                    CanCapturePoint::VirtualBusMonitor,
                    CanObservationProvenance::VirtualActor(VirtualActorId::new(4)),
                    None,
                ),
            },
        };
        projection.rows.push(make_row(
            CanFrame::classic_data(CanIdentifier::standard(0x101).unwrap(), &[0; 7]).unwrap(),
            original_seq + 1,
        ));
        let result = watch(projection.clone(), &binding);
        let item = result
            .items
            .iter()
            .find(|item| item.signal_name == "ModelPosition")
            .unwrap();
        assert_eq!(item.sample.as_ref().unwrap().source.sequence, original_seq);
        let rejection = item.later_rejection.as_ref().unwrap();
        assert_eq!(rejection.source.sequence, original_seq + 1);
        assert!(matches!(
            rejection.reason,
            StructuralRejection::WrongPayloadLength {
                expected: 8,
                actual: 7
            }
        ));
        let mut only_rejected = projection.clone();
        only_rejected
            .rows
            .retain(|row| row.source.sequence != original_seq);
        let result = watch(only_rejected, &binding);
        let item = result
            .items
            .iter()
            .find(|item| item.signal_name == "ModelPosition")
            .unwrap();
        assert!(item.sample.is_none());
        assert_eq!(
            item.later_rejection.as_ref().unwrap().source.sequence,
            original_seq + 1
        );
        let mut wrong_form = projection.clone();
        let flags =
            cansim_core::CanFdFlags::new(false, cansim_core::ErrorStateIndicator::ErrorActive);
        wrong_form.rows.push(make_row(
            CanFrame::fd_data(CanIdentifier::standard(0x101).unwrap(), &[0; 8], flags).unwrap(),
            original_seq + 2,
        ));
        let result = watch(wrong_form, &binding);
        let item = result
            .items
            .iter()
            .find(|item| item.signal_name == "ModelPosition")
            .unwrap();
        assert_eq!(item.sample.as_ref().unwrap().source.sequence, original_seq);
        assert!(matches!(
            item.later_rejection.as_ref().unwrap().reason,
            StructuralRejection::WrongFrameForm {
                expected: cansim_core::CanFrameForm::ClassicData,
                actual: cansim_core::CanFrameForm::FdData
            }
        ));
        // Numerically identical extended IDs do not match the standard-ID definition.
        projection.rows.push(make_row(
            CanFrame::classic_data(CanIdentifier::extended(0x101).unwrap(), &[99; 8]).unwrap(),
            original_seq + 2,
        ));
        let result = watch(projection.clone(), &binding);
        let item = result
            .items
            .iter()
            .find(|item| item.signal_name == "ModelPosition")
            .unwrap();
        assert_eq!(item.sample.as_ref().unwrap().source.sequence, original_seq);
        assert_eq!(
            item.later_rejection.as_ref().unwrap().source.sequence,
            original_seq + 1
        );
        // A later correctly decoded observation supersedes the earlier rejection.
        projection.rows.push(make_row(
            CanFrame::classic_data(
                CanIdentifier::standard(0x101).unwrap(),
                &[20, 0, 0, 0, 0, 0, 0, 0],
            )
            .unwrap(),
            original_seq + 3,
        ));
        let result = watch(projection, &binding);
        let item = result
            .items
            .iter()
            .find(|item| item.signal_name == "ModelPosition")
            .unwrap();
        assert_eq!(item.sample.as_ref().unwrap().sample.raw_value(), 20);
        assert!(item.later_rejection.is_none());
    }
}
