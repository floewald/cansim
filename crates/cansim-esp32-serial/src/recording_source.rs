//! Bounded H1 intake for the application-owned recording worker.

use std::io::{Read, Write};
use std::time::Duration;

use cansim_application::{
    PhysicalRecordingSource, PhysicalRecordingSourceError, PhysicalStreamSourceFailure,
};
use cansim_core::AdapterId;
use cansim_physical::{
    GatewayRequestId, HostReceiptTimeUs, PhysicalChannelId, PhysicalGatewayEvent,
};

use crate::{Esp32GatewaySerial, Esp32SerialError, open_explicit};

const CAPABILITY_REQUEST: GatewayRequestId = GatewayRequestId::new(1);
const CAPABILITY_RETRY_INTERVAL_US: u64 = 500_000;
const MAX_CAPABILITY_ATTEMPTS: u8 = 3;
const RECORDING_READ_TIMEOUT: Duration = Duration::from_millis(50);

/// Receive-only H1 source owned by the application's background worker.
///
/// Supplied streams must bound their reads (target <=50 ms), as the explicit
/// OS opener does. One poll performs at most one 256-byte read and one empty
/// capability request; it cannot reset/reopen the transport or send CAN.
#[derive(Debug)]
pub struct Esp32RecordingSource<P> {
    serial: Esp32GatewaySerial<P>,
    capability_attempts: u8,
    capability_seen: bool,
}

impl<P: Read + Write + Send + 'static> Esp32RecordingSource<P> {
    /// Sends the initial correlated capability request on the supplied stream.
    /// Success means the request was written, not that capability was observed.
    pub fn new(mut serial: Esp32GatewaySerial<P>) -> Result<Self, PhysicalRecordingSourceError> {
        serial
            .begin_capabilities(CAPABILITY_REQUEST)
            .map_err(|error| source_error(PhysicalStreamSourceFailure::Handshake, error))?;
        Ok(Self {
            serial,
            capability_attempts: 1,
            capability_seen: false,
        })
    }
}

impl<P: Read + Write + Send + 'static> PhysicalRecordingSource for Esp32RecordingSource<P> {
    fn poll(
        &mut self,
        received_at: HostReceiptTimeUs,
    ) -> Result<Vec<PhysicalGatewayEvent>, PhysicalRecordingSourceError> {
        // This is the worker's start-relative clock, including factory time,
        // never device time or a new clock started at this source's first poll.
        if !self.capability_seen
            && self.capability_attempts < MAX_CAPABILITY_ATTEMPTS
            && received_at.value()
                >= u64::from(self.capability_attempts) * CAPABILITY_RETRY_INTERVAL_US
        {
            // Count the attempt even on partial/failed writes. Retry before
            // reading so a write failure cannot discard consumed raw evidence.
            // The existing retry preserves partial packets and receive scope.
            self.capability_attempts += 1;
            self.serial
                .retry_capabilities(CAPABILITY_REQUEST)
                .map_err(|error| source_error(PhysicalStreamSourceFailure::Handshake, error))?;
        }
        let events = self
            .serial
            .read_once(received_at)
            .map_err(|error| source_error(PhysicalStreamSourceFailure::Read, error))?;
        self.capability_seen |= events
            .iter()
            .any(|event| matches!(event, PhysicalGatewayEvent::Capabilities(_)));
        Ok(events)
    }
}

/// Opens only the selected port, with a 50 ms read timeout, then writes the
/// receive-only handshake. The caller must acquire its gateway lease first.
pub fn open_recording_explicit(
    path: &str,
    adapter: AdapterId,
    channel: PhysicalChannelId,
) -> Result<Esp32RecordingSource<Box<dyn serialport::SerialPort>>, PhysicalRecordingSourceError> {
    let serial = open_explicit(path, adapter, channel, RECORDING_READ_TIMEOUT)
        .map_err(|error| source_error(PhysicalStreamSourceFailure::Open, error))?;
    Esp32RecordingSource::new(serial)
}

fn source_error(
    stage: PhysicalStreamSourceFailure,
    error: Esp32SerialError,
) -> PhysicalRecordingSourceError {
    PhysicalRecordingSourceError::new(stage, error.to_string())
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::io;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    };

    use cansim_application::{
        BackgroundPhysicalRecordingOwner, PhysicalStreamCaptureState, RecordingStorageSettings,
    };

    use cansim_physical::{
        DeviceTimestampProvenance, GatewayPacket, GatewayPacketCodec, GatewayPacketStreamDecoder,
        GatewayPacketType, GatewayProtocolVersion, HostProtocolFaultKind, PhysicalHistorySource,
    };

    use super::*;

    const ADAPTER: AdapterId = AdapterId::new(7);
    const CHANNEL: PhysicalChannelId = PhysicalChannelId::new(0);

    #[derive(Debug)]
    enum ReadStep {
        Bytes(VecDeque<u8>),
        Error(io::ErrorKind),
    }

    #[derive(Debug, Default)]
    struct ScriptedPort {
        reads: VecDeque<ReadStep>,
        written: Vec<u8>,
        read_calls: usize,
        write_calls: usize,
        flush_calls: usize,
        fail_write: Option<usize>,
        fail_flush: Option<usize>,
        next_read: Option<mpsc::Sender<()>>,
        release_read: Option<mpsc::Receiver<()>>,
        _close: Option<ClosingState>,
    }

    #[derive(Debug)]
    struct ClosingState {
        closing: Option<mpsc::Sender<()>>,
        release_close: Option<mpsc::Receiver<()>>,
        closed: Option<Arc<AtomicBool>>,
    }

    impl Read for ScriptedPort {
        fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
            self.read_calls += 1;
            if self.read_calls == 2 {
                if let Some(next_read) = self.next_read.take() {
                    next_read.send(()).unwrap();
                }
                if let Some(release) = self.release_read.take() {
                    release.recv_timeout(Duration::from_secs(5)).unwrap();
                }
            }
            match self.reads.pop_front() {
                Some(ReadStep::Bytes(mut bytes)) => {
                    let count = output.len().min(bytes.len());
                    for byte in &mut output[..count] {
                        *byte = bytes.pop_front().unwrap();
                    }
                    if !bytes.is_empty() {
                        self.reads.push_front(ReadStep::Bytes(bytes));
                    }
                    Ok(count)
                }
                Some(ReadStep::Error(kind)) => Err(io::Error::new(kind, "scripted read failure")),
                None => Ok(0),
            }
        }
    }

    impl Drop for ClosingState {
        fn drop(&mut self) {
            if let Some(closing) = self.closing.take() {
                closing.send(()).unwrap();
            }
            if let Some(release) = self.release_close.take() {
                release.recv_timeout(Duration::from_secs(5)).unwrap();
            }
            if let Some(closed) = &self.closed {
                closed.store(true, Ordering::SeqCst);
            }
        }
    }

    impl Write for ScriptedPort {
        fn write(&mut self, input: &[u8]) -> io::Result<usize> {
            self.write_calls += 1;
            if self.fail_write == Some(self.write_calls) {
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "scripted write failure",
                ));
            }
            self.written.extend_from_slice(input);
            Ok(input.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flush_calls += 1;
            if self.fail_flush == Some(self.flush_calls) {
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "scripted flush failure",
                ));
            }
            Ok(())
        }
    }

    fn source(port: ScriptedPort) -> Esp32RecordingSource<ScriptedPort> {
        Esp32RecordingSource::new(Esp32GatewaySerial::new(port, ADAPTER, CHANNEL)).unwrap()
    }

    fn bytes(input: Vec<u8>) -> ReadStep {
        ReadStep::Bytes(input.into())
    }

    fn metadata(sequence: u64) -> Vec<u8> {
        [
            11_u64.to_le_bytes().to_vec(),
            12_u64.to_le_bytes().to_vec(),
            sequence.to_le_bytes().to_vec(),
            14_u64.to_le_bytes().to_vec(),
            vec![0],
        ]
        .concat()
    }

    fn capability(request: u32) -> Vec<u8> {
        let payload = [metadata(13), 500_000_u32.to_le_bytes().to_vec(), vec![1]].concat();
        packet(GatewayPacketType::Capabilities, request, payload)
    }

    fn frame(sequence: u64) -> Vec<u8> {
        let payload = [metadata(sequence), vec![1, 0, 1, 1, 3, 1, 2, 3]].concat();
        packet(GatewayPacketType::GatewayEvent, 0, payload)
    }

    fn packet(kind: GatewayPacketType, request: u32, payload: Vec<u8>) -> Vec<u8> {
        GatewayPacketCodec::encode(
            &GatewayPacket::new(
                GatewayProtocolVersion::V1,
                kind,
                0,
                GatewayRequestId::new(request),
                payload,
            )
            .unwrap(),
        )
    }

    fn assert_capability_writes(port: &ScriptedPort, count: usize) {
        let decoded = GatewayPacketStreamDecoder::new().push(&port.written);
        assert_eq!(decoded.len(), count);
        let expected = GatewayPacketCodec::encode(
            &cansim_physical::capability_request(GatewayRequestId::new(1)).unwrap(),
        );
        assert_eq!(port.written, expected.repeat(count));
        for item in decoded {
            let item = item.unwrap();
            assert_eq!(item.packet_type(), GatewayPacketType::CapabilityRequest);
            assert_eq!(item.request_id(), GatewayRequestId::new(1));
            assert!(item.payload().is_empty());
        }
        assert_eq!(port.flush_calls, count);
    }

    #[test]
    fn missing_capability_retries_at_worker_times_with_three_attempt_ceiling() {
        let mut source = source(ScriptedPort::default());
        assert_capability_writes(&source.serial.port, 1);
        for (time, attempts) in [
            (0, 1),
            (499_999, 1),
            (500_000, 2),
            (999_999, 2),
            (1_000_000, 3),
            (1_000_001, 3),
            (u64::MAX, 3),
        ] {
            assert!(
                source
                    .poll(HostReceiptTimeUs::new(time))
                    .unwrap()
                    .is_empty()
            );
            assert_capability_writes(&source.serial.port, attempts);
        }
        assert_eq!(source.serial.port.read_calls, 7);
    }

    #[test]
    fn valid_capability_stops_retries_but_wrong_correlation_does_not() {
        for (input, rejected_kind) in [
            (capability(1), None),
            (
                capability(2),
                Some(HostProtocolFaultKind::CapabilityRequestMismatch),
            ),
            (
                packet(GatewayPacketType::Capabilities, 1, metadata(13)),
                Some(HostProtocolFaultKind::InvalidCapabilityPayload),
            ),
        ] {
            let mut source = source(ScriptedPort {
                reads: VecDeque::from([bytes(input)]),
                ..ScriptedPort::default()
            });
            let events = source.poll(HostReceiptTimeUs::new(100)).unwrap();
            if let Some(kind) = rejected_kind {
                let [PhysicalGatewayEvent::HostProtocolFault(fault)] = events.as_slice() else {
                    panic!("expected rejected capability: {events:?}");
                };
                assert_eq!(fault.kind(), kind);
                assert_eq!(fault.metadata().last_known_scope(), None);
            } else {
                assert!(matches!(
                    events.as_slice(),
                    [PhysicalGatewayEvent::Capabilities(_)]
                ));
            }
            source.poll(HostReceiptTimeUs::new(500_000)).unwrap();
            source.poll(HostReceiptTimeUs::new(1_000_000)).unwrap();
            assert_capability_writes(
                &source.serial.port,
                if rejected_kind.is_none() { 1 } else { 3 },
            );
        }
    }

    #[test]
    fn one_read_preserves_capability_frame_fault_frame_order_and_time_provenance() {
        let input = [capability(1), frame(14), vec![2, 0], frame(15)].concat();
        let mut source = source(ScriptedPort {
            reads: VecDeque::from([bytes(input)]),
            ..ScriptedPort::default()
        });
        let receipt = HostReceiptTimeUs::new(987);
        let events = source.poll(receipt).unwrap();
        assert!(matches!(
            events.as_slice(),
            [
                PhysicalGatewayEvent::Capabilities(_),
                PhysicalGatewayEvent::CanFrameObserved(_),
                PhysicalGatewayEvent::HostProtocolFault(_),
                PhysicalGatewayEvent::CanFrameObserved(_)
            ]
        ));
        let PhysicalGatewayEvent::HostProtocolFault(fault) = &events[2] else {
            unreachable!()
        };
        assert_eq!(fault.kind(), HostProtocolFaultKind::PacketFramingInvalid);
        for event in &events {
            if let Some(metadata) = event.gateway_metadata() {
                assert_eq!(metadata.host_received_at(), receipt);
                assert_eq!(metadata.device_timestamp().time().value(), 14);
                assert_eq!(
                    metadata.device_timestamp().provenance(),
                    DeviceTimestampProvenance::SoftwareReceive
                );
                assert_eq!(metadata.scope().adapter(), ADAPTER);
                assert_eq!(metadata.scope().channel(), CHANNEL);
                assert_eq!(metadata.scope().boot().value(), 11);
                assert_eq!(metadata.scope().configuration().value(), 12);
            } else {
                assert_eq!(event.host_metadata().unwrap().host_observed_at(), receipt);
            }
        }
        assert_eq!(source.serial.port.read_calls, 1);
        assert_capability_writes(&source.serial.port, 1);
    }

    #[test]
    fn retry_preserves_fragmented_report_and_stops_after_completion() {
        let report = capability(1);
        let split = report.len() / 2;
        let mut source = source(ScriptedPort {
            reads: VecDeque::from([
                bytes(report[..split].to_vec()),
                bytes(report[split..].to_vec()),
            ]),
            ..ScriptedPort::default()
        });
        assert!(
            source
                .poll(HostReceiptTimeUs::new(499_999))
                .unwrap()
                .is_empty()
        );
        assert!(matches!(
            source
                .poll(HostReceiptTimeUs::new(500_000))
                .unwrap()
                .as_slice(),
            [PhysicalGatewayEvent::Capabilities(_)]
        ));
        assert!(
            source
                .poll(HostReceiptTimeUs::new(1_000_000))
                .unwrap()
                .is_empty()
        );
        assert_capability_writes(&source.serial.port, 2);
        assert_eq!(source.serial.port.read_calls, 3);
    }

    #[test]
    fn late_poll_sends_at_most_one_retry_then_reads_once() {
        let mut source = source(ScriptedPort::default());
        source.poll(HostReceiptTimeUs::new(2_000_000)).unwrap();
        assert_capability_writes(&source.serial.port, 2);
        assert_eq!(source.serial.port.read_calls, 1);
        source.poll(HostReceiptTimeUs::new(2_000_001)).unwrap();
        assert_capability_writes(&source.serial.port, 3);
        assert_eq!(source.serial.port.read_calls, 2);
    }

    #[test]
    fn timeout_and_would_block_are_idle_without_fabricated_loss() {
        let mut source = source(ScriptedPort {
            reads: VecDeque::from([
                ReadStep::Error(io::ErrorKind::TimedOut),
                ReadStep::Error(io::ErrorKind::WouldBlock),
            ]),
            ..ScriptedPort::default()
        });
        for time in [100, 200] {
            assert!(
                source
                    .poll(HostReceiptTimeUs::new(time))
                    .unwrap()
                    .is_empty()
            );
        }
        assert_eq!(source.serial.port.read_calls, 2);
        assert_capability_writes(&source.serial.port, 1);
    }

    #[test]
    fn initial_write_and_flush_failure_are_handshake_failures() {
        for (fail_write, fail_flush) in [(Some(1), None), (None, Some(1))] {
            let result = Esp32RecordingSource::new(Esp32GatewaySerial::new(
                ScriptedPort {
                    fail_write,
                    fail_flush,
                    ..ScriptedPort::default()
                },
                ADAPTER,
                CHANNEL,
            ));
            let error = result.unwrap_err();
            assert_eq!(error.stage, PhysicalStreamSourceFailure::Handshake);
            assert!(error.detail().contains("scripted"));
        }
    }

    #[test]
    fn retry_write_failure_is_handshake_and_does_not_consume_a_read() {
        let mut source = source(ScriptedPort {
            fail_write: Some(2),
            ..ScriptedPort::default()
        });
        let error = source.poll(HostReceiptTimeUs::new(500_000)).unwrap_err();
        assert_eq!(error.stage, PhysicalStreamSourceFailure::Handshake);
        assert_eq!(source.serial.port.read_calls, 0);
        assert_eq!(source.serial.port.write_calls, 2);
    }

    #[test]
    fn read_failure_is_read_stage_and_open_error_keeps_open_stage() {
        let mut source = source(ScriptedPort {
            reads: VecDeque::from([ReadStep::Error(io::ErrorKind::BrokenPipe)]),
            ..ScriptedPort::default()
        });
        let error = source.poll(HostReceiptTimeUs::new(100)).unwrap_err();
        assert_eq!(error.stage, PhysicalStreamSourceFailure::Read);
        assert!(error.detail().contains("scripted read failure"));
        // Exercise the error mapping without asking the OS to open a device.
        let error = source_error(
            PhysicalStreamSourceFailure::Open,
            Esp32SerialError::Open(serialport::Error::new(
                serialport::ErrorKind::NoDevice,
                "scripted absent port",
            )),
        );
        assert_eq!(error.stage, PhysicalStreamSourceFailure::Open);
        assert!(error.detail().contains("scripted absent port"));
    }

    #[test]
    fn actual_serial_source_persists_without_ui_polls_and_stop_joins_before_reopen() {
        struct RecordingDirectory(std::path::PathBuf);
        impl Drop for RecordingDirectory {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let directory = RecordingDirectory(std::env::temp_dir().join(format!(
            "cansim-serial-background-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        )));
        let settings = RecordingStorageSettings::resolve(directory.0.clone(), None).unwrap();
        let (next_read_tx, next_read_rx) = mpsc::channel();
        let (release_read_tx, release_read_rx) = mpsc::channel();
        let (closing_tx, closing_rx) = mpsc::channel();
        let (release_close_tx, release_close_rx) = mpsc::channel();
        let (stopped_tx, stopped_rx) = mpsc::channel();
        let closed = Arc::new(AtomicBool::new(false));
        let port = ScriptedPort {
            reads: VecDeque::from([bytes([capability(1), frame(14), frame(15)].concat())]),
            next_read: Some(next_read_tx),
            release_read: Some(release_read_rx),
            _close: Some(ClosingState {
                closing: Some(closing_tx),
                release_close: Some(release_close_rx),
                closed: Some(closed.clone()),
            }),
            ..ScriptedPort::default()
        };
        let mut owner = BackgroundPhysicalRecordingOwner::new("serial-source").unwrap();
        let started = owner
            .start(
                &settings,
                PhysicalHistorySource::LiveEsp32Gateway {
                    adapter: ADAPTER,
                    channel: CHANNEL,
                },
                move || Esp32RecordingSource::new(Esp32GatewaySerial::new(port, ADAPTER, CHANNEL)),
            )
            .unwrap();
        let id = started.recording.id();
        // Entering the next source read proves the entire first batch has
        // persisted, without status calls or UI-driven intake.
        next_read_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(
            owner
                .status(id)
                .unwrap()
                .recording
                .health()
                .coordinator
                .sink_accepted_facts,
            3
        );
        assert!(owner.reopen(id).is_err());
        assert!(owner.finish(id).is_err());
        let stop = std::thread::spawn(move || {
            let stopped = owner.stop(id).unwrap();
            stopped_tx.send(stopped).unwrap();
            owner
        });
        release_read_tx.send(()).unwrap();
        closing_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        // A gated stream Drop is still part of joining. Stop cannot publish
        // Stopped/release ownership while this resource is closing.
        assert!(!closed.load(Ordering::SeqCst));
        assert!(matches!(
            stopped_rx.try_recv(),
            Err(mpsc::TryRecvError::Empty)
        ));
        release_close_tx.send(()).unwrap();
        let stopped = stopped_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let mut owner = stop.join().unwrap();
        assert!(closed.load(Ordering::SeqCst));
        assert!(!stopped.worker_join_pending);
        assert_eq!(
            stopped.recording.health().state,
            PhysicalStreamCaptureState::Stopped
        );
        let prefix = owner.reopen(id).unwrap();
        assert!(matches!(
            prefix
                .facts()
                .iter()
                .map(|fact| fact.event())
                .collect::<Vec<_>>()
                .as_slice(),
            [
                PhysicalGatewayEvent::Capabilities(_),
                PhysicalGatewayEvent::CanFrameObserved(_),
                PhysicalGatewayEvent::CanFrameObserved(_)
            ]
        ));
        assert!(prefix.current_values().is_none());
        for fact in prefix.facts() {
            let metadata = fact.event().gateway_metadata().unwrap();
            assert_eq!(metadata.scope().adapter(), ADAPTER);
            assert_eq!(metadata.device_timestamp().time().value(), 14);
        }
        assert_eq!(
            owner.finish(id).unwrap().recording.health().state,
            PhysicalStreamCaptureState::Finalized
        );
        assert_eq!(owner.reopen(id).unwrap().facts().len(), 3);
    }
}
