//! Configured C5 capture composition, not device discovery or physical authority.
use crate::open_session_v3_rx_explicit;
use cansim_application::{
    BackgroundRxSessionV3Owner, CanChannelBinding, CanHardwareSetup, CanSetupError,
    CanSetupProvider, ConnectionReservationRegistry, RxSessionV3Config, RxSessionV3Port,
    RxSessionV3RecordingOptions,
};
use cansim_physical::gateway_capabilities_v3::GatewayCapabilitiesV3;
use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
    time::{Duration, Instant},
};

pub const C5_RECEIVE_SETUP_PROVIDER: &str = "esp32-c5-wire3-rx";
// Current C5 firmware closes capture after 30 seconds; longer durations need a negotiated protocol.
fn check_recorded_lifetime(lifetime: Duration) -> Result<(), String> {
    if lifetime > Duration::from_secs(30) {
        return Err("C5 firmware capture lifetime must not exceed 30 seconds".into());
    }
    Ok(())
}
/// Fixed implemented backend limits. A matching binding is not observed firmware.
pub struct C5ReceiveSetupProvider;
impl CanSetupProvider for C5ReceiveSetupProvider {
    fn provider_key(&self) -> &'static str {
        C5_RECEIVE_SETUP_PROVIDER
    }
    fn validate_intent(&self, binding: &CanChannelBinding) -> Result<(), CanSetupError> {
        if binding.provider_key() != C5_RECEIVE_SETUP_PROVIDER
            || binding.channel() != 0
            || binding.nominal_bitrate_bps() != 500_000
            || binding.data_bitrate_bps() != Some(2_000_000)
        {
            Err(CanSetupError::UnsupportedProfile)
        } else {
            Ok(())
        }
    }
}

/// Immutable selected intent. It cannot retarget when the setup is edited.
/// Hosts must obtain current physical preflight before starting it and share
/// their existing reservation registry with all other physical providers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct C5ReceiveSelection {
    binding: CanChannelBinding,
    setup_revision: u64,
}
impl C5ReceiveSelection {
    pub fn resolve(
        setup: &CanHardwareSetup,
        expected_revision: u64,
        network: &str,
    ) -> Result<Self, CanSetupError> {
        let binding = setup.resolve(expected_revision, network, &[&C5ReceiveSetupProvider])?;
        Ok(Self {
            binding,
            setup_revision: expected_revision,
        })
    }
    pub fn binding(&self) -> &CanChannelBinding {
        &self.binding
    }
    pub const fn setup_revision(&self) -> u64 {
        self.setup_revision
    }

    /// Explicit production open, using the fixed strict wire3 serial adapter.
    /// Fresh nonce is correlation only, not device authentication or permission.
    /// No application TX, ECU commands, reset request, retry or fallback.
    pub fn start(
        &self,
        registry: &ConnectionReservationRegistry,
        lifetime: Duration,
    ) -> Result<BackgroundRxSessionV3Owner, String> {
        self.start_mode(registry, lifetime, None)
    }
    pub fn start_recorded(
        &self,
        registry: &ConnectionReservationRegistry,
        lifetime: Duration,
        recording: RxSessionV3RecordingOptions,
    ) -> Result<BackgroundRxSessionV3Owner, String> {
        check_recorded_lifetime(lifetime)?;
        recording.validate()?;
        self.start_mode(registry, lifetime, Some(recording))
    }
    fn start_mode(
        &self,
        registry: &ConnectionReservationRegistry,
        lifetime: Duration,
        recording: Option<RxSessionV3RecordingOptions>,
    ) -> Result<BackgroundRxSessionV3Owner, String> {
        let mut nonce = [0; 16];
        for part in nonce.chunks_exact_mut(8) {
            let mut hash = RandomState::new().build_hasher();
            hash.write(b"cansim-c5-selected-capture");
            part.copy_from_slice(&hash.finish().to_le_bytes());
        }
        if nonce == [0; 16] {
            nonce[0] = 1;
        }
        let started = Instant::now();
        self.start_mode_with(
            registry,
            nonce,
            lifetime,
            recording,
            |endpoint| open_session_v3_rx_explicit(&endpoint),
            move || u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX),
        )
    }

    /// Same selected-profile composition with supplied I/O and protocol clock.
    /// The embedding host supplies a fresh nonce; fixtures may use fixed values.
    /// This seam does not confer physical access. All protocol and lifetime
    /// behavior remains in the existing shared background owner.
    pub fn start_with<P, C>(
        &self,
        registry: &ConnectionReservationRegistry,
        nonce: [u8; 16],
        lifetime: Duration,
        factory: impl FnOnce(String) -> Result<P, String> + Send + 'static,
        clock: C,
    ) -> Result<BackgroundRxSessionV3Owner, String>
    where
        P: RxSessionV3Port + Send + 'static,
        C: FnMut() -> u64 + Send + 'static,
    {
        self.start_mode_with(registry, nonce, lifetime, None, factory, clock)
    }
    /// Injectable physical boundary for recorded-mode contract tests.
    #[allow(clippy::too_many_arguments)]
    pub fn start_recorded_with<P, C>(
        &self,
        registry: &ConnectionReservationRegistry,
        nonce: [u8; 16],
        lifetime: Duration,
        recording: RxSessionV3RecordingOptions,
        factory: impl FnOnce(String) -> Result<P, String> + Send + 'static,
        clock: C,
    ) -> Result<BackgroundRxSessionV3Owner, String>
    where
        P: RxSessionV3Port + Send + 'static,
        C: FnMut() -> u64 + Send + 'static,
    {
        check_recorded_lifetime(lifetime)?;
        recording.validate()?;
        self.start_mode_with(registry, nonce, lifetime, Some(recording), factory, clock)
    }
    #[allow(clippy::too_many_arguments)]
    fn start_mode_with<P, C>(
        &self,
        registry: &ConnectionReservationRegistry,
        nonce: [u8; 16],
        lifetime: Duration,
        recording: Option<RxSessionV3RecordingOptions>,
        factory: impl FnOnce(String) -> Result<P, String> + Send + 'static,
        clock: C,
    ) -> Result<BackgroundRxSessionV3Owner, String>
    where
        P: RxSessionV3Port + Send + 'static,
        C: FnMut() -> u64 + Send + 'static,
    {
        C5ReceiveSetupProvider
            .validate_intent(&self.binding)
            .map_err(|e| e.to_string())?;
        let config = RxSessionV3Config::new(
            nonce,
            GatewayCapabilitiesV3 {
                nominal_bitrate_bps: self.binding.nominal_bitrate_bps(),
                supports_classic_can: true,
                supports_can_fd: true,
                data_bitrate_bps: self.binding.data_bitrate_bps(),
            },
            750_000,
            1_500_000,
            8192,
            262144,
        )?;
        let endpoint = self.binding.endpoint().to_owned();
        match recording {
            Some(recording) => BackgroundRxSessionV3Owner::start_recorded(
                registry,
                config,
                lifetime,
                recording,
                move || factory(endpoint),
                clock,
            ),
            None => BackgroundRxSessionV3Owner::start(
                registry,
                config,
                lifetime,
                move || factory(endpoint),
                clock,
            ),
        }
    }
}

/// Production provider for the shared workspace authority owner. Scheduling is
/// non-blocking; C5ReceiveSelection puts every serial operation on its worker.
pub struct C5CaptureSourceProvider;
impl cansim_application::CaptureSourceProvider for C5CaptureSourceProvider {
    fn start(
        &self,
        target: &CanChannelBinding,
        registry: &ConnectionReservationRegistry,
        lifetime: Duration,
    ) -> Result<BackgroundRxSessionV3Owner, String> {
        let mut setup = CanHardwareSetup::default();
        setup
            .set(0, target.clone(), &[&C5ReceiveSetupProvider])
            .map_err(|e| e.to_string())?;
        C5ReceiveSelection::resolve(&setup, setup.revision(), target.network())
            .map_err(|e| e.to_string())?
            .start(registry, lifetime)
    }
    fn start_recorded(
        &self,
        target: &CanChannelBinding,
        registry: &ConnectionReservationRegistry,
        lifetime: Duration,
        recording: RxSessionV3RecordingOptions,
    ) -> Result<BackgroundRxSessionV3Owner, String> {
        check_recorded_lifetime(lifetime)?;
        let mut setup = CanHardwareSetup::default();
        setup
            .set(0, target.clone(), &[&C5ReceiveSetupProvider])
            .map_err(|e| e.to_string())?;
        C5ReceiveSelection::resolve(&setup, setup.revision(), target.network())
            .map_err(|e| e.to_string())?
            .start_recorded(registry, lifetime, recording)
    }
}
