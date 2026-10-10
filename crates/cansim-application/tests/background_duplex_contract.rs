use cansim_application::*;
use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier};
use cansim_physical::*;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

const ADAPTER: AdapterId = AdapterId::new(1);
const CHANNEL: PhysicalChannelId = PhysicalChannelId::new(0);
enum Step {
    Batch(Vec<MotorH2Intake>),
    Gate(mpsc::SyncSender<()>, mpsc::Receiver<Vec<MotorH2Intake>>),
    Fail,
    Panic,
}
struct ScriptPort {
    input: mpsc::Receiver<Step>,
    calls: mpsc::Sender<String>,
    polls: Arc<AtomicUsize>,
    closed: Arc<AtomicBool>,
    write_error: bool,
    write_panic: bool,
}
impl Drop for ScriptPort {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::Release);
    }
}
impl PhysicalMotorH2ControlPort for ScriptPort {
    type Error = &'static str;
    fn begin_arm(&mut self, id: GatewayRequestId) -> Result<(), Self::Error> {
        self.calls.send(format!("arm:{}", id.value())).unwrap();
        assert!(!self.write_panic, "injected dispatch panic");
        if self.write_error {
            Err("uncertain write")
        } else {
            Ok(())
        }
    }
    fn move_to(&mut self, id: GatewayRequestId, _: StagedMotorTarget) -> Result<(), Self::Error> {
        self.calls.send(format!("move:{}", id.value())).unwrap();
        Ok(())
    }
    fn begin_disarm(&mut self, id: GatewayRequestId) -> Result<(), Self::Error> {
        self.calls.send(format!("disarm:{}", id.value())).unwrap();
        Ok(())
    }
}
impl MotorH2DuplexPort for ScriptPort {
    fn poll(&mut self, _: HostReceiptTimeUs) -> Result<Vec<MotorH2Intake>, String> {
        self.polls.fetch_add(1, Ordering::Release);
        match self.input.recv_timeout(Duration::from_millis(10)) {
            Ok(Step::Batch(batch)) => Ok(batch),
            // A deliberate test-only barrier establishes ordering, not a claim
            // that a real bounded USB read can be interrupted by cancellation.
            Ok(Step::Gate(entered, release)) => {
                entered.send(()).unwrap();
                Ok(release.recv_timeout(Duration::from_secs(5)).unwrap())
            }
            Ok(Step::Fail) => Err("transport unavailable".into()),
            Ok(Step::Panic) => panic!("injected poll panic"),
            Err(_) => Ok(vec![]),
        }
    }
}
struct Rig {
    owner: BackgroundMotorH2Owner,
    handle: MotorH2ConnectionHandle,
    input: mpsc::Sender<Step>,
    calls: mpsc::Receiver<String>,
    polls: Arc<AtomicUsize>,
    closed: Arc<AtomicBool>,
    registry: ConnectionReservationRegistry,
}
fn rig(mailbox: usize, write_error: bool) -> Rig {
    rig_mode(mailbox, if write_error { 1 } else { 0 })
}
fn rig_mode(mailbox: usize, mode: u8) -> Rig {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let reservation = registry
        .claim(
            ConnectionReservationTarget::ExclusiveFallback,
            "duplex-test",
        )
        .unwrap();
    let (input, rx) = mpsc::channel();
    let (calls, crx) = mpsc::channel();
    let polls = Arc::new(AtomicUsize::new(0));
    let closed = Arc::new(AtomicBool::new(false));
    let port = ScriptPort {
        input: rx,
        calls,
        polls: polls.clone(),
        closed: closed.clone(),
        write_error: mode == 1,
        write_panic: mode == 2,
    };
    let owner = BackgroundMotorH2Owner::start(
        PhysicalHistorySource::FakeGatewayTest {
            adapter: ADAPTER,
            channel: CHANNEL,
        },
        1,
        1,
        mailbox,
        reservation,
        || Ok(port),
    )
    .unwrap();
    let handle = owner.handle();
    Rig {
        owner,
        handle,
        input,
        calls: crx,
        polls,
        closed,
        registry,
    }
}
fn until(mut predicate: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !predicate() {
        assert!(Instant::now() < deadline, "synchronized progress timed out");
        std::thread::yield_now();
    }
}
fn gate(rig: &Rig) -> mpsc::SyncSender<Vec<MotorH2Intake>> {
    let (entered, erx) = mpsc::sync_channel(0);
    let (release, rrx) = mpsc::sync_channel(0);
    rig.input.send(Step::Gate(entered, rrx)).unwrap();
    erx.recv_timeout(Duration::from_secs(5)).unwrap();
    release
}
fn result(ticket: MotorH2CommandTicket) -> DuplexDispatchResult {
    let mut outcome = None;
    until(|| {
        outcome = ticket.try_result().unwrap();
        outcome.is_some()
    });
    outcome.unwrap()
}
fn metadata(seq: u64) -> PhysicalEventMetadata {
    PhysicalEventMetadata::new(
        ADAPTER,
        CHANNEL,
        GatewayBootId::new(11),
        PhysicalConfigEpoch::new(12),
        GatewayStreamSequence::new(seq),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(seq),
            DeviceTimestampProvenance::SoftwareReceive,
        ),
        HostReceiptTimeUs::new(seq),
    )
}
fn cap() -> MotorH2Intake {
    MotorH2Intake::Observation(PhysicalGatewayEvent::Capabilities(
        PhysicalAdapterCapabilities::new(metadata(0), 500_000, true, false).unwrap(),
    ))
}
fn status(seq: u64) -> MotorH2Intake {
    MotorH2Intake::Observation(PhysicalGatewayEvent::CanFrameObserved(
        PhysicalCanFrameObserved::new(
            metadata(seq),
            CanCapturePoint::AdapterBusCapture,
            CanFrame::classic_data(
                CanIdentifier::standard(0x101).unwrap(),
                &[10, 0, 0xd5, 2, 3, 0, 100, 0],
            )
            .unwrap(),
        )
        .unwrap(),
    ))
}
fn ready(rig: &Rig) {
    rig.input.send(Step::Batch(vec![cap()])).unwrap();
    until(|| rig.handle.snapshot().unwrap().motor.capability.is_some());
}

#[test]
fn intake_runs_without_queries_beyond_old_limit_and_readers_are_passive() {
    let mut rig = rig(2, false);
    for start in (0..10_000).step_by(250) {
        rig.input
            .send(Step::Batch(
                (start..start + 250)
                    .map(|n| if n == 0 { cap() } else { status(n) })
                    .collect(),
            ))
            .unwrap();
    }
    // Entering a subsequent gated poll proves all earlier batches were admitted,
    // without calling a view or advancing the worker through UI polling.
    let release = gate(&rig);
    let page = rig.handle.page(None, 1).unwrap();
    assert_eq!(page.rows.len(), 1);
    assert_eq!(page.omitted.unwrap().count(), 9_999);
    assert_eq!(rig.handle.page(None, 1).unwrap(), page);
    assert_eq!(
        rig.handle
            .snapshot()
            .unwrap()
            .motor
            .latest_status
            .unwrap()
            .reference
            .sequence()
            .value(),
        10_000
    );
    assert!(rig.polls.load(Ordering::Acquire) >= 41);
    release.send(vec![]).unwrap();
    rig.owner.stop().unwrap();
    assert!(rig.closed.load(Ordering::Acquire));
}

#[test]
fn mailbox_is_bounded_and_admission_is_not_dispatch_or_acknowledgement() {
    let mut rig = rig(1, false);
    ready(&rig);
    let release = gate(&rig);
    let context = rig.handle.snapshot().unwrap().context;
    let ticket = rig.handle.submit(context, MotorH2Command::Arm).unwrap();
    assert!(matches!(
        rig.handle.submit(context, MotorH2Command::Arm),
        Err(DuplexSubmitError::Full)
    ));
    assert_eq!(ticket.try_result().unwrap(), None);
    assert!(rig.calls.try_recv().is_err());
    release.send(vec![]).unwrap();
    assert_eq!(result(ticket).unwrap().value(), 1);
    assert_eq!(
        rig.calls.recv_timeout(Duration::from_secs(5)).unwrap(),
        "arm:1"
    );
    assert!(matches!(
        rig.handle.snapshot().unwrap().motor.control_state,
        PhysicalMotorH2ControlState::ArmPending { .. }
    ));
    assert!(matches!(
        rig.handle.submit(context, MotorH2Command::Arm),
        Err(DuplexSubmitError::StaleContext)
    ));
    let foreign = rig.handle.snapshot().unwrap().context;
    rig.owner.stop().unwrap();
    let mut other = self::rig(1, false);
    assert!(matches!(
        other.handle.submit(foreign, MotorH2Command::Arm),
        Err(DuplexSubmitError::StaleContext)
    ));
    other.owner.stop().unwrap();
}

#[test]
fn mixed_fault_batch_retains_tail_and_invalidates_queued_authority() {
    let mut rig = rig(2, false);
    ready(&rig);
    let ticket = rig
        .handle
        .submit(rig.handle.snapshot().unwrap().context, MotorH2Command::Arm)
        .unwrap();
    result(ticket).unwrap();
    rig.input
        .send(Step::Batch(vec![MotorH2Intake::Response(responses()[0])]))
        .unwrap();
    until(|| {
        matches!(
            rig.handle.snapshot().unwrap().motor.control_state,
            PhysicalMotorH2ControlState::Armed { .. }
        )
    });
    let release = gate(&rig);
    let ticket = rig
        .handle
        .submit(
            rig.handle.snapshot().unwrap().context,
            MotorH2Command::MoveTo(StagedMotorTarget::move_to(725).unwrap()),
        )
        .unwrap();
    release
        .send(vec![
            status(2),
            MotorH2Intake::Fault("damaged envelope".into()),
            status(3),
        ])
        .unwrap();
    assert_eq!(result(ticket), Err(DuplexDispatchError::StaleContext));
    let snapshot = rig.handle.snapshot().unwrap();
    assert!(snapshot.motor.fault.is_some());
    assert_eq!(snapshot.motor.current_status, None);
    assert_eq!(
        snapshot
            .motor
            .latest_status
            .unwrap()
            .reference
            .sequence()
            .value(),
        3
    );
    assert_eq!(
        rig.handle.page(None, 1).unwrap().omitted.unwrap().count(),
        2
    );
    assert_eq!(
        rig.calls.recv_timeout(Duration::from_secs(5)).unwrap(),
        "arm:1"
    );
    assert!(rig.calls.try_recv().is_err());
    let disarm = rig
        .handle
        .submit(snapshot.context, MotorH2Command::Disarm)
        .unwrap();
    result(disarm).unwrap();
    assert_eq!(
        rig.calls.recv_timeout(Duration::from_secs(5)).unwrap(),
        "disarm:2"
    );
    rig.owner.stop().unwrap();
}

#[test]
fn transport_failure_and_panic_keep_reservation_until_source_closes_and_join() {
    for failure in [Step::Fail, Step::Panic] {
        let mut rig = rig(1, false);
        ready(&rig);
        rig.input.send(failure).unwrap();
        until(|| rig.handle.snapshot().unwrap().closed);
        assert!(rig.closed.load(Ordering::Acquire));
        assert!(rig.handle.snapshot().unwrap().motor.fault.is_some());
        assert!(
            rig.registry
                .claim(
                    ConnectionReservationTarget::ExclusiveFallback,
                    "replacement"
                )
                .is_err()
        );
        rig.owner.stop().unwrap();
        let replacement = rig
            .registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "replacement",
            )
            .unwrap();
        drop(replacement);
        assert!(matches!(
            rig.handle
                .submit(rig.handle.snapshot().unwrap().context, MotorH2Command::Arm),
            Err(DuplexSubmitError::Closed)
        ));
    }
}

#[test]
fn uncertain_write_is_not_retried_and_latches_new_control() {
    let mut rig = rig(1, true);
    ready(&rig);
    let ticket = rig
        .handle
        .submit(rig.handle.snapshot().unwrap().context, MotorH2Command::Arm)
        .unwrap();
    assert!(matches!(
        result(ticket),
        Err(DuplexDispatchError::Command(
            LiveMotorH2CommandError::Command(PhysicalMotorH2CommandError::Port(_))
        ))
    ));
    assert_eq!(
        rig.calls.recv_timeout(Duration::from_secs(5)).unwrap(),
        "arm:1"
    );
    let ticket = rig
        .handle
        .submit(rig.handle.snapshot().unwrap().context, MotorH2Command::Arm)
        .unwrap();
    assert_eq!(
        result(ticket),
        Err(DuplexDispatchError::Command(
            LiveMotorH2CommandError::FaultLatched
        ))
    );
    assert!(rig.calls.try_recv().is_err());
    rig.owner.stop().unwrap();
}

#[test]
fn complete_guarded_lifecycle_uses_one_owner_and_keeps_result_separate_from_status() {
    let mut rig = rig(2, false);
    ready(&rig);
    let replies = responses();
    let arm = rig
        .handle
        .submit(rig.handle.snapshot().unwrap().context, MotorH2Command::Arm)
        .unwrap();
    assert_eq!(result(arm).unwrap().value(), 1);
    rig.input
        .send(Step::Batch(vec![MotorH2Intake::Response(replies[0])]))
        .unwrap();
    until(|| {
        matches!(
            rig.handle.snapshot().unwrap().motor.control_state,
            PhysicalMotorH2ControlState::Armed { .. }
        )
    });
    let target = rig
        .handle
        .submit(
            rig.handle.snapshot().unwrap().context,
            MotorH2Command::MoveTo(StagedMotorTarget::move_to(725).unwrap()),
        )
        .unwrap();
    assert_eq!(result(target).unwrap().value(), 2);
    rig.input
        .send(Step::Batch(vec![
            MotorH2Intake::Response(replies[1]),
            MotorH2Intake::Response(replies[2]),
        ]))
        .unwrap();
    until(|| {
        rig.handle
            .snapshot()
            .unwrap()
            .motor
            .latest_terminal
            .is_some()
    });
    assert_eq!(rig.handle.snapshot().unwrap().motor.latest_status, None);
    rig.input.send(Step::Batch(vec![status(4)])).unwrap();
    until(|| rig.handle.snapshot().unwrap().motor.latest_status.is_some());
    let disarm = rig
        .handle
        .submit(
            rig.handle.snapshot().unwrap().context,
            MotorH2Command::Disarm,
        )
        .unwrap();
    assert_eq!(result(disarm).unwrap().value(), 3);
    rig.input
        .send(Step::Batch(vec![MotorH2Intake::Response(replies[3])]))
        .unwrap();
    until(|| {
        rig.handle.snapshot().unwrap().motor.control_state == PhysicalMotorH2ControlState::Disarmed
    });
    assert_eq!(
        (0..3)
            .map(|_| rig.calls.recv_timeout(Duration::from_secs(5)).unwrap())
            .collect::<Vec<_>>(),
        ["arm:1", "move:2", "disarm:3"]
    );
    rig.owner.stop().unwrap();
}

#[test]
fn cancellation_drains_inflight_evidence_refuses_queue_and_closes_before_release() {
    let mut rig = rig(2, false);
    ready(&rig);
    let release = gate(&rig);
    let ticket = rig
        .handle
        .submit(rig.handle.snapshot().unwrap().context, MotorH2Command::Arm)
        .unwrap();
    rig.owner.request_shutdown();
    assert!(
        rig.registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "replacement"
            )
            .is_err()
    );
    release.send(vec![status(1)]).unwrap();
    assert_eq!(result(ticket), Err(DuplexDispatchError::Closed));
    let closed = rig.owner.stop().unwrap();
    assert!(closed.closed);
    assert!(closed.motor.latest_status.is_some());
    assert_eq!(closed.motor.current_status, None);
    assert!(rig.calls.try_recv().is_err());
    assert!(rig.closed.load(Ordering::Acquire));
    assert!(
        rig.registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "replacement"
            )
            .is_ok()
    );
}

#[test]
fn oversized_batch_closes_honestly_without_manufacturing_loss_count() {
    let mut rig = rig(1, false);
    ready(&rig);
    rig.input
        .send(Step::Batch(
            (0..MAX_DUPLEX_BATCH + 1)
                .map(|n| status(n as u64 + 1))
                .collect(),
        ))
        .unwrap();
    until(|| rig.handle.snapshot().unwrap().closed);
    assert!(rig.handle.snapshot().unwrap().motor.fault.is_some());
    let page = rig.handle.page(None, 1).unwrap();
    assert_eq!(page.omitted, None);
    assert_eq!(page.rows.len(), 1);
    assert!(matches!(
        page.rows[0].event(),
        PhysicalGatewayEvent::Capabilities(_)
    ));
    rig.owner.stop().unwrap();
}

#[test]
fn panic_during_dispatch_reports_unknown_not_refused_and_never_retries() {
    let mut rig = rig_mode(1, 2);
    ready(&rig);
    let ticket = rig
        .handle
        .submit(rig.handle.snapshot().unwrap().context, MotorH2Command::Arm)
        .unwrap();
    // The current scaffold drops this reply on unwind. That must be an explicit
    // unknown dispatch, not a definite refusal or a reason to retry.
    assert!(matches!(
        ticket_result_or_error(ticket),
        Ok(Some(Err(DuplexDispatchError::OutcomeUnknown)))
    ));
    until(|| rig.handle.snapshot().unwrap().closed);
    assert!(rig.handle.snapshot().unwrap().motor.fault.is_some());
    assert_eq!(
        rig.calls.recv_timeout(Duration::from_secs(5)).unwrap(),
        "arm:1"
    );
    assert!(rig.calls.try_recv().is_err());
    rig.owner.stop().unwrap();
}
fn ticket_result_or_error(
    ticket: MotorH2CommandTicket,
) -> Result<Option<DuplexDispatchResult>, DuplexOwnerError> {
    let mut outcome = Ok(None);
    until(|| {
        outcome = ticket.try_result();
        !matches!(outcome, Ok(None))
    });
    outcome
}

fn responses() -> [GatewayTxResponse; 4] {
    let mut session = GatewayTxSession::new(ADAPTER, CHANNEL);
    session.begin_arm(GatewayRequestId::new(1)).unwrap();
    let armed = session
        .accept_result(
            &packet(
                1,
                1,
                [vec![1], vec![7; 16], 99_u64.to_le_bytes().to_vec()].concat(),
            ),
            HostReceiptTimeUs::new(1),
        )
        .unwrap();
    session
        .move_to(
            GatewayRequestId::new(2),
            cansim_motor_target_v1::TargetCommand::move_to(725).unwrap(),
        )
        .unwrap();
    let accepted = session
        .accept_result(
            &packet(2, 2, [vec![2], 99_u64.to_le_bytes().to_vec()].concat()),
            HostReceiptTimeUs::new(2),
        )
        .unwrap();
    let terminal = session
        .accept_result(
            &packet(
                3,
                2,
                [vec![3], 99_u64.to_le_bytes().to_vec(), vec![0]].concat(),
            ),
            HostReceiptTimeUs::new(3),
        )
        .unwrap();
    session.begin_disarm(GatewayRequestId::new(3)).unwrap();
    let disarmed = session
        .accept_result(&packet(4, 3, vec![4]), HostReceiptTimeUs::new(4))
        .unwrap();
    [armed, accepted, terminal, disarmed]
}

#[test]
fn capability_change_invalidates_queue_but_ordinary_status_does_not() {
    for changed in [false, true] {
        let mut rig = rig(1, false);
        ready(&rig);
        let release = gate(&rig);
        let ticket = rig
            .handle
            .submit(rig.handle.snapshot().unwrap().context, MotorH2Command::Arm)
            .unwrap();
        let item = if changed {
            MotorH2Intake::Observation(PhysicalGatewayEvent::Capabilities(
                PhysicalAdapterCapabilities::new(metadata(1), 250_000, true, false).unwrap(),
            ))
        } else {
            status(1)
        };
        release.send(vec![item]).unwrap();
        if changed {
            assert_eq!(result(ticket), Err(DuplexDispatchError::StaleContext));
            assert!(rig.calls.try_recv().is_err());
        } else {
            assert_eq!(result(ticket).unwrap().value(), 1);
        }
        rig.owner.stop().unwrap();
    }
}

#[test]
fn capability_change_then_restore_still_invalidates_queued_command() {
    let mut rig = rig(1, false);
    ready(&rig);
    let release = gate(&rig);
    let context = rig.handle.snapshot().unwrap().context;
    let ticket = rig.handle.submit(context, MotorH2Command::Arm).unwrap();
    release
        .send(vec![
            MotorH2Intake::Observation(PhysicalGatewayEvent::Capabilities(
                PhysicalAdapterCapabilities::new(metadata(1), 250_000, true, false).unwrap(),
            )),
            MotorH2Intake::Observation(PhysicalGatewayEvent::Capabilities(
                PhysicalAdapterCapabilities::new(metadata(2), 500_000, true, false).unwrap(),
            )),
        ])
        .unwrap();
    assert_eq!(result(ticket), Err(DuplexDispatchError::StaleContext));
    assert!(rig.calls.try_recv().is_err());
    let snapshot = rig.handle.snapshot().unwrap();
    assert!(snapshot.context.revision > context.revision);
    assert_eq!(
        snapshot.motor.capability.unwrap().1.nominal_bitrate(),
        500_000
    );
    assert!(snapshot.motor.fault.is_none());
    rig.owner.stop().unwrap();
}

#[test]
fn blocked_factory_holds_reservation_but_not_view_locks_and_failure_is_retained() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let reservation = registry
        .claim(
            ConnectionReservationTarget::ExclusiveFallback,
            "factory-test",
        )
        .unwrap();
    let (entered, erx) = mpsc::sync_channel(0);
    let (release, rrx) = mpsc::sync_channel(0);
    let mut owner = BackgroundMotorH2Owner::start(
        PhysicalHistorySource::FakeGatewayTest {
            adapter: ADAPTER,
            channel: CHANNEL,
        },
        1,
        1,
        1,
        reservation,
        move || {
            entered.send(()).unwrap();
            rrx.recv_timeout(Duration::from_secs(5)).unwrap();
            Err::<ScriptPort, _>("factory unavailable".into())
        },
    )
    .unwrap();
    erx.recv_timeout(Duration::from_secs(5)).unwrap();
    let handle = owner.handle();
    assert!(!handle.snapshot().unwrap().closed);
    assert!(handle.page(None, 1).unwrap().rows.is_empty());
    assert!(
        registry
            .claim(
                ConnectionReservationTarget::ExclusiveFallback,
                "replacement"
            )
            .is_err()
    );
    release.send(()).unwrap();
    until(|| handle.snapshot().unwrap().closed);
    assert!(handle.snapshot().unwrap().motor.fault.is_some());
    owner.stop().unwrap();
}
fn packet(seq: u64, id: u32, body: Vec<u8>) -> GatewayPacket {
    let payload = [
        11_u64.to_le_bytes().to_vec(),
        12_u64.to_le_bytes().to_vec(),
        seq.to_le_bytes().to_vec(),
        seq.to_le_bytes().to_vec(),
        vec![0],
        body,
    ]
    .concat();
    GatewayPacket::new(
        GatewayProtocolVersion::V1,
        GatewayPacketType::TxResult,
        0,
        GatewayRequestId::new(id),
        payload,
    )
    .unwrap()
}
