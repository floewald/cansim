#[cfg(all(feature = "physical-rx", feature = "physical-guarded"))]
compile_error!("select exactly one physical gateway profile");
#[cfg(all(feature = "diagnostic-breadcrumbs", not(feature = "physical-guarded")))]
compile_error!("diagnostic-breadcrumbs requires explicit physical-guarded");

#[cfg(feature = "diagnostic-breadcrumbs")]
mod retained_platform;

fn main() {
    esp_idf_hal::sys::link_patches();
    #[cfg(any(feature = "physical-rx", feature = "physical-guarded"))]
    if let Err(error) = physical::run() {
        #[cfg(feature = "diagnostic-breadcrumbs")]
        retained_platform::failed(
            physical::CANSIM_RUST_GATEWAY_STAGE.load(std::sync::atomic::Ordering::Relaxed) as u8,
            error,
            0,
        );
        physical::CANSIM_RUST_GATEWAY_ERROR.store(error, std::sync::atomic::Ordering::Relaxed);
    }
    // Safe build never starts a peripheral. Failed initialization never resets
    // or retries until it appears healthy; retain debugger-visible fault data.
    loop {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[cfg(any(feature = "physical-rx", feature = "physical-guarded"))]
mod physical {
    #[cfg(feature = "physical-guarded")]
    use cansim_physical::gateway_fault_payload_v2::{CanStatus, FaultReason, FaultStage};
    #[cfg(feature = "physical-guarded")]
    use cansim_rust_gateway_experiment::Guarded as Runtime;
    #[cfg(feature = "physical-rx")]
    use cansim_rust_gateway_experiment::Runtime;
    #[cfg(feature = "physical-guarded")]
    use cansim_rust_gateway_experiment::diagnostics::PlatformFailure;
    use cansim_rust_gateway_experiment::{Fault, Witness, capture_frame, sdk_idle};
    use esp_idf_hal::{
        can::{self, Alert, CanDriver},
        delay::FreeRtos,
        gpio::{AnyIOPin, PinDriver},
        peripherals::Peripherals,
        uart::{self, UartDriver},
        units::Hertz,
    };
    use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

    #[unsafe(no_mangle)]
    pub static CANSIM_RUST_GATEWAY_STAGE: AtomicU32 = AtomicU32::new(0);
    #[unsafe(no_mangle)]
    pub static CANSIM_RUST_GATEWAY_ERROR: AtomicI32 = AtomicI32::new(0);
    #[unsafe(no_mangle)]
    pub static CANSIM_RUST_GATEWAY_ALERTS: AtomicU32 = AtomicU32::new(0);
    #[unsafe(no_mangle)]
    pub static CANSIM_RUST_WITNESS_ERROR: AtomicI32 = AtomicI32::new(0);

    fn stage(value: u32) {
        CANSIM_RUST_GATEWAY_STAGE.store(value, Ordering::Relaxed);
        #[cfg(feature = "diagnostic-breadcrumbs")]
        crate::retained_platform::progress(
            value as u8,
            cansim_physical::gateway_restart_payload_v2::ProgressPhase::Entered,
            0,
            0,
        );
    }
    fn traced<T>(value: u8, call: impl FnOnce() -> T) -> T {
        #[cfg(feature = "diagnostic-breadcrumbs")]
        crate::retained_platform::driver_entry(value);
        let result = call();
        #[cfg(feature = "diagnostic-breadcrumbs")]
        crate::retained_platform::driver_return(value);
        #[cfg(not(feature = "diagnostic-breadcrumbs"))]
        let _ = value;
        result
    }
    fn now() -> Result<u64, i32> {
        // SAFETY: read-only SDK monotonic clock; no pointers or owned resources.
        u64::try_from(unsafe { esp_idf_hal::sys::esp_timer_get_time() }).map_err(|_| -1000)
    }
    fn failure(error: Fault) -> i32 {
        -1100 - error as i32
    }
    fn park(error: i32) -> ! {
        #[cfg(feature = "diagnostic-breadcrumbs")]
        crate::retained_platform::failed(80, error, 0);
        CANSIM_RUST_GATEWAY_ERROR.store(error, Ordering::Relaxed);
        loop {
            FreeRtos::delay_ms(100);
        }
    }
    #[cfg(feature = "physical-rx")]
    fn step(runtime: &mut Runtime, uart: &UartDriver<'_>, can: &CanDriver<'_>) -> Result<(), i32> {
        stage(10);
        for i in 0..256 {
            let mut byte = [0];
            match sdk_idle(
                uart.read(&mut byte, if i == 0 { 10 } else { 0 })
                    .map_err(|e| e.code()),
                esp_idf_hal::sys::ESP_ERR_TIMEOUT,
            )? {
                None | Some(0) => break,
                Some(_) => runtime.receive_byte(byte[0], now()?).map_err(failure)?,
            }
        }
        stage(20);
        match can.read_alerts(0) {
            Ok(alerts) => {
                CANSIM_RUST_GATEWAY_ALERTS.store(alerts.as_repr(), Ordering::Relaxed);
                if [
                    Alert::BusOffline,
                    Alert::BusError,
                    Alert::ErrorPass,
                    Alert::ReceiveQueueFull,
                    Alert::ReceiveFifoOverflow,
                    Alert::PeripheralReset,
                ]
                .iter()
                .any(|alert| alerts.contains(*alert))
                {
                    return Err(-1200);
                }
            }
            Err(e) if e.code() == esp_idf_hal::sys::ESP_ERR_TIMEOUT => {}
            Err(e) => return Err(e.code()),
        }
        stage(30);
        for _ in 0..32 {
            match can.receive(0) {
                Ok(frame) => {
                    // Check DLC before the HAL's data() slice. Unsupported or
                    // damaged driver values must not panic into a false status.
                    if frame.dlc() > 8 {
                        return Err(-1201);
                    }
                    let value = capture_frame(
                        frame.identifier(),
                        frame.is_extended(),
                        frame.is_remote_frame(),
                        frame.dlc(),
                        if frame.is_remote_frame() {
                            &[]
                        } else {
                            frame.data()
                        },
                    )
                    .map_err(failure)?;
                    runtime.observe(value, now()?).map_err(failure)?;
                }
                Err(e) if e.code() == esp_idf_hal::sys::ESP_ERR_TIMEOUT => break,
                Err(e) => return Err(e.code()),
            }
        }
        stage(40);
        for _ in 0..6 {
            let Some(bytes) = runtime.output() else { break };
            // No retry, write_all or second reader: a partial/failed acceptance
            // permanently freezes this runtime's original output prefix.
            let n = uart.write(&bytes).map_err(|e| e.code())?;
            runtime.complete_write(n).map_err(failure)?;
        }
        stage(50);
        Ok(())
    }
    #[cfg(feature = "physical-guarded")]
    fn flush(runtime: &mut Runtime, uart: &UartDriver<'_>) -> Result<(), PlatformFailure> {
        stage(40);
        for _ in 0..6 {
            let Some(bytes) = runtime.output() else { break };
            let n = match traced(40, || uart.write(&bytes)) {
                Ok(n) => n,
                Err(e) => {
                    runtime.write_failed();
                    return Err(PlatformFailure::sdk(FaultStage::UartWrite, e.code()));
                }
            };
            runtime
                .complete_write(n)
                .map_err(|e| PlatformFailure::runtime(FaultStage::UartWrite, e))?;
        }
        Ok(())
    }
    #[cfg(feature = "physical-guarded")]
    fn check_alerts(runtime: &mut Runtime, can: &CanDriver<'_>) -> Result<(), PlatformFailure> {
        stage(20);
        let Some(alerts) = sdk_idle(
            traced(20, || can.read_alerts(0)).map_err(|e| e.code()),
            esp_idf_hal::sys::ESP_ERR_TIMEOUT,
        )
        .map_err(|e| PlatformFailure::sdk(FaultStage::Alerts, e))?
        else {
            return Ok(());
        };
        CANSIM_RUST_GATEWAY_ALERTS.store(alerts.as_repr(), Ordering::Relaxed);
        let success = alerts.contains(Alert::Success);
        let failed = alerts.contains(Alert::TransmitFailed);
        let unsafe_source = [
            Alert::BusOffline,
            Alert::BusError,
            Alert::ErrorPass,
            Alert::ReceiveQueueFull,
            Alert::ReceiveFifoOverflow,
            Alert::PeripheralReset,
        ]
        .iter()
        .any(|v| alerts.contains(*v));
        runtime
            .controller_alerts(unsafe_source, success, failed, diagnostic_now()?)
            .map_err(|e| {
                let mut context = PlatformFailure::runtime(FaultStage::Alerts, e);
                if e == Fault::Source && (unsafe_source || (success && failed)) {
                    context.reason = FaultReason::CanAlert;
                    context.alerts = Some(alerts.as_repr());
                }
                context
            })
    }
    #[cfg(feature = "physical-guarded")]
    fn diagnostic_now() -> Result<u64, PlatformFailure> {
        now().map_err(|code| PlatformFailure {
            reason: FaultReason::Clock,
            stage: FaultStage::Clock,
            code,
            alerts: None,
        })
    }
    #[cfg(feature = "physical-guarded")]
    fn status_sample() -> Result<CanStatus, i32> {
        let mut s = esp_idf_hal::sys::twai_status_info_t::default();
        // SAFETY: SDK fills this owned valid struct, no pointer escapes. This
        // samples AFTER detection; it is not an ISR/event-time snapshot.
        let code = traced(20, || unsafe {
            esp_idf_hal::sys::twai_get_status_info(&mut s)
        });
        if code != 0 {
            return Err(code);
        }
        Ok(CanStatus {
            state: s.state as u8,
            tx_errors: s.tx_error_counter,
            rx_errors: s.rx_error_counter,
            rx_missed: s.rx_missed_count,
            rx_overruns: s.rx_overrun_count,
            bus_errors: s.bus_error_count,
            arbitration_lost: s.arb_lost_count,
            rx_queued: s.msgs_to_rx,
            tx_queued: s.msgs_to_tx,
        })
    }
    #[cfg(feature = "physical-guarded")]
    fn step(
        runtime: &mut Runtime,
        uart: &UartDriver<'_>,
        can: &CanDriver<'_>,
    ) -> Result<(), PlatformFailure> {
        if runtime.failure().is_none() {
            check_alerts(runtime, can)?;
        }
        stage(10);
        for i in 0..256 {
            let mut byte = [0];
            #[cfg(not(feature = "diagnostic-raw-substages"))]
            let read_result = traced(10, || uart.read(&mut byte, if i == 0 { 10 } else { 0 }))
                .map_err(|e| e.code());
            #[cfg(feature = "diagnostic-raw-substages")]
            let read_result = {
                use cansim_rust_gateway_experiment::uart_read_substages::{ReadOutcome, read_one};
                match read_one(if i == 0 { 10 } else { 0 }, |substage, ticks, target| {
                    // Same one-byte calls as the pinned HAL: first zero ticks,
                    // then its timed read only if needed. Extra markers can
                    // perturb scheduling; this is a diagnostic variant.
                    traced(substage, || unsafe {
                        esp_idf_hal::sys::uart_read_bytes(
                            uart.port(),
                            std::ptr::from_mut(target).cast(),
                            1,
                            ticks,
                        )
                    })
                }) {
                    ReadOutcome::Timeout => Err(esp_idf_hal::sys::ESP_ERR_TIMEOUT),
                    ReadOutcome::Byte(value) => {
                        byte[0] = value;
                        Ok(1)
                    }
                }
            };
            match sdk_idle(read_result, esp_idf_hal::sys::ESP_ERR_TIMEOUT)
                .map_err(|e| PlatformFailure::sdk(FaultStage::UartRead, e))?
            {
                None | Some(0) => break,
                Some(_) => runtime
                    .receive_byte(byte[0], diagnostic_now()?)
                    .map_err(|e| PlatformFailure::runtime(FaultStage::UartRead, e))?,
            }
        }
        flush(runtime, uart)?;
        if runtime.failure().is_some() {
            return Ok(());
        } // Only passive Failed discovery survives.
        stage(30);
        for _ in 0..32 {
            let Some(frame) = sdk_idle(
                traced(30, || can.receive(0)).map_err(|e| e.code()),
                esp_idf_hal::sys::ESP_ERR_TIMEOUT,
            )
            .map_err(|e| PlatformFailure::sdk(FaultStage::CanReceive, e))?
            else {
                break;
            };
            if frame.dlc() > 8 {
                return Err(PlatformFailure {
                    reason: FaultReason::InvalidFrame,
                    stage: FaultStage::CanReceive,
                    code: -1201,
                    alerts: None,
                });
            }
            let value = capture_frame(
                frame.identifier(),
                frame.is_extended(),
                frame.is_remote_frame(),
                frame.dlc(),
                if frame.is_remote_frame() {
                    &[]
                } else {
                    frame.data()
                },
            )
            .map_err(|e| PlatformFailure {
                reason: FaultReason::InvalidFrame,
                stage: FaultStage::CanReceive,
                code: failure(e),
                alerts: None,
            })?;
            runtime
                .observe(value, diagnostic_now()?)
                .map_err(|e| PlatformFailure::runtime(FaultStage::CanReceive, e))?;
            // Do not fill a four-packet outbox with a 32-frame receive pass.
            flush(runtime, uart)?;
        }
        check_alerts(runtime, can)?;
        flush(runtime, uart)?;
        stage(70);
        runtime
            .dispatch(diagnostic_now()?, |frame| {
                // Runtime constructs only standard Classic 0x100/DLC3. Hardware
                // queue length is zero; rejection is before controller admission.
                let message = can::Frame::new(
                    frame.identifier().raw(),
                    can::Flags::SingleShot.into(),
                    frame.payload().unwrap(),
                );
                message.is_some_and(|message| traced(70, || can.transmit(&message, 0)).is_ok())
            })
            .map_err(|e| PlatformFailure::runtime(FaultStage::Dispatch, e))?;
        flush(runtime, uart)?;
        stage(50);
        Ok(())
    }
    pub fn run() -> Result<(), i32> {
        #[cfg(feature = "diagnostic-raw-substages")]
        let raw_reset = crate::retained_platform::raw_reset_reasons();
        // SAFETY: SDK RNG returns scalar values, no aliases or pointers escape.
        let boot = unsafe {
            (u64::from(esp_idf_hal::sys::esp_random()) << 32)
                | u64::from(esp_idf_hal::sys::esp_random())
        };
        #[cfg(feature = "diagnostic-breadcrumbs")]
        let restart = crate::retained_platform::initialize(boot);
        stage(1);
        let p = Peripherals::take().map_err(|e| e.code())?;
        let mut runtime = Runtime::new(boot, 1);
        #[cfg(feature = "diagnostic-breadcrumbs")]
        runtime.set_restart_diagnostics(restart);
        #[cfg(feature = "diagnostic-raw-substages")]
        {
            let (cpu0, cpu1) = raw_reset;
            runtime.set_raw_reset_reasons(cpu0, cpu1);
        }
        // Pin ownership stays on the single main task. No probe/pin change is
        // authorized by compiling this explicit diagnostic feature.
        #[cfg(feature = "diagnostic-breadcrumbs")]
        let _markers = (
            PinDriver::output(p.pins.gpio32),
            PinDriver::output(p.pins.gpio33),
        );
        #[cfg(feature = "diagnostic-breadcrumbs")]
        crate::retained_platform::initialize_markers(_markers.0.is_ok(), _markers.1.is_ok());
        let mut witness = Witness::new(now()?);
        let mut pin = match PinDriver::output(p.pins.gpio26) {
            Ok(mut pin) => match pin.set_low() {
                Ok(()) => Some(pin),
                Err(e) => {
                    CANSIM_RUST_WITNESS_ERROR.store(e.code(), Ordering::Relaxed);
                    None
                }
            },
            Err(e) => {
                CANSIM_RUST_WITNESS_ERROR.store(e.code(), Ordering::Relaxed);
                None
            }
        };
        if pin.is_none() {
            witness.disable();
        }
        stage(2);
        let uart = UartDriver::new(
            p.uart0,
            p.pins.gpio1,
            p.pins.gpio3,
            Option::<AnyIOPin>::None,
            Option::<AnyIOPin>::None,
            &uart::config::Config::default()
                .baudrate(Hertz(115200))
                .rx_fifo_size(1024)
                .tx_fifo_size(0)
                .queue_size(0),
        )
        .map_err(|e| e.code())?;
        stage(3);
        let alerts = Alert::Received
            | Alert::BusOffline
            | Alert::BusError
            | Alert::ErrorPass
            | Alert::ReceiveQueueFull
            | Alert::ReceiveFifoOverflow
            | Alert::PeripheralReset;
        #[cfg(feature = "physical-guarded")]
        let alerts = alerts | Alert::Success | Alert::TransmitFailed;
        let config = can::config::Config::new()
            .timing(can::config::Timing::B500K)
            .tx_queue_len(0)
            .rx_queue_len(16)
            .alerts(alerts);
        let mut can =
            CanDriver::new(p.can, p.pins.gpio21, p.pins.gpio22, &config).map_err(|e| e.code())?;
        can.start().map_err(|e| e.code())?;
        loop {
            if let Err(error) = step(&mut runtime, &uart, &can) {
                #[cfg(feature = "physical-rx")]
                {
                    runtime.fail(Fault::Source);
                    // Keep drivers/state alive, no destructor-induced controller
                    // reset/recovery. A stopped witness can also mean this deliberate
                    // error park, not necessarily a watchdog or hung task.
                    park(error);
                }
                #[cfg(feature = "physical-guarded")]
                {
                    if !runtime.has_first_fault() {
                        #[cfg(feature = "diagnostic-breadcrumbs")]
                        crate::retained_platform::failed(
                            error.stage as u8,
                            error.code,
                            error.alerts.unwrap_or(0),
                        );
                        runtime.record_first_fault(error.snapshot(now().ok(), status_sample()));
                    }
                    let _ = CANSIM_RUST_GATEWAY_ERROR.compare_exchange(
                        0,
                        error.code,
                        Ordering::Relaxed,
                        Ordering::Relaxed,
                    );
                    witness.disable();
                    runtime.source_failed(now().unwrap_or(0));
                }
            }
            #[cfg(feature = "physical-guarded")]
            if runtime.failure().is_some() {
                #[cfg(feature = "diagnostic-breadcrumbs")]
                crate::retained_platform::failed(50, -1102, 0);
                witness.disable();
            }
            let time = now().unwrap_or_else(|error| park(error));
            if let Some(level) = witness.after_step(time)
                && let Some(pin) = pin.as_mut()
            {
                let result = if level { pin.set_high() } else { pin.set_low() };
                if let Err(e) = result {
                    witness.disable();
                    CANSIM_RUST_WITNESS_ERROR.store(e.code(), Ordering::Relaxed);
                }
            }
            stage(60);
            FreeRtos::delay_ms(1);
        }
    }
}
