use cansim_esp32_serial::{
    CaptureLimits, DiagnosticCapture, DiagnosticOperation, DiagnosticOutcome, DiagnosticSerial,
    TruncationReason,
};
use std::{
    collections::VecDeque,
    io::{self, Read, Write},
};

#[derive(Default)]
struct Stream {
    reads: VecDeque<io::Result<Vec<u8>>>,
    writes: VecDeque<io::Result<usize>>,
    written: Vec<u8>,
    flush_error: bool,
    calls: usize,
}
impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.calls += 1;
        let bytes = self.reads.pop_front().unwrap_or(Ok(vec![]))?;
        assert!(bytes.len() <= buf.len());
        buf[..bytes.len()].copy_from_slice(&bytes);
        Ok(bytes.len())
    }
}
impl Write for Stream {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        let n = self.writes.pop_front().unwrap_or(Ok(bytes.len()))?;
        self.written.extend_from_slice(&bytes[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.calls += 1;
        if self.flush_error {
            Err(io::ErrorKind::BrokenPipe.into())
        } else {
            Ok(())
        }
    }
}
fn capture(events: usize, bytes: usize, us: u64) -> DiagnosticCapture {
    DiagnosticCapture::new(CaptureLimits::new(events, bytes, us).unwrap())
}
fn stream(port: Stream, capture: &DiagnosticCapture) -> DiagnosticSerial<Stream> {
    let mut time = 0;
    DiagnosticSerial::with_clock(port, capture.clone(), move || {
        time += 1;
        time
    })
}

#[test]
fn original_chunks_idle_eof_and_errors_are_transparent_and_ordered() {
    let journal = capture(10, 100, 100);
    let mut port = stream(
        Stream {
            reads: VecDeque::from([
                Ok(vec![3, 0, 255]),
                Err(io::ErrorKind::TimedOut.into()),
                Ok(vec![]),
                Err(io::ErrorKind::BrokenPipe.into()),
            ]),
            ..Stream::default()
        },
        &journal,
    );
    let mut buf = [0; 8];
    assert_eq!(port.read(&mut buf).unwrap(), 3);
    assert_eq!(&buf[..3], &[3, 0, 255]);
    assert_eq!(
        port.read(&mut buf).unwrap_err().kind(),
        io::ErrorKind::TimedOut
    );
    assert_eq!(port.read(&mut buf).unwrap(), 0);
    assert_eq!(
        port.read(&mut buf).unwrap_err().kind(),
        io::ErrorKind::BrokenPipe
    );
    let snapshot = journal.snapshot().unwrap();
    assert_eq!(snapshot.records.len(), 4);
    assert_eq!(snapshot.records[0].bytes, [3, 0, 255]);
    assert!(
        snapshot
            .records
            .iter()
            .all(|r| r.operation == DiagnosticOperation::Read)
    );
    assert_eq!(
        snapshot
            .records
            .iter()
            .map(|r| (r.started_us, r.finished_us))
            .collect::<Vec<_>>(),
        [(1, 2), (3, 4), (5, 6), (7, 8)]
    );
    assert_eq!(snapshot.records[2].outcome, DiagnosticOutcome::Ok(0));
    assert_eq!(snapshot.retained_bytes, 3);
    assert!(snapshot.truncation.is_none());
    assert_eq!(port.into_inner().calls, 4);
}

#[test]
fn partial_write_failure_and_flush_uncertainty_preserve_exact_offered_bytes() {
    let journal = capture(10, 100, 100);
    let mut port = stream(
        Stream {
            writes: VecDeque::from([Ok(2), Err(io::ErrorKind::BrokenPipe.into())]),
            flush_error: true,
            ..Stream::default()
        },
        &journal,
    );
    assert_eq!(
        port.write_all(&[10, 20, 30, 40]).unwrap_err().kind(),
        io::ErrorKind::BrokenPipe
    );
    assert!(port.flush().is_err());
    let s = journal.snapshot().unwrap();
    assert_eq!(s.records.len(), 3);
    assert_eq!(s.records[0].bytes, [10, 20, 30, 40]);
    assert_eq!(s.records[0].outcome, DiagnosticOutcome::Ok(2));
    assert_eq!(s.records[1].bytes, [30, 40]);
    assert!(matches!(
        s.records[1].outcome,
        DiagnosticOutcome::Error {
            kind: io::ErrorKind::BrokenPipe,
            ..
        }
    ));
    assert_eq!(s.records[2].operation, DiagnosticOperation::Flush);
    assert!(matches!(
        s.records[2].outcome,
        DiagnosticOutcome::Error { .. }
    ));
    assert_eq!(port.into_inner().written, [10, 20]);
}

#[test]
fn limits_keep_a_whole_event_prefix_without_changing_subsequent_io() {
    for (events, bytes, us, reason) in [
        (1, 100, 100, TruncationReason::EventLimit),
        (10, 2, 100, TruncationReason::ByteLimit),
        (10, 100, 2, TruncationReason::TimeLimit),
    ] {
        let journal = capture(events, bytes, us);
        let mut port = stream(Stream::default(), &journal);
        assert_eq!(port.write(&[1, 2]).unwrap(), 2);
        assert_eq!(port.write(&[3]).unwrap(), 1);
        assert_eq!(port.write(&[4]).unwrap(), 1);
        let s = journal.snapshot().unwrap();
        assert_eq!(s.records.len(), 1);
        assert_eq!(s.retained_bytes, 2);
        assert_eq!(s.truncation.unwrap().reason, reason);
        assert_eq!(port.into_inner().written, [1, 2, 3, 4]);
    }
    for (events, bytes, us) in [
        (0, 1, 1),
        (1, 0, 1),
        (1, 1, 0),
        (16385, 1, 1),
        (1, 1048577, 1),
        (1, 1, 120000001),
    ] {
        assert!(CaptureLimits::new(events, bytes, us).is_err());
    }
    let journal = capture(1, 1, 1);
    let mut port = stream(Stream::default(), &journal);
    port.write_all(&[1, 2]).unwrap();
    assert!(journal.snapshot().unwrap().records.is_empty());
}

#[test]
fn export_is_exact_hex_and_reports_truncation_or_writer_failure() {
    let journal = capture(1, 10, 100);
    let mut port = stream(Stream::default(), &journal);
    port.write_all(&[0, 255, 10]).unwrap();
    port.flush().unwrap();
    let s = journal.snapshot().unwrap();
    let mut text = vec![];
    s.write_text(&mut text).unwrap();
    let text = String::from_utf8(text).unwrap();
    assert!(text.contains("cansim-serial-diagnostic-v1"));
    assert!(text.contains("write ok:3 00ff0a"));
    assert!(text.contains("EventLimit"));
    struct Broken;
    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::WriteZero.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    assert_eq!(
        s.write_text(&mut Broken).unwrap_err().kind(),
        io::ErrorKind::WriteZero
    );
}

#[test]
fn clock_regression_and_successful_partial_writes_have_honest_near_misses() {
    let journal = capture(10, 100, 100);
    let mut times = VecDeque::from([1, 2, 1, 3]);
    let mut port = DiagnosticSerial::with_clock(Stream::default(), journal.clone(), move || {
        times.pop_front().unwrap()
    });
    port.write_all(&[1]).unwrap();
    port.flush().unwrap();
    assert_eq!(
        journal.snapshot().unwrap().truncation.unwrap().reason,
        TruncationReason::ClockRegression
    );

    let journal = capture(10, 100, 100);
    let mut port = stream(
        Stream {
            writes: VecDeque::from([Ok(1), Ok(2)]),
            ..Stream::default()
        },
        &journal,
    );
    port.write_all(&[1, 2, 3]).unwrap();
    port.flush().unwrap();
    let s = journal.snapshot().unwrap();
    assert!(s.truncation.is_none());
    assert_eq!(
        s.records.iter().map(|r| r.outcome).collect::<Vec<_>>(),
        [
            DiagnosticOutcome::Ok(1),
            DiagnosticOutcome::Ok(2),
            DiagnosticOutcome::Ok(0)
        ]
    );
    assert_eq!(s.records[1].bytes, [2, 3]);
    assert_eq!(port.into_inner().written, [1, 2, 3]);
}

#[test]
fn real_codec_keeps_fault_and_valid_tail_with_original_read_and_retry_evidence() {
    use cansim_application::{MotorH2DuplexPort, MotorH2Intake};
    use cansim_core::AdapterId;
    use cansim_esp32_serial::{Esp32H2Duplex, Esp32H2GatewaySerial, Esp32H2SerialError};
    use cansim_physical::*;
    let packet = |kind, id, seq: u64, body: Vec<u8>| {
        GatewayPacketCodec::encode(
            &GatewayPacket::new(
                GatewayProtocolVersion::V1,
                kind,
                0,
                GatewayRequestId::new(id),
                [
                    11_u64.to_le_bytes().to_vec(),
                    12_u64.to_le_bytes().to_vec(),
                    seq.to_le_bytes().to_vec(),
                    seq.to_le_bytes().to_vec(),
                    vec![0],
                    body,
                ]
                .concat(),
            )
            .unwrap(),
        )
    };
    let cap = packet(
        GatewayPacketType::Capabilities,
        1,
        0,
        [500_000_u32.to_le_bytes().to_vec(), vec![1]].concat(),
    );
    let status = packet(
        GatewayPacketType::GatewayEvent,
        0,
        1,
        vec![1, 0, 1, 1, 8, 10, 0, 0xd5, 2, 3, 0, 100, 0],
    );
    let bytes = [vec![255, 0], cap, status].concat();
    let journal = capture(100, 1000, 1000);
    let observed = stream(
        Stream {
            reads: VecDeque::from([Ok(bytes[..3].to_vec()), Ok(bytes[3..].to_vec())]),
            ..Stream::default()
        },
        &journal,
    );
    let mut duplex = Esp32H2Duplex::new(Esp32H2GatewaySerial::new(
        observed,
        AdapterId::new(1),
        PhysicalChannelId::new(0),
    ))
    .unwrap();
    let mut facts = duplex.poll(HostReceiptTimeUs::new(500_000)).unwrap();
    facts.extend(duplex.poll(HostReceiptTimeUs::new(500_001)).unwrap());
    assert!(matches!(
        facts.as_slice(),
        [
            MotorH2Intake::Fault(_),
            MotorH2Intake::Observation(PhysicalGatewayEvent::Capabilities(_)),
            MotorH2Intake::Observation(PhysicalGatewayEvent::CanFrameObserved(_))
        ]
    ));
    use cansim_application::PhysicalMotorH2ControlPort;
    assert!(matches!(
        duplex.begin_arm(GatewayRequestId::new(9)),
        Err(Esp32H2SerialError::ObservationFaultLatched)
    ));
    let accepted = duplex.into_inner().into_inner().written;
    let request =
        GatewayPacketCodec::encode(&capability_request(GatewayRequestId::new(1)).unwrap());
    assert_eq!(accepted, request.repeat(2));
    let s = journal.snapshot().unwrap();
    assert!(s.truncation.is_none());
    assert_eq!(
        s.records.iter().map(|r| r.operation).collect::<Vec<_>>(),
        [
            DiagnosticOperation::Write,
            DiagnosticOperation::Flush,
            DiagnosticOperation::Write,
            DiagnosticOperation::Flush,
            DiagnosticOperation::Read,
            DiagnosticOperation::Read
        ]
    );
    assert_eq!(s.records[0].bytes, request);
    assert_eq!(s.records[2].bytes, s.records[0].bytes);
    assert_eq!(s.records[4].bytes, bytes[..3]);
    assert_eq!(s.records[5].bytes, bytes[3..]);
    // Read boundaries alone suffice to replay exact ingress without generating
    // a replacement packet or consulting the derived console facts.
    let mut decoder = GatewayPacketStreamDecoder::new();
    let replay: Vec<_> = s
        .records
        .iter()
        .filter(|r| r.operation == DiagnosticOperation::Read)
        .flat_map(|r| decoder.push(&r.bytes))
        .collect();
    assert_eq!(replay.len(), 3);
    assert!(replay[0].is_err());
    assert_eq!(
        replay[1].as_ref().unwrap().packet_type(),
        GatewayPacketType::Capabilities
    );
    assert_eq!(
        replay[1].as_ref().unwrap().request_id(),
        GatewayRequestId::new(1)
    );
    assert_eq!(
        replay[2].as_ref().unwrap().packet_type(),
        GatewayPacketType::GatewayEvent
    );
}
