use cansim_application::{
    ConnectionReservationRegistry, RxSessionV2Limits, RxSessionV2Owner, RxSessionV2Port,
    RxSessionV2State,
};
use cansim_esp32_serial::{FirstFaultCapture, SessionV2GuardedSerial};
use cansim_physical::{
    GatewayRequestId, gateway_fault_payload_v2::*, gateway_packet_v2::*,
    gateway_session_payload_v2::*,
};
use std::{
    collections::VecDeque,
    io::{self, Read, Write},
    sync::{Arc, Mutex},
};
struct Wire {
    queued: VecDeque<u8>,
    writes: Arc<Mutex<Vec<GatewayPacketV2Type>>>,
}
impl Write for Wire {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let p = GatewayPacketV2Codec::decode_framed(bytes).unwrap();
        self.writes.lock().unwrap().push(p.packet_type());
        let reply = if p.packet_type() == GatewayPacketV2Type::Discover {
            SessionPayloadV2::DiscoveryReport(DiscoveryReportV2 {
                boot: 7,
                configuration: 1,
                capture_epoch: 0,
                state: CaptureStateV2::Failed,
                nominal_bitrate_bps: 500000,
            })
            .to_packet(p.request_id())
            .unwrap()
        } else {
            FaultReport {
                boot: 7,
                configuration: 1,
                capture_epoch: 0,
                first: Some(FirstFault {
                    reason: FaultReason::CanAlert,
                    stage: FaultStage::Alerts,
                    device_time_us: Some(123),
                    error_code: -1102,
                    alerts: Some(0x200),
                    status: Err(258),
                }),
            }
            .to_packet(p.request_id())
            .unwrap()
        };
        self.queued.extend(GatewayPacketV2Codec::encode(&reply));
        Ok(bytes.len())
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
            *b = self.queued.pop_front().unwrap()
        }
        Ok(n)
    }
}
#[test]
fn optional_inspection_preserves_original_failure_and_default_close_has_no_query() {
    for inspect in [false, true] {
        let capture = FirstFaultCapture::new(GatewayRequestId::new(1001)).unwrap();
        let writes = Arc::new(Mutex::new(vec![]));
        let port = SessionV2GuardedSerial::new(Wire {
            queued: VecDeque::new(),
            writes: writes.clone(),
        })
        .with_first_fault_diagnostics(capture.clone());
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let mut owner = RxSessionV2Owner::open_guarded_observer(
            &registry,
            [1; 16],
            500000,
            RxSessionV2Limits::default(),
            || Ok(port),
            || 0,
        )
        .unwrap();
        for _ in 0..100 {
            owner.poll();
            if owner.state() == RxSessionV2State::Failed {
                break;
            }
        }
        let receipt = if inspect {
            owner
                .close_with_diagnostics(|p, r| p.inspect_first_fault(r))
                .0
        } else {
            owner.close()
        };
        assert_eq!(receipt.state, RxSessionV2State::Failed);
        assert!(receipt.first_fault.unwrap().contains("Failed"));
        assert_eq!(writes.lock().unwrap().len(), if inspect { 2 } else { 1 });
        let state = capture.snapshot();
        assert_eq!(state.report.is_some(), inspect);
        if inspect {
            assert_eq!(state.report.unwrap().first.unwrap().alerts, Some(0x200));
        }
    }
}
#[test]
fn expired_original_prefix_does_not_claim_query_bytes_or_suppress_typed_report() {
    use cansim_esp32_serial::{CaptureLimits, DiagnosticCapture, DiagnosticSerial};
    let raw = DiagnosticCapture::new(CaptureLimits::new(4096, 65536, 30_000_000).unwrap());
    let typed = FirstFaultCapture::new(GatewayRequestId::new(1001)).unwrap();
    let writes = Arc::new(Mutex::new(vec![]));
    let io = DiagnosticSerial::with_clock(
        Wire {
            queued: VecDeque::new(),
            writes: writes.clone(),
        },
        raw.clone(),
        || 31_000_000,
    );
    let port = SessionV2GuardedSerial::new(io).with_first_fault_diagnostics(typed.clone());
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let mut owner = RxSessionV2Owner::open_guarded_observer(
        &registry,
        [1; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(port),
        || 0,
    )
    .unwrap();
    for _ in 0..100 {
        owner.poll();
        if owner.state() == RxSessionV2State::Failed {
            break;
        }
    }
    owner.close_with_diagnostics(|p, r| p.inspect_first_fault(r));
    assert_eq!(typed.snapshot().status, "report");
    assert_eq!(writes.lock().unwrap().len(), 2);
    let snapshot = raw.snapshot().unwrap();
    assert!(snapshot.records.is_empty());
    assert!(snapshot.truncation.is_some());
}

#[derive(Clone, Copy, Debug)]
enum Failure {
    None,
    Write,
    PartialWrite,
    Flush,
    Read,
}
struct Script {
    input: VecDeque<u8>,
    writes: Arc<Mutex<Vec<GatewayPacketV2Type>>>,
    failure: Failure,
    read_limit: usize,
}
impl Write for Script {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        // An ordinary write_all may finish a partial prefix with another call;
        // model an error on that tail, not a second complete framed request.
        if matches!(self.failure, Failure::PartialWrite) && bytes.len() == 1 {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let packet = GatewayPacketV2Codec::decode_framed(bytes).unwrap();
        self.writes.lock().unwrap().push(packet.packet_type());
        match self.failure {
            Failure::Write => Err(io::ErrorKind::BrokenPipe.into()),
            Failure::PartialWrite => Ok(bytes.len() - 1),
            _ => Ok(bytes.len()),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        if matches!(self.failure, Failure::Flush) {
            Err(io::ErrorKind::BrokenPipe.into())
        } else {
            Ok(())
        }
    }
}
impl Read for Script {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        if matches!(self.failure, Failure::Read) {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        if self.input.is_empty() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let n = bytes.len().min(self.input.len()).min(self.read_limit);
        for byte in &mut bytes[..n] {
            *byte = self.input.pop_front().unwrap();
        }
        Ok(n)
    }
}
fn failed_receipt() -> cansim_application::RxSessionV2Receipt {
    // Obtain an actual failed application receipt; inspection cannot manufacture
    // a source transition or amend its original error.
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let port = SessionV2GuardedSerial::new(Wire {
        queued: VecDeque::new(),
        writes: Arc::default(),
    });
    let mut owner = RxSessionV2Owner::open_guarded_observer(
        &registry,
        [1; 16],
        500000,
        RxSessionV2Limits::default(),
        || Ok(port),
        || 0,
    )
    .unwrap();
    for _ in 0..100 {
        owner.poll();
        if owner.state() == RxSessionV2State::Failed {
            break;
        }
    }
    let receipt = owner.close();
    assert_eq!(receipt.state, RxSessionV2State::Failed);
    receipt
}
fn discovery(boot: u64) -> Vec<u8> {
    GatewayPacketV2Codec::encode(
        &SessionPayloadV2::DiscoveryReport(DiscoveryReportV2 {
            boot,
            configuration: 1,
            capture_epoch: 0,
            state: CaptureStateV2::Failed,
            nominal_bitrate_bps: 500000,
        })
        .to_packet(GatewayRequestId::new(1))
        .unwrap(),
    )
}
type WriteLog = Arc<Mutex<Vec<GatewayPacketV2Type>>>;
fn scripted(
    failure: Failure,
    input: Vec<u8>,
) -> (SessionV2GuardedSerial<Script>, FirstFaultCapture, WriteLog) {
    let result = FirstFaultCapture::new(GatewayRequestId::new(1001)).unwrap();
    let writes = Arc::default();
    let port = SessionV2GuardedSerial::new(Script {
        input: input.into(),
        failure,
        writes: Arc::clone(&writes),
        read_limit: discovery(7).len(),
    })
    .with_first_fault_diagnostics(result.clone());
    (port, result, writes)
}
#[test]
fn uncertain_original_io_inhibits_inspection_without_any_query() {
    let original = failed_receipt();
    let request = GatewayPacketV2Codec::encode(
        &SessionPayloadV2::Discover
            .to_packet(GatewayRequestId::new(1))
            .unwrap(),
    );
    for failure in [
        Failure::Write,
        Failure::PartialWrite,
        Failure::Flush,
        Failure::Read,
    ] {
        let (mut port, result, writes) = scripted(failure, vec![]);
        if matches!(failure, Failure::Read) {
            assert!(port.read(&mut [0; 256]).is_err());
        } else {
            assert!(port.write_frame(&request).is_err());
        }
        let before = writes.lock().unwrap().len();
        port.inspect_first_fault(&original);
        assert_eq!(writes.lock().unwrap().len(), before, "{failure:?}");
        let snapshot = result.snapshot();
        assert_eq!(snapshot.status, "unavailable");
        assert!(snapshot.error.unwrap().contains("inhibited"));
    }
}
#[test]
fn uncertain_query_is_attempted_once_and_never_replayed() {
    let original = failed_receipt();
    for failure in [Failure::Write, Failure::PartialWrite, Failure::Flush] {
        let (mut port, result, writes) = scripted(failure, discovery(7));
        port.read(&mut [0; 256]).unwrap();
        port.inspect_first_fault(&original);
        port.inspect_first_fault(&original);
        assert_eq!(*writes.lock().unwrap(), [GatewayPacketV2Type::FaultQuery]);
        assert_eq!(result.snapshot().status, "unavailable", "{failure:?}");
    }
}
#[test]
fn invalid_or_uncorrelated_report_cannot_be_repaired_by_later_good_reply() {
    let original = failed_receipt();
    let valid = FaultReport {
        boot: 7,
        configuration: 1,
        capture_epoch: 0,
        first: None,
    }
    .to_packet(GatewayRequestId::new(1001))
    .unwrap();
    let invalid = [
        FaultReport {
            boot: 7,
            configuration: 1,
            capture_epoch: 0,
            first: None,
        }
        .to_packet(GatewayRequestId::new(1002))
        .unwrap(),
        FaultReport {
            boot: 8,
            configuration: 1,
            capture_epoch: 0,
            first: None,
        }
        .to_packet(GatewayRequestId::new(1001))
        .unwrap(),
        GatewayPacketV2::new(
            GatewayPacketV2Type::FaultReport,
            GatewayRequestId::new(1001),
            vec![1],
        )
        .unwrap(),
    ];
    for invalid in invalid {
        let mut input = discovery(7);
        input.extend(GatewayPacketV2Codec::encode(&invalid));
        input.extend(GatewayPacketV2Codec::encode(&valid));
        let (mut port, result, writes) = scripted(Failure::None, input);
        port.read(&mut [0; 256]).unwrap();
        port.inspect_first_fault(&original);
        port.inspect_first_fault(&original);
        assert_eq!(result.snapshot().status, "unavailable");
        assert_eq!(*writes.lock().unwrap(), [GatewayPacketV2Type::FaultQuery]);
    }
}
#[test]
fn conflicting_original_boot_inhibits_query() {
    let original = failed_receipt();
    let mut input = discovery(7);
    input.extend(discovery(8));
    let (mut port, result, writes) = scripted(Failure::None, input);
    port.read(&mut [0; 256]).unwrap();
    port.read(&mut [0; 256]).unwrap();
    port.inspect_first_fault(&original);
    assert!(writes.lock().unwrap().is_empty());
    assert!(
        result
            .snapshot()
            .error
            .unwrap()
            .contains("conflicting original boot")
    );
}
