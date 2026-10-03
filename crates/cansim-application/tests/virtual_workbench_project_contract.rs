use cansim_application::{
    MOTOR_DEMO_DURATION_NANOS, MOTOR_V1_COMMAND_DBC_REVISION, MotorDbcTraceDecode, MotorDemoPreset,
    MotorDemoSession, MotorTraceQuery, VirtualWorkbenchSessionState, WorkbenchBusId,
    WorkbenchBusKind, WorkbenchDefinitionId, WorkbenchNodeId, WorkbenchNodeKind,
};
use cansim_core::{
    CanCapturePoint, CanEndpointId, CanFrameForm, CanObservationProvenance, VirtualActorId,
    VirtualInstant,
};
use cansim_motor_v1::{
    MOTOR_COMMAND_ID, MOTOR_STATUS_FD_ID, MOTOR_V1_CONTROLLER_ACTOR, MOTOR_V1_ENDPOINT,
    MOTOR_V1_MOTOR_ACTOR,
};

#[test]
fn fixed_topology_uses_fixture_composition_and_matches_raw_observation_scope() {
    let session = MotorDemoSession::start(MotorDemoPreset::Forward).unwrap();
    let project = session.project_snapshot().unwrap();
    assert_eq!(project.fixture_name(), "motor-v1");
    assert_eq!(project.buses().len(), 1);
    assert_eq!(project.nodes().len(), 2);
    assert_eq!(project.definitions().len(), 1);

    let bus_id = WorkbenchBusId::new(MOTOR_V1_ENDPOINT);
    let bus = project.bus(bus_id).unwrap();
    assert_eq!(bus.kind(), WorkbenchBusKind::VirtualLogicalCan);
    assert_eq!(bus.id().endpoint(), MOTOR_V1_ENDPOINT);
    // Logical delivery exercises these forms but models no physical bitrate.
    assert_eq!(
        bus.exercised_frame_forms(),
        [CanFrameForm::ClassicData, CanFrameForm::FdData]
    );
    assert_eq!(bus.nominal_bitrate_bps(), None);
    let controller = project
        .node(WorkbenchNodeId::new(MOTOR_V1_CONTROLLER_ACTOR))
        .unwrap();
    let motor = project
        .node(WorkbenchNodeId::new(MOTOR_V1_MOTOR_ACTOR))
        .unwrap();
    assert_eq!(controller.kind(), WorkbenchNodeKind::VirtualController);
    assert_eq!(motor.kind(), WorkbenchNodeKind::SimulatedEcu);
    assert_eq!(controller.bus_id(), bus_id);
    assert_eq!(motor.bus_id(), bus_id);

    let raw = session.query_trace(MotorTraceQuery::first(16).unwrap());
    let mut saw_classic_controller = false;
    let mut saw_fd_motor = false;
    for observation in raw.observations() {
        assert_eq!(observation.raw().endpoint(), bus.id().endpoint());
        assert_eq!(
            observation.raw().capture_point(),
            CanCapturePoint::VirtualBusMonitor
        );
        let CanObservationProvenance::VirtualActor(actor) = observation.raw().provenance() else {
            panic!("the fixed virtual project must not advertise physical sources");
        };
        let node = project.node(WorkbenchNodeId::new(actor)).unwrap();
        assert_eq!(node.bus_id(), bus_id);
        if node.kind() == WorkbenchNodeKind::VirtualController {
            assert_eq!(observation.frame().identifier().raw(), MOTOR_COMMAND_ID);
            assert_eq!(observation.frame().form(), CanFrameForm::ClassicData);
            saw_classic_controller = true;
        } else {
            assert_eq!(observation.frame().identifier().raw(), MOTOR_STATUS_FD_ID);
            assert_eq!(observation.frame().form(), CanFrameForm::FdData);
            saw_fd_motor = true;
        }
    }
    // An empty/controller-only trace must not vacuously corroborate the topology.
    assert!(saw_classic_controller && saw_fd_motor);
}

#[test]
fn embedded_definition_catalog_matches_existing_projection_and_cannot_claim_fd_position() {
    let session = MotorDemoSession::start(MotorDemoPreset::Forward).unwrap();
    let project = session.project_snapshot().unwrap();
    let definition = project
        .definition(&WorkbenchDefinitionId::new(MOTOR_V1_COMMAND_DBC_REVISION))
        .unwrap();
    let dbc = session
        .query_dbc_trace(MotorTraceQuery::first(16).unwrap())
        .unwrap();
    assert_eq!(definition.id().revision(), dbc.definition_revision());
    assert_eq!(definition.bus_id(), project.buses()[0].id());
    assert_eq!(
        definition.supported_frame_forms(),
        [CanFrameForm::ClassicData]
    );
    assert_eq!(definition.signal_catalog(), dbc.signal_catalog());
    assert_eq!(
        definition
            .signal_catalog()
            .iter()
            .map(|signal| signal.signal_name())
            .collect::<Vec<_>>(),
        ["Enabled", "Direction", "SpeedPercent"]
    );
    assert!(
        definition
            .signal_catalog()
            .iter()
            .all(|signal| signal.message_name() == "MotorCommand")
    );
    assert!(matches!(
        dbc.observations()[0].decode(),
        MotorDbcTraceDecode::Decoded(_)
    ));
    assert!(
        dbc.observations()
            .iter()
            .skip(1)
            .all(|row| matches!(row.decode(), MotorDbcTraceDecode::NoMatchingMessage))
    );
}

#[test]
fn unknown_typed_selections_return_none_without_substituting_fixed_objects() {
    let session = MotorDemoSession::start(MotorDemoPreset::Forward).unwrap();
    let project = session.project_snapshot().unwrap();
    assert!(
        project
            .bus(WorkbenchBusId::new(CanEndpointId::new(99)))
            .is_none()
    );
    assert!(
        project
            .node(WorkbenchNodeId::new(VirtualActorId::new(99)))
            .is_none()
    );
    assert!(
        project
            .definition(&WorkbenchDefinitionId::new("unknown-definition"))
            .is_none()
    );
    // A similarly named physical fixture is not an alias for this FD-capable one.
    assert!(
        project
            .definition(&WorkbenchDefinitionId::new("motor-target-v1"))
            .is_none()
    );
}

#[test]
fn repeated_reads_preserve_completed_time_plant_journal_head_and_paging_for_both_presets() {
    for preset in [
        MotorDemoPreset::Forward,
        MotorDemoPreset::ForwardStopReverse,
    ] {
        let session = MotorDemoSession::start(preset).unwrap();
        let independently_completed = MotorDemoSession::start(preset).unwrap();
        let summary_before = session.summary();
        let report_before = session.report().unwrap();
        let raw_before = session.query_trace(MotorTraceQuery::first(4).unwrap());
        let continuation = MotorTraceQuery::after(raw_before.next_cursor(), 4).unwrap();
        let raw_next_before = session.query_trace(continuation);
        let dbc_before = session
            .query_dbc_trace(MotorTraceQuery::first(4).unwrap())
            .unwrap();

        let first = session.project_snapshot().unwrap();
        let second = session.project_snapshot().unwrap();
        assert_eq!(first, second);
        assert_eq!(first, independently_completed.project_snapshot().unwrap());
        assert_eq!(first.preset(), preset);
        assert_eq!(
            first.session_state(),
            VirtualWorkbenchSessionState::PresetCompleted
        );
        assert_eq!(
            first.virtual_time(),
            VirtualInstant::from_nanos(MOTOR_DEMO_DURATION_NANOS)
        );
        assert_eq!(first.final_motor_state(), summary_before.final_state());
        assert_eq!(session.summary(), summary_before);
        assert_eq!(session.report().unwrap(), report_before);
        assert_eq!(
            session.query_trace(MotorTraceQuery::first(4).unwrap()),
            raw_before
        );
        assert_eq!(session.query_trace(continuation), raw_next_before);
        assert_eq!(
            session
                .query_dbc_trace(MotorTraceQuery::first(4).unwrap())
                .unwrap(),
            dbc_before
        );
    }
}
