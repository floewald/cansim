use cansim_application::{
    CanProjectConnection, CanProjectNetwork, CanProjectParticipant, CanProjectPort,
    MotorProjectBinding, VirtualMotorProjectRun, VirtualProjectDefinition, VirtualProjectSpec,
};
use cansim_motor_target_v1::decode_motor_status;

fn setup() -> (VirtualProjectDefinition, Vec<MotorProjectBinding>) {
    let names = ["control_a", "motor_a", "monitor_a", "control_b", "motor_b"];
    let spec = VirtualProjectSpec {
        version: 1,
        project_id: "two_motors".into(),
        revision: 1,
        name: "Two motors".into(),
        networks: ["can_a", "can_b"]
            .into_iter()
            .map(|id| CanProjectNetwork {
                id: id.into(),
                fd_enabled: false,
            })
            .collect(),
        participants: names
            .iter()
            .map(|id| CanProjectParticipant {
                id: (*id).into(),
                ports: vec![CanProjectPort { id: "can".into() }],
            })
            .collect(),
        connections: names
            .iter()
            .enumerate()
            .map(|(index, id)| CanProjectConnection {
                participant_id: (*id).into(),
                port_id: "can".into(),
                network_id: if index < 3 { "can_a" } else { "can_b" }.into(),
            })
            .collect(),
    };
    let bind = |controller: &str, motor: &str, target| MotorProjectBinding {
        controller_participant: controller.into(),
        controller_port: "can".into(),
        motor_participant: motor.into(),
        motor_port: "can".into(),
        target_ticks: target,
    };
    (
        VirtualProjectDefinition::validate(spec).unwrap(),
        vec![
            bind("control_a", "motor_a", 600),
            bind("control_b", "motor_b", 0),
        ],
    )
}

#[test]
fn real_motors_share_a_clock_but_not_traffic_and_report_original_observations() {
    let (project, mut bindings) = setup();
    let run = VirtualMotorProjectRun::start(&project, &bindings).unwrap();
    bindings[0].target_ticks = 0;
    let report = run.run().unwrap();
    assert_eq!(report.profile, "motor-target-v1");
    assert_eq!(report.status_period_ms, 100);
    assert_eq!(report.project, *project.spec());
    assert_eq!(
        report.bindings[0].target_ticks, 600,
        "run owns a frozen binding snapshot"
    );
    assert_eq!(report.at_ns, 100_000_000);
    assert_eq!(report.motors[0].position_ticks, 10);
    assert_eq!(report.motors[1].position_ticks, 0);
    assert_eq!(
        report.observations.len(),
        4,
        "two commands and two status observations, regardless of receiver count"
    );
    let status = |network: &str| {
        report
            .observations
            .iter()
            .find(|row| row.network_id == network && row.frame.identifier().raw() == 0x101)
            .unwrap()
    };
    let a = status("can_a");
    let b = status("can_b");
    assert_eq!(a.at_ns, 100_000_000);
    assert_eq!(b.at_ns, 100_000_000);
    assert_eq!(a.source_participant, "motor_a");
    assert_eq!(b.source_participant, "motor_b");
    assert_eq!(
        decode_motor_status(&a.frame)
            .unwrap()
            .target_position_ticks(),
        600
    );
    assert_eq!(
        decode_motor_status(&b.frame)
            .unwrap()
            .target_position_ticks(),
        0
    );
    assert_ne!(a.sequence, b.sequence);

    let (_, mut reverse) = setup();
    reverse[0].target_ticks = 0;
    reverse[1].target_ticks = 600;
    let reversed = VirtualMotorProjectRun::start(&project, &reverse)
        .unwrap()
        .run()
        .unwrap();
    assert_eq!(
        (
            reversed.motors[0].position_ticks,
            reversed.motors[1].position_ticks
        ),
        (0, 10)
    );
}

#[test]
fn rejects_invalid_behavior_bindings_before_constructing_a_run() {
    let (project, bindings) = setup();
    let mut invalid = bindings.clone();
    invalid[0].motor_participant = "missing".into();
    assert!(VirtualMotorProjectRun::start(&project, &invalid).is_err());
    let mut invalid = bindings.clone();
    invalid[0].motor_participant = "motor_b".into();
    assert!(
        VirtualMotorProjectRun::start(&project, &invalid).is_err(),
        "cross-network connection"
    );
    let mut invalid = bindings.clone();
    invalid.push(bindings[0].clone());
    assert!(
        VirtualMotorProjectRun::start(&project, &invalid).is_err(),
        "reused motor/bus"
    );
    let mut same_bus = project.spec().clone();
    same_bus.connections[3].network_id = "can_a".into();
    same_bus.connections[4].network_id = "can_a".into();
    let same_bus = VirtualProjectDefinition::validate(same_bus).unwrap();
    assert!(
        VirtualMotorProjectRun::start(&same_bus, &bindings).is_err(),
        "distinct fixture pairs still cannot share the unaddressed command ID"
    );
    let mut invalid = bindings;
    invalid[0].target_ticks = 1001;
    assert!(VirtualMotorProjectRun::start(&project, &invalid).is_err());
    assert!(VirtualMotorProjectRun::start(&project, &[]).is_err());
}

#[test]
fn validated_motor_project_is_inert_and_starts_a_frozen_isolated_real_run() {
    use cansim_application::VirtualMotorProjectDefinition;
    let (topology, bindings) = setup();
    let mut draft = bindings.clone();
    let definition =
        VirtualMotorProjectDefinition::validate(topology.clone(), draft.clone()).unwrap();
    assert_eq!(definition.project(), &topology);
    assert_eq!(definition.bindings(), bindings);
    // Draft edits after validation cannot change a run's setup or evidence.
    draft[0].target_ticks = 0;
    draft[1].target_ticks = 600;
    let first = definition.start().unwrap().run().unwrap();
    assert_eq!(first.project, *topology.spec());
    assert_eq!(first.bindings, bindings);
    assert_eq!(first.at_ns, 100_000_000);
    assert_eq!(
        (
            first.motors[0].position_ticks,
            first.motors[1].position_ticks
        ),
        (10, 0)
    );
    assert_eq!(
        first.observations.len(),
        4,
        "a monitor does not duplicate raw emissions"
    );
    let swapped = VirtualMotorProjectDefinition::validate(topology, draft)
        .unwrap()
        .start()
        .unwrap()
        .run()
        .unwrap();
    assert_eq!(
        (
            swapped.motors[0].position_ticks,
            swapped.motors[1].position_ticks
        ),
        (0, 10)
    );
    for (network, motor) in [("can_a", "motor_a"), ("can_b", "motor_b")] {
        let status = swapped
            .observations
            .iter()
            .find(|o| o.network_id == network && o.frame.identifier().raw() == 0x101)
            .unwrap();
        assert_eq!(status.source_participant, motor);
        assert_eq!(status.at_ns, 100_000_000);
    }
}

#[test]
fn inert_definition_and_runtime_share_the_same_binding_refusals() {
    use cansim_application::VirtualMotorProjectDefinition;
    let (project, valid) = setup();
    let mut cases = Vec::new();
    cases.push(Vec::new());
    let mut bad = valid.clone();
    bad[0].target_ticks = 1001;
    cases.push(bad);
    let mut bad = valid.clone();
    bad[0].motor_port = "missing".into();
    cases.push(bad);
    let mut bad = valid.clone();
    bad[0].motor_participant = "motor_b".into();
    cases.push(bad);
    let mut bad = valid.clone();
    bad.push(valid[0].clone());
    cases.push(bad);
    let mut bad = valid.clone();
    bad[0].motor_participant = bad[0].controller_participant.clone();
    cases.push(bad);
    let bad = vec![valid[0].clone(); 9];
    cases.push(bad);
    for bindings in cases {
        let inert =
            VirtualMotorProjectDefinition::validate(project.clone(), bindings.clone()).unwrap_err();
        let runtime = match VirtualMotorProjectRun::start(&project, &bindings) {
            Err(error) => error,
            Ok(_) => panic!("unexpected run"),
        };
        assert_eq!(inert, runtime);
    }
}
