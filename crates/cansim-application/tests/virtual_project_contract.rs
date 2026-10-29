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
