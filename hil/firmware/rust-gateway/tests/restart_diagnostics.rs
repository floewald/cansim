//! Actual R5 producer -> production serial adapter; only external stream faked.
use cansim_application::{RxSessionV2Port, RxSessionV2Receipt, RxSessionV2State};
use cansim_esp32_serial::{FirstFaultCapture, SessionV2GuardedSerial};
use cansim_physical::{
    GatewayRequestId, gateway_fault_payload_v2::*, gateway_packet_v2::*,
    gateway_restart_payload_v2::*,
};
use cansim_rust_gateway_experiment::Guarded;
use std::{
    collections::VecDeque,
    io::{self, Read, Write},
    sync::{Arc, Mutex},
};
struct Wire {
    runtime: Guarded,
    queued: VecDeque<u8>,
    writes: Arc<Mutex<Vec<Vec<u8>>>>,
    downgrade: bool,
}
impl Write for Wire {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writes.lock().unwrap().push(bytes.to_vec());
        let bytes = if self.downgrade {
            GatewayPacketV2Codec::encode(&fault_request(GatewayRequestId::new(1001)).unwrap())
        } else {
            bytes.to_vec()
        };
        for b in bytes {
            self.runtime.receive_byte(b, 200).unwrap();
        }
        while let Some(bytes) = self.runtime.output() {
            self.runtime.complete_write(bytes.len()).unwrap();
            self.queued.extend(bytes);
        }
        Ok(self.writes.lock().unwrap().last().unwrap().len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl Read for Wire {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.queued.is_empty() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let n = out.len().min(7).min(self.queued.len());
        for b in &mut out[..n] {
            *b = self.queued.pop_front().unwrap();
        }
        Ok(n)
    }
}
#[test]
fn actual_extended_fault_producer_roundtrips_without_schema_downgrade_or_control() {
    for downgrade in [false, true] {
        let mut runtime = Guarded::new(8, 1);
        let previous = Breadcrumb {
            boot: 7,
            sequence: 12,
            stage: 40,
            phase: ProgressPhase::Entered,
            device_time_us: Some(111),
            error_code: 0,
            alerts: 0,
        };
        runtime.set_restart_diagnostics(RestartDiagnostics {
            reset_reason: 5,
            disposition: RetentionDisposition::Valid,
            previous: Some(previous),
        });
        runtime.record_first_fault(FirstFault {
            reason: FaultReason::CanAlert,
            stage: FaultStage::Alerts,
            device_time_us: Some(123),
            error_code: -1102,
            alerts: Some(0x200),
            status: Err(258),
        });
        runtime.source_failed(123);
        let capture = FirstFaultCapture::new(GatewayRequestId::new(1001))
            .unwrap()
            .with_restart();
        let writes = Arc::new(Mutex::new(vec![]));
        let mut port = SessionV2GuardedSerial::new(Wire {
            runtime,
            queued: VecDeque::new(),
            writes: writes.clone(),
            downgrade,
        })
        .with_first_fault_diagnostics(capture.clone());
        let receipt = RxSessionV2Receipt {
            state: RxSessionV2State::Failed,
            stop_confirmed: false,
            frames: 0,
            records: vec![],
            first_fault: Some("original failure".into()),
            omitted_records: 0,
            omitted_bytes: 0,
        };
        port.inspect_first_fault(&receipt);
        let result = capture.snapshot();
        assert_eq!(
            result.status,
            if downgrade { "unavailable" } else { "report" }
        );
        assert_eq!(
            result.restart.and_then(|r| r.previous),
            if downgrade { None } else { Some(previous) }
        );
        assert_eq!(writes.lock().unwrap().len(), 1);
        assert_eq!(
            GatewayPacketV2Codec::decode_framed(&writes.lock().unwrap()[0])
                .unwrap()
                .payload(),
            [2]
        );
        port.inspect_first_fault(&receipt);
        assert_eq!(writes.lock().unwrap().len(), 1);
        assert_eq!(receipt.state, RxSessionV2State::Failed);
    }
}
