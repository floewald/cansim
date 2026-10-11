use cansim_application::*;
use cansim_core::AdapterId;
use cansim_esp32_serial::{Esp32H2Duplex, Esp32H2GatewaySerial, Esp32H2SerialError};
use cansim_physical::*;
use std::{
    collections::VecDeque,
    io::{self, Read, Write},
};

#[derive(Default)]
struct Stream {
    reads: VecDeque<io::Result<Vec<u8>>>,
    written: Vec<u8>,
    read_count: usize,
    fail_write: bool,
    fail_after_initial: bool,
}
impl Read for Stream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.read_count += 1;
        let bytes = self
            .reads
            .pop_front()
            .unwrap_or(Err(io::ErrorKind::TimedOut.into()))?;
        let count = buffer.len().min(bytes.len());
        buffer[..count].copy_from_slice(&bytes[..count]);
        if count < bytes.len() {
            self.reads.push_front(Ok(bytes[count..].to_vec()));
        }
        Ok(count)
    }
}
impl Write for Stream {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.fail_write || (self.fail_after_initial && !self.written.is_empty()) {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.written.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
fn binding(stream: Stream) -> Esp32H2Duplex<Stream> {
    Esp32H2Duplex::new(Esp32H2GatewaySerial::new(
        stream,
        AdapterId::new(1),
        PhysicalChannelId::new(0),
    ))
    .unwrap()
}
fn metadata(seq: u64) -> Vec<u8> {
    [
        11_u64.to_le_bytes().to_vec(),
        12_u64.to_le_bytes().to_vec(),
        seq.to_le_bytes().to_vec(),
        seq.to_le_bytes().to_vec(),
        vec![0],
    ]
    .concat()
}
fn packet(kind: GatewayPacketType, id: u32, body: Vec<u8>, seq: u64) -> Vec<u8> {
    GatewayPacketCodec::encode(
        &GatewayPacket::new(
            GatewayProtocolVersion::V1,
            kind,
            0,
            GatewayRequestId::new(id),
            [metadata(seq), body].concat(),
        )
        .unwrap(),
    )
}
fn cap(id: u32) -> Vec<u8> {
    packet(
        GatewayPacketType::Capabilities,
        id,
        [500_000_u32.to_le_bytes().to_vec(), vec![1]].concat(),
        0,
    )
}
fn status(seq: u64) -> Vec<u8> {
    packet(
        GatewayPacketType::GatewayEvent,
        0,
        vec![1, 0, 1, 1, 8, 10, 0, 0xd5, 2, 3, 0, 100, 0],
        seq,
    )
}
fn poll(port: &mut Esp32H2Duplex<Stream>, time: u64) -> Vec<MotorH2Intake> {
    port.poll(HostReceiptTimeUs::new(time)).unwrap()
}
fn requests(bytes: &[u8]) -> Vec<GatewayPacket> {
    GatewayPacketStreamDecoder::new()
        .push(bytes)
        .into_iter()
        .map(Result::unwrap)
        .collect()
}
#[test]
fn duplex_capability_only_retries_are_identical_bounded_and_stop_on_valid_report() {
    let mut port = binding(Stream::default());
    for time in [0, 499_999, 500_000, 999_999, 1_000_000, 1_000_001, u64::MAX] {
        assert!(poll(&mut port, time).is_empty());
    }
    let stream = port.into_inner();
    assert_eq!(stream.read_count, 7);
    let expected =
        GatewayPacketCodec::encode(&capability_request(GatewayRequestId::new(1)).unwrap());
    assert_eq!(stream.written, expected.repeat(3));
    let mut port = binding(Stream {
        reads: VecDeque::from([Ok(cap(1))]),
        ..Stream::default()
    });
    assert!(matches!(
        poll(&mut port, 0).as_slice(),
        [MotorH2Intake::Observation(
            PhysicalGatewayEvent::Capabilities(_)
        )]
    ));
    poll(&mut port, u64::MAX);
    assert_eq!(port.into_inner().written, expected);
}
#[test]
fn duplex_maps_valid_error_valid_and_preserves_split_packet_tail() {
    let input = [cap(1), status(1), vec![1, 0], status(2)].concat();
    let mut port = binding(Stream {
        reads: VecDeque::from([Ok(input)]),
        ..Stream::default()
    });
    let batch = poll(&mut port, 5);
    assert_eq!(batch.len(), 4);
    assert!(matches!(
        batch[0],
        MotorH2Intake::Observation(PhysicalGatewayEvent::Capabilities(_))
    ));
    assert!(matches!(
        batch[1],
        MotorH2Intake::Observation(PhysicalGatewayEvent::CanFrameObserved(_))
    ));
    assert!(matches!(batch[2], MotorH2Intake::Fault(_)));
    assert!(matches!(
        batch[3],
        MotorH2Intake::Observation(PhysicalGatewayEvent::CanFrameObserved(_))
    ));
    assert!(port.begin_arm(GatewayRequestId::new(9)).is_err());
    let bytes = cap(1);
    let mut port = binding(Stream {
        reads: VecDeque::from([Ok(bytes[..12].to_vec()), Ok(bytes[12..].to_vec())]),
        ..Stream::default()
    });
    assert!(poll(&mut port, 0).is_empty());
    assert_eq!(poll(&mut port, 500_000).len(), 1);
}
fn fragmented_binding(bytes: &[u8], width: usize) -> (Esp32H2Duplex<Stream>, usize) {
    let chunks: VecDeque<_> = bytes
        .chunks(width)
        .map(|chunk| Ok(chunk.to_vec()))
        .collect();
    let reads = chunks.len();
    (
        binding(Stream {
            reads: chunks,
            ..Stream::default()
        }),
        reads,
    )
}
fn consume_fragments(port: &mut Esp32H2Duplex<Stream>, reads: usize) -> Vec<MotorH2Intake> {
    (0..reads)
        .flat_map(|index| poll(port, index as u64 * 1_000))
        .collect()
}
fn retained_capability_and_status(items: &[MotorH2Intake]) -> Vec<(&'static str, u64)> {
    // Assert identity/order, not merely equal counts after a potentially
    // reordered batch; the early seq=80 must not poison the accepted horizon.
    items
        .iter()
        .filter_map(|item| match item {
            MotorH2Intake::Observation(PhysicalGatewayEvent::Capabilities(capability)) => Some((
                "capability",
                capability.metadata().stream_sequence().value(),
            )),
            MotorH2Intake::Observation(PhysicalGatewayEvent::CanFrameObserved(frame)) => {
                Some(("status", frame.metadata().stream_sequence().value()))
            }
            _ => None,
        })
        .collect()
}

fn captured_startup_prefix() -> Vec<u8> {
    // Four approved original host bytes only; all capability/status packets
    // used with them are generated by this test's existing fixture helpers.
    include_str!("../../../hil/fixtures/startup-2026-10-10-prefix.hex")
        .split_whitespace()
        .map(|byte| u8::from_str_radix(byte, 16).unwrap())
        .collect()
}

#[test]
fn captured_startup_prefix_retains_tail_and_latches_real_adapter_and_live_state() {
    for width in [1, 2, 4, 256] {
        for after_handshake in [false, true] {
            let prefix = captured_startup_prefix();
            let input = if after_handshake {
                [cap(1), prefix, status(1)].concat()
            } else {
                [prefix, cap(1), status(1)].concat()
            };
            let (mut port, reads) = fragmented_binding(&input, width);
            let items = consume_fragments(&mut port, reads);
            assert_eq!(items.len(), 4);
            let expected_order = if after_handshake {
                ["capability", "fault", "fault", "status"]
            } else {
                ["fault", "fault", "capability", "status"]
            };
            let mut state = LiveMotorH2State::new(
                PhysicalHistorySource::FakeGatewayTest {
                    adapter: AdapterId::new(1),
                    channel: PhysicalChannelId::new(0),
                },
                8,
                8,
            )
            .unwrap();
            for (item, expected) in items.into_iter().zip(expected_order) {
                match item {
                    MotorH2Intake::Fault(error) => {
                        assert_eq!(expected, "fault");
                        assert!(error.contains("malformed COBS"));
                        state.note_transport_failure(&error);
                    }
                    MotorH2Intake::Observation(event) => {
                        assert_eq!(
                            expected,
                            if matches!(event, PhysicalGatewayEvent::Capabilities(_)) {
                                "capability"
                            } else {
                                "status"
                            }
                        );
                        state.ingest_gateway_event(event).unwrap();
                    }
                    MotorH2Intake::Response(_) => panic!("no control was dispatched"),
                }
            }
            // A later idle poll, even after retry deadlines, must not retry
            // capabilities once retained, or implicitly restore authority.
            assert!(poll(&mut port, 1_000_001).is_empty());
            let view = state.snapshot();
            assert!(view.capability.is_some());
            assert_eq!(view.latest_status.unwrap().actual_position_ticks, 10);
            assert_eq!(view.latest_status.unwrap().target_position_ticks, 725);
            assert!(view.current_status.is_none());
            assert!(view.fault.is_some());
            assert_eq!(view.control_state, PhysicalMotorH2ControlState::Disarmed);
            assert!(matches!(
                state.request_arm(&mut port),
                Err(LiveMotorH2CommandError::FaultLatched)
            ));
            // Check both guard layers independently. Neither refusal may write.
            assert!(matches!(
                port.begin_arm(GatewayRequestId::new(9)),
                Err(Esp32H2SerialError::ObservationFaultLatched)
            ));
            assert_eq!(
                requests(&port.into_inner().written),
                vec![capability_request(GatewayRequestId::new(1)).unwrap()]
            );
        }
        let (mut clean, reads) = fragmented_binding(&[cap(1), status(1)].concat(), width);
        let items = consume_fragments(&mut clean, reads);
        assert_eq!(items.len(), 2);
        assert_eq!(
            retained_capability_and_status(&items),
            vec![("capability", 0), ("status", 1)]
        );
        clean.begin_arm(GatewayRequestId::new(9)).unwrap();
        assert_eq!(requests(&clean.into_inner().written).len(), 2);
    }
}

struct ObservedWrites {
    stream: Stream,
    written: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
}
impl Read for ObservedWrites {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        self.stream.read(bytes)
    }
}
impl Write for ObservedWrites {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.written.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn captured_startup_prefix_on_real_background_owner_blocks_arm_without_losing_history() {
    let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let capability = cap(1);
    // Same style of original read boundaries (four-byte prefix, one-byte
    // capability start, remainder), but synthetic capability/status contents.
    let stream = ObservedWrites {
        stream: Stream {
            reads: VecDeque::from([
                Ok(captured_startup_prefix()),
                Ok(capability[..1].to_vec()),
                Ok(capability[1..].to_vec()),
                Ok(status(1)),
            ]),
            ..Stream::default()
        },
        written: written.clone(),
    };
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let reservation = registry
        .claim(
            ConnectionReservationTarget::ExclusiveFallback,
            "startup-replay",
        )
        .unwrap();
    let mut owner = BackgroundMotorH2Owner::start(
        PhysicalHistorySource::FakeGatewayTest {
            adapter: AdapterId::new(1),
            channel: PhysicalChannelId::new(0),
        },
        8,
        8,
        1,
        reservation,
        move || {
            Esp32H2Duplex::new(Esp32H2GatewaySerial::new(
                stream,
                AdapterId::new(1),
                PhysicalChannelId::new(0),
            ))
            .map_err(|error| error.to_string())
        },
    )
    .unwrap();
    let handle = owner.handle();
    // Bounded wait checks worker progress only; it does not model UART timing.
    until(|| handle.snapshot().unwrap().motor.latest_status.is_some());
    let snapshot = handle.snapshot().unwrap();
    assert!(snapshot.motor.capability.is_some());
    assert!(snapshot.motor.fault.is_some());
    assert!(snapshot.motor.current_status.is_none());
    assert_eq!(
        snapshot.motor.latest_status.unwrap().target_position_ticks,
        725
    );
    assert_eq!(handle.page(None, 8).unwrap().rows.len(), 2);
    let ticket = handle
        .submit(snapshot.context, MotorH2Command::Arm)
        .unwrap();
    let mut result = None;
    until(|| {
        result = ticket.try_result().unwrap();
        result.is_some()
    });
    assert_eq!(
        result.unwrap(),
        Err(DuplexDispatchError::Command(
            LiveMotorH2CommandError::FaultLatched
        ))
    );
    let closed = owner.stop().unwrap();
    assert!(closed.closed);
    assert!(closed.motor.fault.is_some());
    assert!(closed.motor.latest_status.is_some());
    assert!(closed.motor.current_status.is_none());
    // The real worker clock may cross a handshake deadline when descheduled.
    // Permit only the documented bounded capability retries, never an Arm/TX
    // request. Exact retry timing is asserted above with a supplied fake clock.
    let sent = requests(&written.lock().unwrap());
    let expected = capability_request(GatewayRequestId::new(1)).unwrap();
    assert!((1..=3).contains(&sent.len()));
    assert!(sent.iter().all(|request| request == &expected));
}

#[test]
fn synthetic_startup_attachment_offsets_retain_tail_without_restoring_tx() {
    // A fresh host can acquire any suffix of an already-transmitting packet.
    // This is generated candidate input, NOT the missing original HIL bytes.
    let ongoing = status(80);
    let mut cobs_reproductions = 0;
    for width in [1, 7, 256] {
        for offset in 0..ongoing.len() {
            let input = [ongoing[offset..].to_vec(), cap(1), status(1)].concat();
            let (mut port, reads) = fragmented_binding(&input, width);
            let items = consume_fragments(&mut port, reads);
            assert_eq!(
                retained_capability_and_status(&items),
                vec![("capability", 0), ("status", 1)],
                "offset={offset}, read width={width}"
            );
            if offset == 0 || offset == ongoing.len() - 1 {
                // Full packet before capabilities, or just its delimiter:
                // neither is malformed framing; early traffic is not admitted.
                assert!(
                    !items
                        .iter()
                        .any(|item| matches!(item, MotorH2Intake::Fault(_)))
                );
            }
            let faulted = items
                .iter()
                .any(|item| matches!(item, MotorH2Intake::Fault(_)));
            cobs_reproductions += items
                .iter()
                .filter(|item| {
                    matches!(item,
                MotorH2Intake::Fault(error) if error.contains("malformed COBS"))
                })
                .count();
            if faulted {
                let capability_position = items
                    .iter()
                    .position(|item| {
                        matches!(
                            item,
                            MotorH2Intake::Observation(PhysicalGatewayEvent::Capabilities(_))
                        )
                    })
                    .unwrap();
                assert!(items.iter().enumerate().all(|(position, item)| !matches!(
                    item,
                    MotorH2Intake::Fault(_)
                ) || position
                    < capability_position));
                assert!(matches!(
                    port.begin_arm(GatewayRequestId::new(9)),
                    Err(Esp32H2SerialError::ObservationFaultLatched)
                ));
            }
            assert!(
                requests(&port.into_inner().written)
                    .iter()
                    .all(|packet| packet.packet_type() == GatewayPacketType::CapabilityRequest)
            );
        }
    }
    assert!(
        cobs_reproductions > 0,
        "candidate mechanism must reproduce COBS rejection"
    );
}

#[test]
fn synthetic_attachment_clean_near_miss_and_post_handshake_damage_stay_distinct() {
    let ongoing = status(80);
    let offset = (1..ongoing.len() - 1)
        .find(|offset| {
            GatewayPacketStreamDecoder::new()
                .push(&ongoing[*offset..])
                .iter()
                .any(|item| matches!(item, Err(GatewayPacketDecodeError::CobsMalformed)))
        })
        .unwrap();
    for width in [1, 7, 256] {
        let (mut clean, reads) = fragmented_binding(&[cap(1), status(1)].concat(), width);
        let items = consume_fragments(&mut clean, reads);
        assert_eq!(
            retained_capability_and_status(&items),
            vec![("capability", 0), ("status", 1)]
        );
        assert!(
            !items
                .iter()
                .any(|item| matches!(item, MotorH2Intake::Fault(_)))
        );
        clean.begin_arm(GatewayRequestId::new(9)).unwrap();
        let clean_requests = requests(&clean.into_inner().written);
        assert_eq!(clean_requests.len(), 2);
        assert_eq!(
            clean_requests[1].packet_type(),
            GatewayPacketType::TxRequest
        );
        assert_eq!(clean_requests[1].request_id(), GatewayRequestId::new(9));

        // Damage AFTER a valid handshake must still block commands: startup
        // investigations must never turn general parser damage into readiness.
        let input = [cap(1), status(1), ongoing[offset..].to_vec(), status(2)].concat();
        let (mut damaged, reads) = fragmented_binding(&input, width);
        let items = consume_fragments(&mut damaged, reads);
        assert_eq!(
            retained_capability_and_status(&items),
            vec![("capability", 0), ("status", 1), ("status", 2)]
        );
        let fault_position = items
            .iter()
            .position(|item| matches!(item, MotorH2Intake::Fault(_)))
            .unwrap();
        assert_eq!(
            retained_capability_and_status(&items[..fault_position]),
            vec![("capability", 0), ("status", 1)]
        );
        assert_eq!(
            retained_capability_and_status(&items[fault_position + 1..]),
            vec![("status", 2)]
        );
        assert!(items.iter().any(|item| matches!(item,
            MotorH2Intake::Fault(error) if error.contains("malformed COBS"))));
        assert!(matches!(
            damaged.begin_arm(GatewayRequestId::new(9)),
            Err(Esp32H2SerialError::ObservationFaultLatched)
        ));
        assert!(
            requests(&damaged.into_inner().written)
                .iter()
                .all(|packet| packet.packet_type() == GatewayPacketType::CapabilityRequest)
        );
    }
}

#[test]
fn duplex_retry_failure_precedes_read_and_opening_failure_does_not_succeed() {
    assert!(
        Esp32H2Duplex::new(Esp32H2GatewaySerial::new(
            Stream {
                fail_write: true,
                ..Stream::default()
            },
            AdapterId::new(1),
            PhysicalChannelId::new(0)
        ))
        .is_err()
    );
    let mut port = binding(Stream {
        fail_after_initial: true,
        reads: VecDeque::from([Ok(cap(1))]),
        ..Stream::default()
    });
    assert!(port.poll(HostReceiptTimeUs::new(500_000)).is_err());
    let stream = port.into_inner();
    assert_eq!(stream.read_count, 0);
    assert_eq!(stream.reads.len(), 1);
    let mut port = binding(Stream {
        reads: VecDeque::from([Err(io::ErrorKind::BrokenPipe.into())]),
        ..Stream::default()
    });
    assert!(port.poll(HostReceiptTimeUs::new(0)).is_err());
}

#[test]
fn duplex_wrong_capability_does_not_stop_read_side_retries_or_authorize_control() {
    let mut port = binding(Stream {
        reads: VecDeque::from([Ok(cap(9))]),
        ..Stream::default()
    });
    assert!(matches!(
        poll(&mut port, 0).as_slice(),
        [MotorH2Intake::Observation(
            PhysicalGatewayEvent::HostProtocolFault(_)
        )]
    ));
    poll(&mut port, 500_000);
    let mut state = LiveMotorH2State::new(
        PhysicalHistorySource::FakeGatewayTest {
            adapter: AdapterId::new(1),
            channel: PhysicalChannelId::new(0),
        },
        1,
        1,
    )
    .unwrap();
    assert!(state.request_arm(&mut port).is_err());
    assert!(
        requests(&port.into_inner().written)
            .iter()
            .all(|p| p.packet_type() == GatewayPacketType::CapabilityRequest)
    );
}

// Respond to actual encoded outbound packets, not preconstructed application
// responses. This checks the wire -> adapter -> autonomous worker boundary.
struct Responsive {
    stream: Stream,
    writes: std::sync::Arc<std::sync::Mutex<Vec<GatewayPacket>>>,
    closed: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl Read for Responsive {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        self.stream.read(bytes)
    }
}
impl Write for Responsive {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        for request in requests(bytes) {
            let id = request.request_id().value();
            let reply = if request.packet_type() == GatewayPacketType::CapabilityRequest {
                cap(id)
            } else {
                match request.payload()[0] {
                    1 => packet(
                        GatewayPacketType::TxResult,
                        id,
                        [vec![1], vec![7; 16], 99_000_000_u64.to_le_bytes().to_vec()].concat(),
                        1,
                    ),
                    2 => {
                        assert_eq!(&request.payload()[17..19], &725_u16.to_le_bytes());
                        [
                            packet(
                                GatewayPacketType::TxResult,
                                id,
                                [vec![2], 99_u64.to_le_bytes().to_vec()].concat(),
                                2,
                            ),
                            packet(
                                GatewayPacketType::TxResult,
                                id,
                                [vec![3], 99_u64.to_le_bytes().to_vec(), vec![0]].concat(),
                                3,
                            ),
                            status(4),
                        ]
                        .concat()
                    }
                    3 => packet(GatewayPacketType::TxResult, id, vec![4], 5),
                    _ => panic!("unexpected operation"),
                }
            };
            self.stream.reads.push_back(Ok(reply));
            self.writes.lock().unwrap().push(request);
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl Drop for Responsive {
    fn drop(&mut self) {
        self.closed
            .store(true, std::sync::atomic::Ordering::Release);
    }
}
fn until(mut condition: impl FnMut() -> bool) {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !condition() {
        assert!(std::time::Instant::now() < end);
        std::thread::yield_now();
    }
}
#[test]
fn duplex_real_codec_completes_guarded_lifecycle_on_background_owner() {
    let writes = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
    let closed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stream = Responsive {
        stream: Stream::default(),
        writes: writes.clone(),
        closed: closed.clone(),
    };
    let registry = ConnectionReservationRegistry::new(1).unwrap();
    let reservation = registry
        .claim(ConnectionReservationTarget::ExclusiveFallback, "wire-test")
        .unwrap();
    let mut owner = BackgroundMotorH2Owner::start(
        PhysicalHistorySource::FakeGatewayTest {
            adapter: AdapterId::new(1),
            channel: PhysicalChannelId::new(0),
        },
        2,
        8,
        1,
        reservation,
        move || {
            Esp32H2Duplex::new(Esp32H2GatewaySerial::new(
                stream,
                AdapterId::new(1),
                PhysicalChannelId::new(0),
            ))
            .map_err(|e| e.to_string())
        },
    )
    .unwrap();
    let handle = owner.handle();
    until(|| handle.snapshot().unwrap().motor.capability.is_some());
    for (command, expected) in [
        (MotorH2Command::Arm, 1),
        (
            MotorH2Command::MoveTo(StagedMotorTarget::move_to(725).unwrap()),
            2,
        ),
        (MotorH2Command::Disarm, 3),
    ] {
        let ticket = handle
            .submit(handle.snapshot().unwrap().context, command)
            .unwrap();
        let mut receipt = None;
        until(|| {
            receipt = ticket.try_result().unwrap();
            receipt.is_some()
        });
        assert_eq!(receipt.unwrap().unwrap().value(), expected);
        until(|| {
            matches!(
                (command, handle.snapshot().unwrap().motor.control_state),
                (
                    MotorH2Command::Arm,
                    PhysicalMotorH2ControlState::Armed { .. }
                ) | (
                    MotorH2Command::MoveTo(_),
                    PhysicalMotorH2ControlState::CommandSettled
                ) | (
                    MotorH2Command::Disarm,
                    PhysicalMotorH2ControlState::Disarmed
                )
            )
        });
        if matches!(command, MotorH2Command::MoveTo(_)) {
            until(|| handle.snapshot().unwrap().motor.latest_status.is_some());
            let view = handle.snapshot().unwrap();
            assert!(view.motor.latest_terminal.is_some());
            assert_eq!(
                view.motor.current_status.unwrap().target_position_ticks,
                725
            );
        }
    }
    assert!(handle.snapshot().unwrap().motor.fault.is_none());
    assert!(handle.page(None, 2).unwrap().omitted.is_some());
    owner.stop().unwrap();
    assert!(closed.load(std::sync::atomic::Ordering::Acquire));
    assert_eq!(writes.lock().unwrap().len(), 4);
}
