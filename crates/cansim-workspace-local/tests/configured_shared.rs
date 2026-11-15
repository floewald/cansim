use cansim_application::{ConfiguredRunOperation, SharedConfiguredRun};
const DOC: &[u8] = include_bytes!("../../../examples/servo-workbench/body-can.bench.json");
#[test]
fn shared_owner_fences_replacements_and_failed_admission() {
    let bench = cansim_workspace_local::parse_servo_workbench_json(DOC).unwrap();
    let mut owner = SharedConfiguredRun::default();
    let empty = owner.scope();
    let run = owner.start(empty.clone(), bench.clone()).unwrap();
    assert!(owner.start(empty.clone(), bench.clone()).is_err());
    let started = owner.scope();
    assert!(
        owner
            .operate(
                started.clone(),
                run,
                ConfiguredRunOperation::Send("missing".into())
            )
            .is_err()
    );
    assert_ne!(owner.scope(), started);
    assert!(
        owner
            .operate(started.clone(), run, ConfiguredRunOperation::Advance(1))
            .is_err()
    );
    owner
        .operate(
            owner.scope(),
            run,
            ConfiguredRunOperation::Send("door_ecu".into()),
        )
        .unwrap();
    let report = owner.report(run).unwrap();
    assert_eq!(report.observations[0].source, "door_ecu");
    let end = owner.stop(owner.scope(), run).unwrap();
    assert!(!end.running);
    let next = owner.start(owner.scope(), bench).unwrap();
    assert_ne!(run, next);
    assert!(owner.stop(owner.scope(), run).is_err());
    assert!(owner.report(next).unwrap().running);
    let foreign = SharedConfiguredRun::default();
    assert!(
        owner
            .operate(foreign.scope(), next, ConfiguredRunOperation::Advance(1))
            .is_err()
    );
}
