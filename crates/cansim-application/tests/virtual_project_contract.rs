use cansim_application::{
    CanProjectConnection, CanProjectNetwork, CanProjectParticipant, CanProjectPort,
    VirtualProjectDefinition, VirtualProjectSpec,
};

fn example() -> VirtualProjectSpec {
    VirtualProjectSpec {
        version: 1,
        project_id: "demo".into(),
        revision: 1,
        name: "Two networks".into(),
        networks: vec![
            CanProjectNetwork {
                id: "can_a".into(),
                fd_enabled: false,
            },
            CanProjectNetwork {
                id: "can_b".into(),
                fd_enabled: true,
            },
        ],
        participants: vec![
            CanProjectParticipant {
                id: "controller".into(),
                ports: vec![CanProjectPort { id: "can".into() }],
            },
            CanProjectParticipant {
                id: "motor".into(),
                ports: vec![CanProjectPort { id: "can".into() }],
            },
            CanProjectParticipant {
                id: "monitor".into(),
                ports: vec![CanProjectPort { id: "can".into() }],
            },
        ],
        connections: vec![
            CanProjectConnection {
                participant_id: "controller".into(),
                port_id: "can".into(),
                network_id: "can_a".into(),
            },
            CanProjectConnection {
                participant_id: "motor".into(),
                port_id: "can".into(),
                network_id: "can_a".into(),
            },
            CanProjectConnection {
                participant_id: "monitor".into(),
                port_id: "can".into(),
                network_id: "can_b".into(),
            },
        ],
    }
}

#[test]
fn validates_bounded_project_and_rejects_bad_topologies() {
    let spec = example();
    let validated = VirtualProjectDefinition::validate(spec.clone()).unwrap();
    assert_eq!(validated.spec(), &spec);
    let mut bad = spec.clone();
    bad.connections[0].network_id = "missing".into();
    assert!(VirtualProjectDefinition::validate(bad).is_err());
    let mut bad = spec.clone();
    bad.connections.push(bad.connections[0].clone());
    assert!(VirtualProjectDefinition::validate(bad).is_err());
    let mut bad = spec.clone();
    bad.networks[1].id = bad.networks[0].id.clone();
    assert!(VirtualProjectDefinition::validate(bad).is_err());
    let mut bad = spec.clone();
    bad.connections.pop();
    assert!(VirtualProjectDefinition::validate(bad).is_err());
    let mut bad = spec.clone();
    bad.version = 2;
    assert!(VirtualProjectDefinition::validate(bad).is_err());
    let mut bad = spec;
    bad.revision = 0;
    assert!(VirtualProjectDefinition::validate(bad).is_err());
}

#[test]
fn project_probe_composes_isolated_networks_and_freezes_its_definition() {
    use cansim_application::VirtualProjectProbe;
    use cansim_core::CanFrameForm;
    let mut draft = example();
    draft.connections[2].network_id = "can_a".into();
    draft.participants.push(CanProjectParticipant {
        id: "sensor".into(),
        ports: vec![CanProjectPort { id: "can".into() }],
    });
    draft.connections.push(CanProjectConnection {
        participant_id: "sensor".into(),
        port_id: "can".into(),
        network_id: "can_b".into(),
    });
    let definition = VirtualProjectDefinition::validate(draft.clone()).unwrap();
    let probe = VirtualProjectProbe::start(&definition).unwrap();
    draft.revision = 2;
    draft.connections[1].network_id = "can_b".into();
    let edited = VirtualProjectDefinition::validate(draft).unwrap();
    let report = probe.run().unwrap();
    assert_eq!(report.project_revision, 1);
    assert_eq!(edited.spec().revision, 2);
    assert_eq!(
        report.observations.len(),
        3,
        "two networks plus FD on the explicitly enabled one"
    );
    assert_eq!(
        report
            .observations
            .iter()
            .map(|v| v.network_id.as_str())
            .collect::<Vec<_>>(),
        ["can_a", "can_b", "can_b"]
    );
    assert_eq!(
        report
            .observations
            .iter()
            .map(|v| v.frame.form())
            .collect::<Vec<_>>(),
        [
            CanFrameForm::ClassicData,
            CanFrameForm::ClassicData,
            CanFrameForm::FdData
        ]
    );
    assert_eq!(
        report
            .observations
            .iter()
            .map(|v| v.sequence)
            .collect::<Vec<_>>(),
        [3, 7, 11]
    );
    assert_eq!(
        report
            .observations
            .iter()
            .map(|v| v.at_ns)
            .collect::<Vec<_>>(),
        [1_000_000, 2_000_000, 3_000_000]
    );
    let counts = |id: &str| {
        report
            .deliveries
            .iter()
            .find(|v| v.participant_id == id)
            .unwrap()
            .received_frames
    };
    assert_eq!(counts("controller"), 0);
    assert_eq!(counts("motor"), 1);
    assert_eq!(counts("monitor"), 1);
    assert_eq!(
        counts("sensor"),
        0,
        "a sender must not receive its own frames or traffic from another bus"
    );
}

#[test]
fn project_probe_reports_empty_network_without_inventing_traffic() {
    use cansim_application::VirtualProjectProbe;
    let mut draft = example();
    draft.networks.push(CanProjectNetwork {
        id: "unused".into(),
        fd_enabled: true,
    });
    let project = VirtualProjectDefinition::validate(draft).unwrap();
    let report = VirtualProjectProbe::start(&project).unwrap().run().unwrap();
    assert_eq!(report.empty_networks, ["unused"]);
    assert!(
        report
            .observations
            .iter()
            .all(|item| item.network_id != "unused")
    );
}

#[test]
fn participant_with_two_ports_receives_fd_only_on_its_connected_network() {
    use cansim_application::VirtualProjectProbe;
    let mut draft = example();
    draft.participants[0]
        .ports
        .push(CanProjectPort { id: "aux".into() });
    draft.connections.push(CanProjectConnection {
        participant_id: "controller".into(),
        port_id: "aux".into(),
        network_id: "can_b".into(),
    });
    let project = VirtualProjectDefinition::validate(draft).unwrap();
    let report = VirtualProjectProbe::start(&project).unwrap().run().unwrap();
    let received = |port: &str| {
        report
            .deliveries
            .iter()
            .find(|item| item.participant_id == "controller" && item.port_id == port)
            .unwrap()
            .received_frames
    };
    assert_eq!(received("can"), 0, "the first port is the sender on CAN A");
    assert_eq!(
        received("aux"),
        2,
        "the separate CAN B port receives its Classic and FD frames"
    );
    assert_eq!(report.observations.len(), 3);
}
