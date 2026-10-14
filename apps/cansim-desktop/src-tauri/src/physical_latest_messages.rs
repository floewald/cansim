//! Serialization only; grouping/counts and stable references belong inward.
use cansim_application::LivePhysicalLatestMessages;
use cansim_physical::PhysicalHistorySource;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DesktopPhysicalLatestMessages {
    feed_id: String,
    source_label: &'static str,
    retained_facts: String,
    retained_observations: String,
    excluded_observations: String,
    evicted_facts: String,
    rows: Vec<DesktopPhysicalLatestMessage>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopPhysicalLatestMessage {
    adapter: String,
    channel: String,
    boot: String,
    configuration: String,
    identifier: String,
    identifier_format: &'static str,
    form: String,
    capture_point: String,
    dlc: u8,
    requested_dlc: Option<u8>,
    bit_rate_switch: Option<bool>,
    error_state_indicator: Option<String>,
    payload: Vec<u8>,
    has_payload: bool,
    retained_observed_count: String,
    raw_sequence: String,
    device_time_us: String,
    host_received_at_us: String,
    timestamp_provenance: String,
}

pub(super) fn desktop_physical_latest_messages(
    snapshot: LivePhysicalLatestMessages,
) -> DesktopPhysicalLatestMessages {
    DesktopPhysicalLatestMessages {
        feed_id: snapshot.feed.value().to_string(),
        source_label: match snapshot.source {
            PhysicalHistorySource::FakeGatewayTest { .. } => "Fake gateway test — not hardware",
            PhysicalHistorySource::LiveEsp32Gateway { .. } => {
                "Selected ESP32 gateway · receive evidence"
            }
        },
        retained_facts: snapshot.retained_facts.to_string(),
        retained_observations: snapshot.retained_observations.to_string(),
        excluded_observations: snapshot.excluded_observations.to_string(),
        evicted_facts: snapshot.evicted_facts.to_string(),
        rows: snapshot
            .rows
            .iter()
            .map(|row| {
                let observed = &row.latest_observation;
                let frame = observed.frame();
                let metadata = observed.metadata();
                DesktopPhysicalLatestMessage {
                    adapter: row.key.scope.adapter().value().to_string(),
                    channel: row.key.scope.channel().value().to_string(),
                    boot: row.key.scope.boot().value().to_string(),
                    configuration: row.key.scope.configuration().value().to_string(),
                    identifier: format!("0x{:03x}", frame.identifier().raw()),
                    identifier_format: if frame.identifier().is_standard() {
                        "standard (11-bit)"
                    } else {
                        "extended (29-bit)"
                    },
                    form: format!("{:?}", frame.form()),
                    capture_point: format!("{:?}", observed.capture_point()),
                    dlc: frame.data_length_code(),
                    requested_dlc: frame.requested_dlc().map(|dlc| dlc.value()),
                    bit_rate_switch: frame.fd_flags().map(|flags| flags.bit_rate_switch()),
                    error_state_indicator: frame
                        .fd_flags()
                        .map(|flags| format!("{:?}", flags.error_state_indicator())),
                    payload: frame.payload().map_or_else(Vec::new, ToOwned::to_owned),
                    has_payload: frame.payload().is_some(),
                    retained_observed_count: row.retained_observed_count.to_string(),
                    raw_sequence: row.reference.sequence().value().to_string(),
                    device_time_us: metadata.device_timestamp().time().value().to_string(),
                    host_received_at_us: metadata.host_received_at().value().to_string(),
                    timestamp_provenance: format!("{:?}", metadata.device_timestamp().provenance()),
                }
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_application::LivePhysicalFeed;
    use cansim_core::{
        AdapterId, CanCapturePoint, CanFdFlags, CanFrame, CanIdentifier, ClassicDlc,
        ErrorStateIndicator,
    };
    use cansim_physical::{
        DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence,
        HostReceiptTimeUs, PhysicalCanFrameObserved, PhysicalChannelId, PhysicalConfigEpoch,
        PhysicalEventMetadata, PhysicalGatewayEvent, PhysicalHistorySource, PhysicalTimeUs,
    };

    #[test]
    fn physical_monitor_dto_preserves_typed_identity_and_exact_integer_evidence() {
        let mut feed = LivePhysicalFeed::new(
            PhysicalHistorySource::FakeGatewayTest {
                adapter: AdapterId::new(1),
                channel: PhysicalChannelId::new(0),
            },
            8,
        )
        .unwrap();
        let id = CanIdentifier::standard(0x101).unwrap();
        for (index, frame) in [
            CanFrame::classic_data(id, &[1]).unwrap(),
            CanFrame::classic_data(CanIdentifier::extended(0x101).unwrap(), &[2]).unwrap(),
            CanFrame::classic_remote(id, ClassicDlc::new(4).unwrap()),
            CanFrame::fd_data(
                id,
                &[7; 12],
                CanFdFlags::new(true, ErrorStateIndicator::ErrorPassive),
            )
            .unwrap(),
        ]
        .into_iter()
        .enumerate()
        {
            let metadata = PhysicalEventMetadata::new(
                AdapterId::new(1),
                PhysicalChannelId::new(0),
                GatewayBootId::new(9_007_199_254_740_993),
                PhysicalConfigEpoch::new(3),
                GatewayStreamSequence::new(index as u64),
                DeviceTimestamp::new(
                    PhysicalTimeUs::new(9_007_199_254_740_993),
                    DeviceTimestampProvenance::SoftwareReceive,
                ),
                HostReceiptTimeUs::new(9_007_199_254_740_992),
            );
            feed.publish(PhysicalGatewayEvent::CanFrameObserved(
                PhysicalCanFrameObserved::new(metadata, CanCapturePoint::AdapterBusCapture, frame)
                    .unwrap(),
            ))
            .unwrap();
        }
        let dto = serde_json::to_value(desktop_physical_latest_messages(
            feed.latest_messages(128).unwrap(),
        ))
        .unwrap();
        assert_eq!(dto["retainedObservations"], "4");
        assert_eq!(dto["retainedFacts"], "4");
        assert_eq!(dto["evictedFacts"], "0");
        assert!(dto["sourceLabel"].as_str().unwrap().contains("Fake"));
        let rows = dto["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0]["form"], "FdData");
        assert_eq!(rows[0]["dlc"], 9);
        assert_eq!(rows[0]["bitRateSwitch"], true);
        assert_eq!(rows[0]["errorStateIndicator"], "ErrorPassive");
        assert_eq!(rows[0]["deviceTimeUs"], "9007199254740993");
        assert_eq!(rows[0]["hostReceivedAtUs"], "9007199254740992");
        assert_eq!(rows[0]["boot"], "9007199254740993");
        assert_eq!(rows[0]["configuration"], "3");
        assert_eq!(rows[0]["timestampProvenance"], "SoftwareReceive");
        assert_eq!(rows[0]["rawSequence"], "4");
        assert_eq!(rows[1]["requestedDlc"], 4);
        assert_eq!(rows[1]["hasPayload"], false);
        assert_eq!(rows[2]["identifierFormat"], "extended (29-bit)");
        assert_eq!(rows[3]["identifierFormat"], "standard (11-bit)");
        assert_eq!(rows[0]["adapter"], "1");
        assert_eq!(rows[0]["channel"], "0");
        assert_eq!(rows[0]["capturePoint"], "AdapterBusCapture");
    }
}
