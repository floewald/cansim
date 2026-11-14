use cansim_application::*;
use cansim_esp32_serial::{
    C5_RECEIVE_SETUP_PROVIDER, C5ReceiveSelection, C5ReceiveSetupProvider,
    ESP32_GUARDED_SETUP_PROVIDER, Esp32GuardedSetupProvider,
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
fn fd(provider: &str, port: &str, channel: u8, nominal: u32, data: u32) -> CanChannelBinding {
    CanChannelBinding::new_fd("FD", provider, port, channel, nominal, data).unwrap()
}
#[test]
fn exact_c5_profile_and_revision_are_required_without_classic_fallback() {
    let mut setup = CanHardwareSetup::default();
    for bad in [
        fd(C5_RECEIVE_SETUP_PROVIDER, "opaque", 1, 500000, 2000000),
        fd(C5_RECEIVE_SETUP_PROVIDER, "opaque", 0, 250000, 2000000),
        fd(C5_RECEIVE_SETUP_PROVIDER, "opaque", 0, 500000, 1000000),
        CanChannelBinding::new("FD", C5_RECEIVE_SETUP_PROVIDER, "opaque", 0, 500000).unwrap(),
    ] {
        assert_eq!(
            setup.set(0, bad, &[&C5ReceiveSetupProvider]),
            Err(CanSetupError::UnsupportedProfile)
        );
        assert_eq!(setup.revision(), 0);
    }
    assert_eq!(
        setup.set(
            0,
            fd(ESP32_GUARDED_SETUP_PROVIDER, "opaque", 0, 500000, 2000000),
            &[&Esp32GuardedSetupProvider]
        ),
        Err(CanSetupError::UnsupportedProfile)
    );
    let classic =
        CanChannelBinding::new("Classic", ESP32_GUARDED_SETUP_PROVIDER, "other", 0, 500000)
            .unwrap();
    assert_eq!(
        C5ReceiveSetupProvider.validate_intent(&classic),
        Err(CanSetupError::UnsupportedProfile)
    );
    let mut other = CanHardwareSetup::default();
    other
        .set(0, classic, &[&Esp32GuardedSetupProvider])
        .unwrap();
    assert!(C5ReceiveSelection::resolve(&other, 1, "Classic").is_err());
    assert!(
        setup
            .set(
                0,
                fd("unknown", "opaque", 0, 500000, 2000000),
                &[&C5ReceiveSetupProvider]
            )
            .is_err()
    );
    setup
        .set(
            0,
            fd(C5_RECEIVE_SETUP_PROVIDER, "selected", 0, 500000, 2000000),
            &[&C5ReceiveSetupProvider],
        )
        .unwrap();
    assert!(C5ReceiveSelection::resolve(&setup, 0, "FD").is_err());
    assert!(C5ReceiveSelection::resolve(&setup, 1, "unknown").is_err());
    let selected = C5ReceiveSelection::resolve(&setup, 1, "FD").unwrap();
    setup
        .set(
            1,
            fd(C5_RECEIVE_SETUP_PROVIDER, "edited", 0, 500000, 2000000),
            &[&C5ReceiveSetupProvider],
        )
        .unwrap();
    assert_eq!(selected.binding().endpoint(), "selected");
    assert_eq!(selected.setup_revision(), 1);
    assert_eq!(selected.binding().data_bitrate_bps(), Some(2000000));
    assert!(C5ReceiveSelection::resolve(&setup, 1, "FD").is_err());
    assert_eq!(
        C5ReceiveSelection::resolve(&setup, 2, "FD")
            .unwrap()
            .binding()
            .endpoint(),
        "edited"
    );
}
fn selection() -> C5ReceiveSelection {
    let mut setup = CanHardwareSetup::default();
    setup
        .set(
            0,
            fd(
                C5_RECEIVE_SETUP_PROVIDER,
                "never-open-real-port",
                0,
                500000,
                2000000,
            ),
            &[&C5ReceiveSetupProvider],
        )
        .unwrap();
    C5ReceiveSelection::resolve(&setup, 1, "FD").unwrap()
}
struct Fixture {
    bytes: VecDeque<u8>,
    writes: usize,
}
fn fixture(name: &str) -> Vec<u8> {
    let text = include_str!("../../../hil/fixtures/c5-wire3-sdk-receive.hex");
    let hex = text
        .lines()
        .find_map(|l| {
            let (k, v) = l.split_once(' ')?;
            (k == name).then_some(v)
        })
        .unwrap();
    hex.as_bytes()
        .chunks_exact(2)
        .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
        .collect()
}
impl RxSessionV3Port for Fixture {
    fn write_frame(&mut self, _: &[u8]) -> Result<(), String> {
        self.writes += 1;
        self.bytes.extend(match self.writes {
            1 => fixture("sdk_report"),
            2 => fixture("sdk_ready"),
            3 => [
                fixture("sdk_frame0"),
                fixture("sdk_frame1"),
                fixture("sdk_stopped"),
            ]
            .concat(),
            _ => panic!("no retry"),
        });
        Ok(())
    }
    fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        let n = b.len().min(self.bytes.len());
        for x in &mut b[..n] {
            *x = self.bytes.pop_front().unwrap();
        }
        Ok(n)
    }
}
fn until(mut f: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(3);
    while !f() {
        assert!(Instant::now() < end);
        thread::sleep(Duration::from_millis(1));
    }
}
#[test]
fn invalid_start_and_shared_lease_conflict_never_reach_the_factory() {
    let selected = selection();
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    for (nonce, lifetime) in [
        ([0; 16], Duration::from_secs(5)),
        ([1; 16], Duration::ZERO),
        ([1; 16], Duration::from_secs(31)),
    ] {
        assert!(
            selected
                .start_with(
                    &registry,
                    nonce,
                    lifetime,
                    |_| -> Result<Fixture, String> { panic!("invalid request opened") },
                    || 0
                )
                .is_err()
        );
    }
    let _occupied = registry
        .claim(
            ConnectionReservationTarget::ExclusiveFallback,
            "other physical owner",
        )
        .unwrap();
    assert!(
        selected
            .start_with(
                &registry,
                [1; 16],
                Duration::from_secs(5),
                |_| -> Result<Fixture, String> { panic!("occupied source opened") },
                || 0
            )
            .is_err()
    );
}
#[test]
fn selected_endpoint_reaches_real_worker_and_sdk_fixture_archives_unchanged() {
    let selected = selection();
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let opened = Arc::new(Mutex::new(Vec::new()));
    let calls = opened.clone();
    let start = Instant::now();
    let mut owner = selected
        .start_with(
            &registry,
            [0x11; 16],
            Duration::from_secs(5),
            move |endpoint| {
                calls.lock().unwrap().push(endpoint);
                Ok(Fixture {
                    bytes: VecDeque::new(),
                    writes: 0,
                })
            },
            move || start.elapsed().as_micros() as u64,
        )
        .unwrap();
    let handle = owner.handle();
    until(|| handle.snapshot().unwrap().phase == Some(RxSessionV3State::Capturing));
    assert_eq!(*opened.lock().unwrap(), vec!["never-open-real-port"]);
    handle.request_stop();
    until(|| handle.snapshot().unwrap().closed);
    let mut closed = None;
    until(|| {
        closed = owner.collect().unwrap();
        closed.is_some()
    });
    let receipt = closed.unwrap().receipt.unwrap();
    assert!(receipt.stop_confirmed);
    assert_eq!(receipt.frames, 2);
    assert!(receipt.first_fault.is_none());
    assert_eq!(receipt.selected_profile.data_bitrate_bps, Some(2000000));
    let path = std::env::temp_dir().join(format!(
        "c5-selected-{}-{}.csrx",
        std::process::id(),
        handle.snapshot().unwrap().session
    ));
    let source = cansim_physical::session_v3_recording::RxSessionV3ArchiveSource {
        origin: cansim_physical::session_v3_recording::RxSessionV3ArchiveOrigin::SyntheticCFixture,
        adapter: 1,
        channel: 0,
    };
    let job = owner.export(&path, source).unwrap();
    until(|| job.status().unwrap() != RxSessionV3ExportStatus::Writing);
    assert_eq!(job.status().unwrap(), RxSessionV3ExportStatus::Complete);
    assert_eq!(open_rx_session_v3_archive(&path).unwrap().receipt, *receipt);
    std::fs::remove_file(path).unwrap();
}
