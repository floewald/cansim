//! Actual-C synthetic vectors and a tiny original HIL prefix, kept distinct.
//! Neither repairs the protocol. CTest checks synthetic regeneration; these
//! tests need no C compiler or hardware.
use cansim_application::{
    LiveMotorH2CommandError, LiveMotorH2Fault, LiveMotorH2State, PhysicalMotorH2ControlPort,
    StagedMotorTarget,
};
use cansim_core::{AdapterId, CanCapturePoint, CanFrameForm, CanIdentifier};
use cansim_physical::{
    GatewayPacketCodec, GatewayReceiveByteStream, GatewayRequestId, HostProtocolFaultKind,
    HostReceiptTimeUs, PhysicalChannelId, PhysicalDataLossQuantity, PhysicalGatewayEvent,
    PhysicalHistorySource,
};
use std::collections::BTreeMap;

const VECTORS: &str = include_str!("../../../hil/fixtures/gateway-startup-producer-v1.hex");
const REQUEST: GatewayRequestId = GatewayRequestId::new(99);
const RECORDED: &str = include_str!("../../../hil/fixtures/warm-attach-2026-10-15-prefix.hex");

fn fixture_rows(source: &'static str, header: &str) -> BTreeMap<&'static str, Vec<u8>> {
    assert_eq!(source.lines().next(), Some(header));
    let mut output = BTreeMap::new();
    for line in source
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let (name, hex) = line.split_once(' ').unwrap();
        assert_eq!(hex.len() % 2, 0);
        let bytes: Vec<_> = hex
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        assert!(output.insert(name, bytes).is_none());
    }
    output
}
fn vectors() -> BTreeMap<&'static str, Vec<u8>> {
    let output = fixture_rows(VECTORS, "# cansim-gateway-startup-producer-v1");
    for bytes in output.values() {
        assert!(GatewayPacketCodec::decode_framed(bytes).is_ok());
    }
    assert_eq!(
        output.len(),
        10,
        "regenerate the ten actual-C output packets"
    );
    output
}
fn stream() -> GatewayReceiveByteStream {
    let mut stream = GatewayReceiveByteStream::new(AdapterId::new(1), PhysicalChannelId::new(0));
    stream.begin_capabilities(REQUEST).unwrap();
    stream
}
fn receive(
    stream: &mut GatewayReceiveByteStream,
    bytes: &[u8],
    width: usize,
) -> Vec<PhysicalGatewayEvent> {
    bytes
        .chunks(width)
        .enumerate()
        .flat_map(|(index, chunk)| {
            stream.receive_bytes(HostReceiptTimeUs::new(index as u64 + 1), chunk)
        })
        .collect()
}
fn sequence(event: &PhysicalGatewayEvent) -> u64 {
    event.gateway_metadata().unwrap().stream_sequence().value()
}
#[derive(Default)]
struct CountingPort(usize);
impl PhysicalMotorH2ControlPort for CountingPort {
    type Error = ();
    fn begin_arm(&mut self, _: GatewayRequestId) -> Result<(), ()> {
        self.0 += 1;
        Ok(())
    }
    fn move_to(&mut self, _: GatewayRequestId, _: StagedMotorTarget) -> Result<(), ()> {
        self.0 += 1;
        Ok(())
    }
    fn begin_disarm(&mut self, _: GatewayRequestId) -> Result<(), ()> {
        self.0 += 1;
        Ok(())
    }
}

#[test]
fn cold_actual_gateway_bytes_establish_scope_before_observations() {
    let vectors = vectors();
    let bytes = [&vectors["cold.0"][..], &vectors["cold.1"][..]].concat();
    for width in [1, 7, 256] {
        let events = receive(&mut stream(), &bytes, width);
        assert!(matches!(
            events.as_slice(),
            [
                PhysicalGatewayEvent::Capabilities(_),
                PhysicalGatewayEvent::CanFrameObserved(_)
            ]
        ));
        assert_eq!(events.iter().map(sequence).collect::<Vec<_>>(), [0, 1]);
    }
}

#[test]
fn warm_actual_gateway_refresh_reproduces_fresh_host_fault_and_control_latch() {
    let vectors = vectors();
    // Initial capability belongs to the previous host. The new host receives
    // the real writer's old event before its refreshed report and later event.
    let bytes = [
        &vectors["warm.1"][..],
        &vectors["warm.2"][..],
        &vectors["warm.3"][..],
    ]
    .concat();
    for width in [1, 7, 256] {
        let events = receive(&mut stream(), &bytes, width);
        let [
            PhysicalGatewayEvent::HostProtocolFault(fault),
            PhysicalGatewayEvent::Capabilities(_),
            PhysicalGatewayEvent::CanFrameObserved(_),
        ] = events.as_slice()
        else {
            panic!("actual ordered refresh must expose the fresh-host mismatch: {events:?}");
        };
        assert_eq!(fault.kind(), HostProtocolFaultKind::EventBeforeCapabilities);
        assert!(fault.metadata().last_known_scope().is_none());
        assert_eq!(sequence(&events[1]), 2);
        assert_eq!(sequence(&events[2]), 3);
        let mut live = LiveMotorH2State::new(
            PhysicalHistorySource::FakeGatewayTest {
                adapter: AdapterId::new(1),
                channel: PhysicalChannelId::new(0),
            },
            16,
            4,
        )
        .unwrap();
        for event in events {
            live.ingest_gateway_event(event).unwrap();
        }
        assert_eq!(
            live.snapshot().fault,
            Some(LiveMotorH2Fault::SourceDiscontinuity)
        );
        assert!(
            live.snapshot().latest_status.is_some(),
            "later status stays historical evidence"
        );
        assert!(
            live.snapshot().current_status.is_none(),
            "a healthy tail is not authority recovery"
        );
        let mut port = CountingPort::default();
        assert_eq!(
            live.request_arm(&mut port),
            Err(LiveMotorH2CommandError::FaultLatched)
        );
        assert_eq!(
            live.request_move_to(&mut port, StagedMotorTarget::move_to(500).unwrap()),
            Err(LiveMotorH2CommandError::FaultLatched)
        );
        assert_eq!(
            port.0, 0,
            "no control write may escape after the startup fault"
        );
    }
}

#[test]
fn established_host_accepts_the_same_actual_gateway_refresh_without_false_loss() {
    let vectors = vectors();
    for width in [1, 7, 256] {
        let mut host = stream();
        assert!(matches!(
            host.receive_bytes(HostReceiptTimeUs::new(0), &vectors["warm.0"])
                .as_slice(),
            [PhysicalGatewayEvent::Capabilities(_)]
        ));
        host.begin_capabilities(REQUEST).unwrap();
        let bytes = [
            &vectors["warm.1"][..],
            &vectors["warm.2"][..],
            &vectors["warm.3"][..],
        ]
        .concat();
        let events = receive(&mut host, &bytes, width);
        assert!(matches!(
            events.as_slice(),
            [
                PhysicalGatewayEvent::CanFrameObserved(_),
                PhysicalGatewayEvent::Capabilities(_),
                PhysicalGatewayEvent::CanFrameObserved(_)
            ]
        ));
        assert_eq!(events.iter().map(sequence).collect::<Vec<_>>(), [1, 2, 3]);
    }
}

#[test]
fn actual_write_failure_recovery_keeps_unknown_loss_instead_of_claiming_clean_start() {
    let vectors = vectors();
    let bytes = [
        &vectors["recovery.1"][..],
        &vectors["recovery.2"][..],
        &vectors["recovery.3"][..],
    ]
    .concat();
    for width in [1, 7, 256] {
        let events = receive(&mut stream(), &bytes, width);
        let [
            PhysicalGatewayEvent::Capabilities(_),
            PhysicalGatewayEvent::DataLoss(loss),
            PhysicalGatewayEvent::CanFrameObserved(_),
        ] = events.as_slice()
        else {
            panic!("recovery loss must survive: {events:?}");
        };
        assert_eq!(loss.quantity(), PhysicalDataLossQuantity::Unknown);
        assert_eq!(events.iter().map(sequence).collect::<Vec<_>>(), [2, 3, 4]);
    }
}

#[test]
fn moving_capability_ahead_of_old_evidence_is_not_a_valid_repair() {
    let vectors = vectors();
    // Deliberately reorder a copy, never producer output or original evidence.
    let bytes = [
        &vectors["warm.2"][..],
        &vectors["warm.1"][..],
        &vectors["warm.3"][..],
    ]
    .concat();
    let events = receive(&mut stream(), &bytes, 7);
    let [
        PhysicalGatewayEvent::Capabilities(_),
        PhysicalGatewayEvent::HostProtocolFault(fault),
        PhysicalGatewayEvent::CanFrameObserved(_),
    ] = events.as_slice()
    else {
        panic!("reordered old evidence must fail: {events:?}");
    };
    assert_eq!(fault.kind(), HostProtocolFaultKind::NonAdvancingSequence);
}

fn recorded_rows() -> BTreeMap<&'static str, Vec<u8>> {
    let rows = fixture_rows(RECORDED, "# cansim-warm-attach-prefix-v1");
    assert_eq!(rows.len(), 6, "retain the six original byte selections");
    rows
}
fn recorded_stream(rows: &BTreeMap<&str, Vec<u8>>) -> GatewayReceiveByteStream {
    let mut stream = GatewayReceiveByteStream::new(AdapterId::new(1), PhysicalChannelId::new(0));
    assert_eq!(
        stream.begin_capabilities(GatewayRequestId::new(1)).unwrap(),
        rows["write.1"],
        "the request must match the recorded correlation ID, not the C fixture"
    );
    stream
}
fn assert_recorded_prefix(events: &[PhysicalGatewayEvent]) {
    let [
        PhysicalGatewayEvent::Capabilities(_),
        PhysicalGatewayEvent::CanFrameObserved(frame),
    ] = events
    else {
        panic!("the original clean prefix must not invent a fault or loss: {events:?}");
    };
    assert_eq!(
        events.iter().map(sequence).collect::<Vec<_>>(),
        [422263, 422264]
    );
    for event in events {
        let scope = event.gateway_metadata().unwrap().scope();
        assert_eq!(scope.adapter(), AdapterId::new(1));
        assert_eq!(scope.channel(), PhysicalChannelId::new(0));
        assert_eq!(scope.boot().value(), 3833502257);
        assert_eq!(scope.configuration().value(), 1);
    }
    assert_eq!(
        frame.frame().identifier(),
        CanIdentifier::standard(0x101).unwrap()
    );
    assert_eq!(frame.frame().form(), CanFrameForm::ClassicData);
    assert_eq!(frame.capture_point(), CanCapturePoint::AdapterBusCapture);
    assert_eq!(
        frame.frame().payload(),
        Some(&[0, 0, 0, 0, 4, 251, 100, 0][..])
    );
}

#[test]
fn recorded_clean_warm_attach_preserves_original_chunks_and_survives_rechunking() {
    let rows = recorded_rows();
    let reads = ["read.3", "read.4", "read.6", "read.7"].map(|key| rows[key].as_slice());
    let mut host = recorded_stream(&rows);
    // Keep original successful read boundaries. Supplied receipt clocks are
    // synthetic: wrapper-call times are not canonical application receipt times.
    let events: Vec<_> = reads
        .iter()
        .enumerate()
        .flat_map(|(index, bytes)| {
            host.receive_bytes(HostReceiptTimeUs::new(index as u64 + 1), bytes)
        })
        .collect();
    assert_recorded_prefix(&events);
    for width in [1, 7, 256] {
        assert_recorded_prefix(&receive(
            &mut recorded_stream(&rows),
            &reads.concat(),
            width,
        ));
    }
}

#[test]
fn derived_pre_request_pin_packet_before_recorded_clean_prefix_exposes_ordering_fault() {
    let rows = recorded_rows();
    assert!(GatewayPacketCodec::decode_framed(&rows["pin.pre_request"]).is_ok());
    // Derived scenario, NOT the original host intake: this earlier pin packet
    // was absent from host reads. Never relabel the successful HIL as a failure.
    let bytes = ["pin.pre_request", "read.3", "read.4", "read.6", "read.7"]
        .map(|key| rows[key].as_slice())
        .concat();
    for width in [1, 7, 256] {
        let events = receive(&mut recorded_stream(&rows), &bytes, width);
        let [PhysicalGatewayEvent::HostProtocolFault(fault), tail @ ..] = events.as_slice() else {
            panic!("pre-capability evidence must remain explicit: {events:?}");
        };
        assert_eq!(fault.kind(), HostProtocolFaultKind::EventBeforeCapabilities);
        assert!(fault.metadata().last_known_scope().is_none());
        assert_recorded_prefix(tail);
    }
}
