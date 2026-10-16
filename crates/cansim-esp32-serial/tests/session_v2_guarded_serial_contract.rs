//! Transport grammar only: valid bytes are not application/device permission.
use cansim_application::RxSessionV2Port;
use cansim_esp32_serial::{
    SessionV2GuardedSerial, SessionV2RxSerial, open_session_v2_guarded_explicit,
};
use cansim_physical::{
    GatewayRequestId,
    gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Codec},
};
use std::{
    io::{self, Read, Write},
    sync::{Arc, Mutex},
};

#[derive(Default)]
struct State {
    written: Vec<u8>,
    writes: usize,
    flushes: usize,
    partial_fail: bool,
    flush_fail: bool,
    read_error: Option<io::ErrorKind>,
    eof: bool,
}
#[derive(Clone, Default)]
struct Stream(Arc<Mutex<State>>);
impl Write for Stream {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let mut s = self.0.lock().unwrap();
        s.writes += 1;
        if s.partial_fail && !s.written.is_empty() {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let n = b.len().min(3);
        s.written.extend_from_slice(&b[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        let mut s = self.0.lock().unwrap();
        s.flushes += 1;
        if s.flush_fail {
            Err(io::ErrorKind::BrokenPipe.into())
        } else {
            Ok(())
        }
    }
}
impl Read for Stream {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        let s = self.0.lock().unwrap();
        if let Some(e) = s.read_error {
            return Err(e.into());
        }
        if s.eof {
            return Ok(0);
        }
        b.fill(0x55);
        Ok(b.len())
    }
}
fn vector(text: &str, key: &str) -> Vec<u8> {
    let hex = text
        .lines()
        .find_map(|l| l.strip_prefix(&format!("{key} ")))
        .unwrap();
    hex.as_bytes()
        .chunks_exact(2)
        .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
        .collect()
}
fn capture(key: &str) -> Vec<u8> {
    vector(
        include_str!("../../../hil/fixtures/session-v2-rx-cli.hex"),
        key,
    )
}
fn tx(key: &str) -> Vec<u8> {
    vector(
        include_str!("../../../hil/fixtures/gateway-tx-payload-v2.hex"),
        key,
    )
}
#[test]
fn explicit_guarded_transport_forwards_capture_and_fixed_tx_bytes_but_rx_still_refuses_tx() {
    for bytes in [
        capture("write.0"),
        capture("write.1"),
        capture("write.2"),
        tx("arm"),
        tx("move_min"),
        tx("move_max"),
        tx("disarm"),
    ] {
        let stream = Stream::default();
        let state = stream.0.clone();
        let mut port = SessionV2GuardedSerial::new(stream);
        port.write_frame(&bytes).unwrap();
        let s = state.lock().unwrap();
        assert_eq!(s.written, bytes);
        assert_eq!(s.flushes, 1);
    }
    for key in ["arm", "move_min", "move_max", "disarm"] {
        let stream = Stream::default();
        let state = stream.0.clone();
        assert!(
            SessionV2RxSerial::new(stream)
                .write_frame(&tx(key))
                .is_err()
        );
        assert_eq!(state.lock().unwrap().writes, 0);
    }
}
#[test]
fn results_malformed_and_crc_correct_semantic_near_misses_never_reach_serial() {
    let mut bad = vec![capture("read.0"), capture("read.2"), vec![1, 2, 0]];
    bad.push(cansim_physical::GatewayPacketCodec::encode(
        &cansim_physical::capability_request(GatewayRequestId::new(1)).unwrap(),
    ));
    let original = GatewayPacketV2Codec::decode_framed(&tx("move_min")).unwrap();
    for payload in {
        let body = original.payload().to_vec();
        let mut disabled = body.clone();
        *disabled.last_mut().unwrap() = 0;
        let mut oversized = body.clone();
        oversized[57..59].copy_from_slice(&1001u16.to_le_bytes());
        let mut trailing = body.clone();
        trailing.push(0);
        let mut no_grant = body.clone();
        no_grant[41..57].fill(0);
        [disabled, oversized, trailing, no_grant, body[..40].to_vec()]
    } {
        bad.push(GatewayPacketV2Codec::encode(
            &GatewayPacketV2::new(original.packet_type(), original.request_id(), payload).unwrap(),
        ));
    }
    bad.push(GatewayPacketV2Codec::encode(
        &GatewayPacketV2::new(
            original.packet_type(),
            GatewayRequestId::new(0),
            original.payload().to_vec(),
        )
        .unwrap(),
    ));
    let stream = Stream::default();
    let state = stream.0.clone();
    let mut port = SessionV2GuardedSerial::new(stream);
    for bytes in bad {
        assert!(port.write_frame(&bytes).is_err());
    }
    let s = state.lock().unwrap();
    assert_eq!(s.writes, 0);
    assert_eq!(s.flushes, 0);
}
#[test]
fn serial_failure_is_uncertain_not_retried_and_read_batches_remain_bounded() {
    for partial in [false, true] {
        let stream = Stream::default();
        let state = stream.0.clone();
        {
            let mut s = state.lock().unwrap();
            s.partial_fail = partial;
            s.flush_fail = !partial;
        }
        let mut port = SessionV2GuardedSerial::new(stream);
        assert!(
            port.write_frame(&tx("arm"))
                .unwrap_err()
                .contains("uncertain")
        );
        let s = state.lock().unwrap();
        if partial {
            assert_eq!(s.writes, 2);
            assert_eq!(s.written.len(), 3);
            assert_eq!(s.flushes, 0);
        } else {
            assert_eq!(s.written, tx("arm"));
            assert_eq!(s.flushes, 1);
        }
    }
    let stream = Stream::default();
    let state = stream.0.clone();
    let mut port = SessionV2GuardedSerial::new(stream);
    let mut b = [0; 512];
    assert_eq!(port.read(&mut b).unwrap(), 256);
    for e in [
        io::ErrorKind::TimedOut,
        io::ErrorKind::WouldBlock,
        io::ErrorKind::Interrupted,
    ] {
        state.lock().unwrap().read_error = Some(e);
        assert_eq!(port.read(&mut b).unwrap(), 0);
    }
    state.lock().unwrap().read_error = Some(io::ErrorKind::BrokenPipe);
    assert!(port.read(&mut b).is_err());
    {
        let mut s = state.lock().unwrap();
        s.read_error = None;
        s.eof = true;
    }
    assert!(port.read(&mut b).is_err());
}
#[test]
fn invalid_endpoints_refuse_without_attempting_os_open() {
    for path in [
        String::new(),
        " port".into(),
        "port\n".into(),
        "x".repeat(257),
    ] {
        assert!(
            open_session_v2_guarded_explicit(&path)
                .err()
                .unwrap()
                .contains("explicit bounded serial endpoint")
        );
    }
}

#[test]
fn optional_diagnostics_observe_original_io_without_a_second_reader_or_constructor_write() {
    use cansim_esp32_serial::{
        CaptureLimits, DiagnosticCapture, DiagnosticOperation, DiagnosticOutcome,
    };
    let stream = Stream::default();
    let state = stream.0.clone();
    let capture = DiagnosticCapture::new(CaptureLimits::new(256, 4096, 1_000_000).unwrap());
    let mut port = SessionV2GuardedSerial::new(stream).with_diagnostics(capture.clone());
    assert_eq!(state.lock().unwrap().writes, 0);
    port.write_frame(&tx("arm")).unwrap();
    let mut b = [0; 16];
    assert_eq!(port.read(&mut b).unwrap(), 16);
    let snapshot = capture.snapshot().unwrap();
    assert!(snapshot.truncation.is_none());
    let accepted: Vec<_> = snapshot
        .records
        .iter()
        .filter(|r| r.operation == DiagnosticOperation::Write)
        .flat_map(|r| {
            let DiagnosticOutcome::Ok(n) = r.outcome else {
                panic!("expected accepted bytes")
            };
            r.bytes[..n].to_vec()
        })
        .collect();
    assert_eq!(accepted, tx("arm"));
    assert_eq!(state.lock().unwrap().written, accepted);
    assert_eq!(snapshot.records.last().unwrap().bytes, vec![0x55; 16]);
}
