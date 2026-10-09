//! Serialization only: counts/grouping/virtual age come from the application.
use cansim_application::VirtualLatestMessageSnapshot;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DesktopLatestMessages {
    reference_nanos: String,
    journal_head: Option<String>,
    total_observations: String,
    omitted_observations: String,
    rows: Vec<DesktopLatestMessage>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopLatestMessage {
    endpoint: String,
    identifier: String,
    identifier_format: &'static str,
    form: String,
    dlc: u8,
    requested_dlc: Option<u8>,
    bit_rate_switch: Option<bool>,
    error_state_indicator: Option<String>,
    payload: Vec<u8>,
    has_payload: bool,
    observed_count: String,
    latest_sequence: String,
    observed_at_nanos: String,
    age_nanos: String,
    capture_point: String,
    provenance: String,
    caused_by_tx: Option<String>,
}

pub(super) fn desktop_latest_messages(
    snapshot: VirtualLatestMessageSnapshot,
) -> DesktopLatestMessages {
    DesktopLatestMessages {
        reference_nanos: snapshot.reference_at().as_nanos().to_string(),
        journal_head: snapshot
            .journal_head()
            .map(|sequence| sequence.value().to_string()),
        total_observations: snapshot.total_observations().to_string(),
        omitted_observations: snapshot.omitted_observations().to_string(),
        rows: snapshot
            .rows()
            .iter()
            .map(|row| {
                let observation = row.latest_observation();
                let frame = observation.frame();
                DesktopLatestMessage {
                    endpoint: row.key().endpoint().value().to_string(),
                    identifier: format!("0x{:03x}", frame.identifier().raw()),
                    identifier_format: if frame.identifier().is_standard() {
                        "standard (11-bit)"
                    } else {
                        "extended (29-bit)"
                    },
                    form: format!("{:?}", frame.form()),
                    dlc: frame.data_length_code(),
                    requested_dlc: frame.requested_dlc().map(|dlc| dlc.value()),
                    bit_rate_switch: frame.fd_flags().map(|flags| flags.bit_rate_switch()),
                    error_state_indicator: frame
                        .fd_flags()
                        .map(|flags| format!("{:?}", flags.error_state_indicator())),
                    payload: frame.payload().map_or_else(Vec::new, ToOwned::to_owned),
                    has_payload: frame.payload().is_some(),
                    observed_count: row.observed_count().to_string(),
                    latest_sequence: row.latest_sequence().value().to_string(),
                    observed_at_nanos: row.observed_at().as_nanos().to_string(),
                    age_nanos: row.age().as_nanos().to_string(),
                    capture_point: format!("{:?}", observation.capture_point()),
                    provenance: format!("{:?}", observation.provenance()),
                    caused_by_tx: observation.caused_by_tx().map(|id| id.value().to_string()),
                }
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_application::query_virtual_latest_messages;
    use cansim_core::{
        CanEndpointId, CanFdFlags, CanFrame, CanIdentifier, ClassicDlc, ErrorStateIndicator,
        VirtualActorId, VirtualCanSession, VirtualInstant,
    };

    #[test]
    fn raw_forms_flags_and_exact_integer_time_survive_serialization() {
        let mut session = VirtualCanSession::new();
        let endpoint = CanEndpointId::new(7);
        session.add_bus(endpoint).unwrap();
        let at = VirtualInstant::from_nanos(9_007_199_254_740_992);
        session.advance_to(at).unwrap();
        let id = CanIdentifier::standard(0x123).unwrap();
        for frame in [
            CanFrame::classic_data(id, &[1]).unwrap(),
            CanFrame::classic_data(CanIdentifier::extended(0x123).unwrap(), &[2]).unwrap(),
            CanFrame::classic_remote(id, ClassicDlc::new(4).unwrap()),
            CanFrame::fd_data(
                id,
                &[7; 12],
                CanFdFlags::new(true, ErrorStateIndicator::ErrorPassive),
            )
            .unwrap(),
        ] {
            session
                .transmit(endpoint, VirtualActorId::new(2), frame)
                .unwrap();
        }
        let snapshot = query_virtual_latest_messages(
            session.journal(),
            VirtualInstant::from_nanos(at.as_nanos() + 1),
            128,
        )
        .unwrap();
        let dto = serde_json::to_value(desktop_latest_messages(snapshot)).unwrap();
        assert_eq!(dto["referenceNanos"], "9007199254740993");
        assert_eq!(dto["totalObservations"], "4");
        assert_eq!(dto["journalHead"], "16");
        let rows = dto["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0]["form"], "FdData");
        assert_eq!(rows[0]["dlc"], 9);
        assert_eq!(rows[0]["bitRateSwitch"], true);
        assert_eq!(rows[0]["errorStateIndicator"], "ErrorPassive");
        assert_eq!(rows[0]["payload"].as_array().unwrap().len(), 12);
        assert_eq!(rows[0]["observedAtNanos"], "9007199254740992");
        assert_eq!(rows[0]["ageNanos"], "1");
        assert_eq!(rows[0]["endpoint"], "7");
        assert_eq!(rows[0]["latestSequence"], "15");
        assert_eq!(rows[1]["hasPayload"], false);
        assert_eq!(rows[1]["requestedDlc"], 4);
        assert!(rows[1]["bitRateSwitch"].is_null());
        assert_eq!(rows[2]["identifierFormat"], "extended (29-bit)");
        assert_eq!(rows[3]["identifierFormat"], "standard (11-bit)");
    }
}
