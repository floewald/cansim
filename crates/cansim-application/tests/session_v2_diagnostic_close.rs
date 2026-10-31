use cansim_application::{
    ConnectionReservationRegistry, ConnectionReservationTarget, RxSessionV2Limits,
    RxSessionV2Owner, RxSessionV2Port, RxSessionV2Record, RxSessionV2State,
};
use std::{cell::Cell, rc::Rc};

struct Port {
    registry: ConnectionReservationRegistry,
    writes: Rc<Cell<usize>>,
    dropped: Rc<Cell<bool>>,
}
impl RxSessionV2Port for Port {
    fn write_frame(&mut self, _: &[u8]) -> Result<(), String> {
        self.writes.set(self.writes.get() + 1);
        Ok(())
    }
    fn read(&mut self, _: &mut [u8]) -> Result<usize, String> {
        Ok(0)
    }
}
impl Drop for Port {
    fn drop(&mut self) {
        // The same application lease must exclude a competing owner even at
        // the real transport's destruction, not merely during the callback.
        assert!(
            self.registry
                .claim(ConnectionReservationTarget::ExclusiveFallback, "competitor")
                .is_err()
        );
        self.dropped.set(true);
    }
}
#[test]
fn one_attempt_preserves_deadline_and_original_failure_through_same_owned_port_inspection() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let writes = Rc::new(Cell::new(0));
    let dropped = Rc::new(Cell::new(false));
    let time = Rc::new(Cell::new(0));
    let clock = time.clone();
    let port = Port {
        registry: registry.clone(),
        writes: writes.clone(),
        dropped: dropped.clone(),
    };
    let mut owner = RxSessionV2Owner::open(
        &registry,
        [1; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(port),
        move || clock.get(),
    )
    .unwrap()
    .single_attempt();
    for now in [0, 500000, 1000000, 1499999] {
        time.set(now);
        owner.poll();
        assert_eq!(owner.state(), RxSessionV2State::Discovering);
    }
    time.set(1500000);
    owner.poll();
    assert_eq!(owner.state(), RxSessionV2State::Failed);
    assert_eq!(writes.get(), 1);
    let original = owner.first_fault().unwrap().to_owned();
    let (receipt, diagnostic_error) = owner.close_with_diagnostics(|_port, receipt| {
        assert!(!dropped.get());
        assert!(
            registry
                .claim(ConnectionReservationTarget::ExclusiveFallback, "competitor")
                .is_err()
        );
        assert_eq!(receipt.first_fault.as_deref(), Some(original.as_str()));
        "diagnostic unavailable"
    });
    assert_eq!(diagnostic_error, "diagnostic unavailable");
    assert_eq!(receipt.first_fault.as_deref(), Some(original.as_str()));
    assert_eq!(
        receipt
            .records
            .iter()
            .filter(|r| matches!(r, RxSessionV2Record::Write { .. }))
            .count(),
        1
    );
    assert!(dropped.get());
    assert!(
        registry
            .claim(ConnectionReservationTarget::ExclusiveFallback, "competitor")
            .is_ok()
    );
}

#[test]
fn normal_owner_retries_are_unchanged_and_inspection_unwind_closes_before_release() {
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let writes = Rc::new(Cell::new(0));
    let dropped = Rc::new(Cell::new(false));
    let time = Rc::new(Cell::new(0));
    let clock = time.clone();
    let port = Port {
        registry: registry.clone(),
        writes: writes.clone(),
        dropped: dropped.clone(),
    };
    let mut owner = RxSessionV2Owner::open(
        &registry,
        [1; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(port),
        move || clock.get(),
    )
    .unwrap();
    for now in [0, 500000, 1000000] {
        time.set(now);
        owner.poll();
    }
    assert_eq!(writes.get(), 3);
    let unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        owner.close_with_diagnostics(|_, _| -> () { panic!("diagnostic callback failed") })
    }));
    assert!(unwind.is_err());
    assert!(dropped.get());
    assert!(
        registry
            .claim(ConnectionReservationTarget::ExclusiveFallback, "competitor")
            .is_ok()
    );
}
