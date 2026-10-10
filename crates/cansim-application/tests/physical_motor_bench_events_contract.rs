use cansim_application::{
    create_physical_motor_bench_fixture, development_physical_motor_bench_events,
};

#[test]
fn pure_fixture_events_are_identical_to_the_existing_snapshot_hook() {
    let root = std::env::temp_dir().join(format!(
        "cansim-bench-events-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let events = development_physical_motor_bench_events();
    assert_eq!(events.len(), 4);
    assert!(
        !root.exists(),
        "the event producer must not write an intermediate artifact"
    );
    let fixture = create_physical_motor_bench_fixture(&root).unwrap();
    let facts = fixture.analysis().snapshot().facts();
    for (fact, event) in facts.iter().zip(&events) {
        assert_eq!(fact.event(), event);
    }
    assert_eq!(facts.len(), events.len());
    assert_eq!(
        events,
        development_physical_motor_bench_events(),
        "same logical inputs, not wall-clock events"
    );
    std::fs::remove_dir_all(root).unwrap();
}
