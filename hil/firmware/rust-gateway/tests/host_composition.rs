use cansim_application::{
    ConnectionReservationRegistry, RxSessionV2Limits, RxSessionV2Owner, RxSessionV2Port,
    RxSessionV2State,
};
use cansim_core::{CanFrame, CanIdentifier};
use cansim_physical::gateway_session_payload_v2::CaptureStateV2;
use cansim_rust_gateway_experiment::Runtime;
use std::{cell::Cell, collections::VecDeque, rc::Rc};

// Only the external byte port/time are scripted. Both firmware runtime and
// the normal host coordinator/codecs/admission are the actual collaborators.
struct FirmwarePort {
    runtime: Runtime,
    bytes: VecDeque<u8>,
    time: Rc<Cell<u64>>,
    width: usize,
    observed: bool,
}
impl FirmwarePort {
    fn drain(&mut self) {
        while let Some(bytes) = self.runtime.output() {
            self.runtime.complete_write(bytes.len()).unwrap();
            self.bytes.extend(bytes);
        }
    }
}
impl RxSessionV2Port for FirmwarePort {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        for b in bytes {
            self.runtime
                .receive_byte(*b, self.time.get())
                .map_err(|e| format!("{e:?}"))?;
        }
        self.drain();
        if self.runtime.state() == CaptureStateV2::Capturing && !self.observed {
            self.runtime
                .observe(
                    CanFrame::classic_data(
                        CanIdentifier::standard(0x101).unwrap(),
                        &[10, 0, 0x58, 2, 3, 0, 100, 0],
                    )
                    .unwrap(),
                    self.time.get(),
                )
                .unwrap();
            self.observed = true;
            self.drain();
        }
        Ok(())
    }
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, String> {
        let n = buffer.len().min(self.bytes.len()).min(self.width);
        for b in &mut buffer[..n] {
            *b = self.bytes.pop_front().unwrap();
        }
        Ok(n)
    }
}
#[test]
fn actual_rust_firmware_completes_normal_host_receive_and_stop_with_fragmentation() {
    for width in [1, 7, 256] {
        let clock = Rc::new(Cell::new(0));
        let host_clock = clock.clone();
        let port = FirmwarePort {
            runtime: Runtime::new(7, 11),
            bytes: VecDeque::new(),
            time: clock.clone(),
            width,
            observed: false,
        };
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let mut owner = RxSessionV2Owner::open(
            &registry,
            [0x11; 16],
            500_000,
            RxSessionV2Limits::default(),
            || Ok(port),
            move || host_clock.get(),
        )
        .unwrap();
        for _ in 0..512 {
            owner.poll();
            clock.set(clock.get() + 1000);
            if owner.frames() == 1 {
                break;
            }
        }
        assert_eq!(owner.state(), RxSessionV2State::Capturing);
        assert_eq!(owner.frames(), 1);
        assert_eq!(owner.first_fault(), None);
        owner.request_stop();
        for _ in 0..512 {
            owner.poll();
            clock.set(clock.get() + 1000);
            if owner.state() == RxSessionV2State::Stopped {
                break;
            }
        }
        assert_eq!(owner.state(), RxSessionV2State::Stopped);
        let receipt = owner.close();
        assert!(receipt.stop_confirmed);
        assert!(receipt.first_fault.is_none());
    }
}
