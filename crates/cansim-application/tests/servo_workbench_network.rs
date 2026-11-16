use cansim_application::{
    BenchPlacement, ServoPanelDraft, ServoWorkbenchDefinition, ServoWorkbenchMessage,
    ServoWorkbenchNode, ServoWorkbenchSpec, build_servo_panel,
};
use cansim_core::CanFrameForm;

fn bench() -> ServoWorkbenchSpec {
    let mut placement = Vec::new();
    for id in ["gateway", "controller", "ecu", "tx_B", "scope", "tx_A"] {
        placement.push(BenchPlacement {
            id: id.into(),
            x: 30,
            y: 60,
        });
    }
    ServoWorkbenchSpec {
        version: 2,
        can_mode: cansim_application::ServoWorkbenchCanMode::Classic,
        name: "Door bench".into(),
        network: "Body CAN A".into(),
        controller: "Controller".into(),
        ecu: "Motor ECU".into(),
        gateway: None,
        virtual_cycle_ms: Some(20),
        nodes: vec![
            ServoWorkbenchNode {
                behavior: cansim_application::ServoNodeBehavior::OnDemand,
                id: "tx_A".into(),
                name: "Door ECU".into(),
                message: Some(ServoWorkbenchMessage {
                    can_id: 0x201,
                    data: vec![3, 0x80],
                    fd: None,
                }),
            },
            ServoWorkbenchNode {
                behavior: cansim_application::ServoNodeBehavior::Monitor,
                id: "scope".into(),
                name: "Monitor".into(),
                message: None,
            },
            ServoWorkbenchNode {
                behavior: cansim_application::ServoNodeBehavior::OnDemand,
                id: "tx_B".into(),
                name: "Second ECU".into(),
                message: Some(ServoWorkbenchMessage {
                    can_id: 0x7ff,
                    data: vec![],
                    fd: None,
                }),
            },
        ],
        placement,
        workspace: build_servo_panel(&ServoPanelDraft {
            panel_title: "Test".into(),
            low_label: "Low".into(),
            low_target_ticks: 100,
            high_label: "High".into(),
            high_target_ticks: 800,
        })
        .unwrap(),
    }
}

#[test]
fn isolated_check_observes_only_configured_frames_and_all_peer_mailboxes() {
    let draft = bench();
    let definition = ServoWorkbenchDefinition::validate(draft.clone()).unwrap();
    let report = definition.check_network().unwrap();
    assert_eq!(report, definition.check_network().unwrap());
    assert_eq!(report.network_id, "bench-can");
    assert_eq!(report.network_name, "Body CAN A");
    let facts: Vec<_> = report
        .observations
        .iter()
        .map(|fact| {
            assert_eq!(fact.network_id, "bench-can");
            assert_eq!(fact.source_port, "can");
            assert_eq!(fact.frame.form(), CanFrameForm::ClassicData);
            assert!(!fact.frame.identifier().is_extended());
            (
                fact.source_participant.as_str(),
                fact.sequence,
                fact.at_ns,
                fact.frame.identifier().raw(),
                fact.frame.payload().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        facts,
        [
            ("tx_A", 3, 1_000_000, 0x201, &[3, 0x80][..]),
            ("tx_B", 7, 2_000_000, 0x7ff, &[][..])
        ]
    );
    let received: Vec<_> = report
        .deliveries
        .iter()
        .map(|port| {
            assert_eq!(port.network_id, "bench-can");
            assert_eq!(port.port_id, "can");
            (port.participant_id.as_str(), port.received_frames)
        })
        .collect();
    assert_eq!(
        received,
        [
            ("controller", 2),
            ("ecu", 2),
            ("tx_A", 1),
            ("scope", 2),
            ("tx_B", 1)
        ]
    );

    // Names and tile order never identify a CAN source or select the first transmitter.
    let mut renamed = draft;
    renamed.network = "Renamed CAN".into();
    renamed.nodes[0].name = "Renamed door".into();
    renamed.placement.reverse();
    let checked = ServoWorkbenchDefinition::validate(renamed)
        .unwrap()
        .check_network()
        .unwrap();
    assert_eq!(checked.network_name, "Renamed CAN");
    assert_eq!(report.network_id, checked.network_id);
    assert_eq!(report.observations, checked.observations);
    assert_eq!(report.deliveries, checked.deliveries);
}

#[test]
fn listeners_and_v1_have_zero_traffic_even_with_a_periodic_servo_rehearsal() {
    let mut draft = bench();
    for node in &mut draft.nodes {
        node.message = None;
        node.behavior = cansim_application::ServoNodeBehavior::Monitor;
    }
    let report = ServoWorkbenchDefinition::validate(draft.clone())
        .unwrap()
        .check_network()
        .unwrap();
    assert!(report.observations.is_empty());
    assert_eq!(report.deliveries.len(), 5);
    assert!(
        report
            .deliveries
            .iter()
            .all(|port| port.received_frames == 0)
    );
    draft.version = 1;
    assert!(ServoWorkbenchDefinition::validate(draft.clone()).is_err());
    draft.nodes.clear();
    draft
        .placement
        .retain(|p| ["controller", "ecu", "gateway"].contains(&p.id.as_str()));
    let old = ServoWorkbenchDefinition::validate(draft).unwrap();
    let report = old.check_network().unwrap();
    assert!(report.observations.is_empty());
    assert_eq!(report.deliveries.len(), 2);
    assert_eq!(
        old.virtual_workspace()
            .unwrap()
            .spec()
            .cyclic_command
            .as_ref()
            .unwrap()
            .period_ms,
        20
    );
}
