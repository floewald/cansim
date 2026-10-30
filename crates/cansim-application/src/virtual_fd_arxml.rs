//! A single owned FD observation interpreted by its separate ARXML definition.
use cansim_core::{
    CanEndpointId, CanFdFlags, CanFrame, CanFrameObserved, CanIdentifier, CanJournalPayload,
    CanObservationProvenance, ErrorStateIndicator, VirtualActorId, VirtualCanSession,
    VirtualInstant, VirtualTransmitResult,
};
use cansim_definition::FrameDecodeOutcome;

use crate::{PreparedVirtualArxml, prepare_virtual_arxml};

const NETWORK: CanEndpointId = CanEndpointId::new(1);
const SOURCE: VirtualActorId = VirtualActorId::new(1);
const RECEIVER: VirtualActorId = VirtualActorId::new(2);
const SOURCE_XML: &str = include_str!("../../../examples/arxml/virtual-fd-probe.arxml");

/// One original virtual fact and its separate, source-identified interpretation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualFdArxmlReport {
    pub network_id: &'static str,
    pub source_participant: &'static str,
    pub source_port: &'static str,
    pub definition_digest: String,
    pub channel_path: String,
    pub sequence: u64,
    pub at_ns: u64,
    pub observation: CanFrameObserved,
    pub decode: FrameDecodeOutcome,
}

// Do not relabel an unrelated matching CAN identifier as this fixture source.
fn decode_scoped(
    definition: &PreparedVirtualArxml,
    observation: &CanFrameObserved,
) -> Result<FrameDecodeOutcome, String> {
    if observation.endpoint() != NETWORK
        || observation.provenance() != CanObservationProvenance::VirtualActor(SOURCE)
    {
        return Err("FD probe observation came from another network or source".into());
    }
    Ok(definition.definition.decode(observation.frame()))
}

/// Run one finite, isolated virtual FD emission, then decode its actual journal observation.
pub fn virtual_fd_arxml_demo() -> Result<VirtualFdArxmlReport, String> {
    let definition = prepare_virtual_arxml(SOURCE_XML)?;
    let mut session = VirtualCanSession::new();
    session
        .add_bus(NETWORK)
        .map_err(|error| error.to_string())?;
    session
        .register_receiver(NETWORK, RECEIVER)
        .map_err(|error| error.to_string())?;
    session
        .advance_to(VirtualInstant::from_nanos(1_000_000))
        .map_err(|error| error.to_string())?;
    let mut payload = [0u8; 16];
    payload[10..12].copy_from_slice(&677u16.to_le_bytes());
    let frame = CanFrame::fd_data(
        CanIdentifier::standard(0x321).map_err(|error| error.to_string())?,
        &payload,
        CanFdFlags::new(true, ErrorStateIndicator::ErrorActive),
    )
    .map_err(|error| error.to_string())?;
    let outcome = session
        .transmit(NETWORK, SOURCE, frame)
        .map_err(|error| error.to_string())?;
    if !matches!(outcome, VirtualTransmitResult::Delivered(_)) {
        return Err("FD probe virtual transmission was rejected".into());
    }
    let observations: Vec<_> = session
        .journal()
        .entries()
        .iter()
        .filter_map(|entry| match entry.payload() {
            CanJournalPayload::FrameObserved(observation) => Some((entry, observation)),
            _ => None,
        })
        .collect();
    let [(entry, observation)] = observations.as_slice() else {
        return Err("FD probe requires exactly one original observation".into());
    };
    let decode = decode_scoped(&definition, observation)?;
    Ok(VirtualFdArxmlReport {
        network_id: "can_fd_demo",
        source_participant: "fd_sensor",
        source_port: "can",
        definition_digest: definition.digest.clone(),
        channel_path: definition.definition.channels()[0].path().into(),
        sequence: entry.sequence().value(),
        at_ns: entry.at().as_nanos(),
        observation: (*observation).clone(),
        decode,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_core::CanCapturePoint;

    #[test]
    fn same_fd_frame_from_wrong_network_or_actor_is_not_relabelled() {
        let definition = prepare_virtual_arxml(SOURCE_XML).unwrap();
        let actual = virtual_fd_arxml_demo().unwrap().observation;
        let wrong_network = CanFrameObserved::new(
            CanEndpointId::new(2),
            actual.frame().clone(),
            CanCapturePoint::VirtualBusMonitor,
            CanObservationProvenance::VirtualActor(SOURCE),
            actual.caused_by_tx(),
        );
        let wrong_actor = CanFrameObserved::new(
            NETWORK,
            actual.frame().clone(),
            CanCapturePoint::VirtualBusMonitor,
            CanObservationProvenance::VirtualActor(RECEIVER),
            actual.caused_by_tx(),
        );
        assert!(decode_scoped(&definition, &wrong_network).is_err());
        assert!(decode_scoped(&definition, &wrong_actor).is_err());
        assert!(matches!(
            decode_scoped(&definition, &actual),
            Ok(FrameDecodeOutcome::Decoded(_))
        ));
    }
}
