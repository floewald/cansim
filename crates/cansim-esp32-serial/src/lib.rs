#![forbid(unsafe_code)]

//! Explicit-port serial transports for the ESP32 gateway protocol.
//!
//! This adapter opens only a caller-named serial port. It sends the correlated
//! capability request and maps incoming COBS/CRC bytes into typed facts. It
//! does not enumerate/select ports or arm a bus. A separate
//! [`SerialDeviceDiscovery`] lists unverified OS candidates without opening them.
//! [`Esp32GatewaySerial`] stays
//! receive-only. [`Esp32H2GatewaySerial`] is a narrowly scoped protocol bridge
//! for the fixture-specific H2 lifecycle; a later application boundary must
//! still make the selected physical target and deliberate arm action explicit.
//! V2 also has separate [`SessionV2RxSerial`] and [`SessionV2GuardedSerial`]
//! transports. Only the latter accepts fixed guarded request grammar; neither
//! provides application authority or infers a compatible deployed image.

mod c5_receive_provider;
mod device_discovery;
mod hardware_setup;
pub use c5_receive_provider::{
    C5_RECEIVE_SETUP_PROVIDER, C5CaptureSourceProvider, C5ReceiveSelection, C5ReceiveSetupProvider,
};
pub use device_discovery::SerialDeviceDiscovery;
pub use hardware_setup::{ESP32_GUARDED_SETUP_PROVIDER, Esp32GuardedSetupProvider};
mod recording_source;
pub use recording_source::{Esp32RecordingSource, open_recording_explicit};
mod duplex;
mod first_fault;
mod session_v2_guarded;
pub use first_fault::{FirstFaultCapture, FirstFaultSnapshot};
mod session_v2_rx;
mod session_v3_rx;
pub use duplex::{Esp32H2Duplex, open_duplex_explicit};
pub use session_v2_guarded::{SessionV2GuardedSerial, open_session_v2_guarded_explicit};
pub use session_v2_rx::{SessionV2RxSerial, open_session_v2_rx_explicit};
pub use session_v3_rx::{SessionV3RxSerial, open_session_v3_rx_explicit};
mod diagnostics;
pub use diagnostics::{
    CaptureLimits, CaptureSnapshot, CaptureTruncation, DiagnosticCapture, DiagnosticOperation,
    DiagnosticOutcome, DiagnosticRecord, DiagnosticSerial, TruncationReason,
};

use std::fmt;
use std::io::{self, Read, Write};
use std::time::Duration;

use cansim_application::{PhysicalMotorH2ControlPort, StagedMotorTarget};
use cansim_core::AdapterId;
use cansim_motor_target_v1::TargetCommand;
use cansim_physical::{
    GatewayDevicePayloadError, GatewayPacketCodec, GatewayPacketDecodeError,
    GatewayPacketStreamDecoder, GatewayPacketType, GatewayReceiveByteStream, GatewayReceiveSession,
    GatewayRequestId, GatewayTxControlError, GatewayTxResponse, GatewayTxSession,
    HostReceiptTimeUs, PhysicalChannelId, PhysicalGatewayEvent, capability_request,
};

/// Fixed H1 USB-UART protocol baud rate.
pub const H1_GATEWAY_BAUD_RATE: u32 = 115_200;
const READ_BUFFER_BYTES: usize = 256;

/// Failure while opening or using an explicit receive-only gateway port.
#[derive(Debug)]
pub enum Esp32SerialError {
    /// The operating system refused the explicitly named serial device.
    Open(serialport::Error),
    /// The capability request could not be written completely.
    Write(io::Error),
    /// A receive attempt failed for a reason other than a normal timeout.
    Read(io::Error),
    /// The capability request could not be constructed.
    Capability(GatewayDevicePayloadError),
}

impl fmt::Display for Esp32SerialError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(error) => write!(
                formatter,
                "could not open selected ESP32 serial port: {error}"
            ),
            Self::Write(error) => write!(
                formatter,
                "could not write gateway capability request: {error}"
            ),
            Self::Read(error) => write!(
                formatter,
                "could not read selected ESP32 serial port: {error}"
            ),
            Self::Capability(error) => write!(
                formatter,
                "could not build gateway capability request: {error}"
            ),
        }
    }
}

impl std::error::Error for Esp32SerialError {}

/// Failure while using the fixture-specific H2 control protocol over one
/// already selected serial stream.
#[derive(Debug)]
pub enum Esp32H2SerialError {
    /// The operating system refused the explicitly named serial device.
    Open(serialport::Error),
    /// The request could not be written completely.
    Write(io::Error),
    /// A receive attempt failed for a reason other than a normal timeout.
    Read(io::Error),
    /// A COBS/CRC packet was malformed at the serial boundary.
    Packet(GatewayPacketDecodeError),
    /// The receive-only H1 capability request could not be constructed.
    Capability(GatewayDevicePayloadError),
    /// The H2 arm/move/disarm lifecycle rejected the request or response.
    Control(GatewayTxControlError),
    /// Observation failed; new Arm/Move requests require a confirmed reconnect.
    ObservationFaultLatched,
}

impl fmt::Display for Esp32H2SerialError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(error) => write!(
                formatter,
                "could not open selected ESP32 serial port for H2: {error}"
            ),
            Self::Write(error) => write!(formatter, "could not write H2 gateway request: {error}"),
            Self::Read(error) => write!(
                formatter,
                "could not read selected ESP32 serial port: {error}"
            ),
            Self::Packet(error) => {
                write!(formatter, "received malformed H2 gateway packet: {error}")
            }
            Self::Capability(error) => write!(
                formatter,
                "could not build gateway capability request: {error}"
            ),
            Self::Control(error) => write!(
                formatter,
                "H2 gateway lifecycle rejected protocol data: {error:?}"
            ),
            Self::ObservationFaultLatched => write!(
                formatter,
                "H2 observation fault is latched; reconnect before Arm or Move"
            ),
        }
    }
}

impl std::error::Error for Esp32H2SerialError {}

/// One validated fact received by the H2 serial bridge.
///
/// `Control` preserves the arm, controller-acceptance, terminal, rejection,
/// and disarm evidence separately from ordinary H1 physical observations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Esp32H2GatewayInbound {
    /// An H1 capability or gateway observation fact.
    Physical(PhysicalGatewayEvent),
    /// A correlated H2 lifecycle result.
    Control(GatewayTxResponse),
}

/// Ordered evidence/errors from one bounded H2 OS read. An item error must be
/// reported without dropping the already-consumed prefix or tail.
pub type Esp32H2GatewayReadBatch = Vec<Result<Esp32H2GatewayInbound, Esp32H2SerialError>>;

/// Host-side H1 byte transport over a supplied stream.
#[derive(Debug)]
pub struct Esp32GatewaySerial<P> {
    port: P,
    stream: GatewayReceiveByteStream,
}

impl<P: Read + Write> Esp32GatewaySerial<P> {
    /// Binds one caller-supplied byte stream to one selected adapter/channel.
    #[must_use]
    pub const fn new(port: P, adapter: AdapterId, channel: PhysicalChannelId) -> Self {
        Self {
            port,
            stream: GatewayReceiveByteStream::new(adapter, channel),
        }
    }

    /// Sends the sole H1.4a host-to-device message: a capability request.
    pub fn begin_capabilities(
        &mut self,
        request_id: GatewayRequestId,
    ) -> Result<(), Esp32SerialError> {
        let bytes = self
            .stream
            .begin_capabilities(request_id)
            .map_err(Esp32SerialError::Capability)?;
        self.port
            .write_all(&bytes)
            .map_err(Esp32SerialError::Write)?;
        self.port.flush().map_err(Esp32SerialError::Write)
    }

    /// Repeats only the capability request with the caller's original request ID.
    ///
    /// This is a retry of the original receive handshake, not a new session:
    /// preserve any partially received report and the receive sequence state.
    pub fn retry_capabilities(
        &mut self,
        request_id: GatewayRequestId,
    ) -> Result<(), Esp32SerialError> {
        let packet = capability_request(request_id).map_err(Esp32SerialError::Capability)?;
        self.port
            .write_all(&GatewayPacketCodec::encode(&packet))
            .map_err(Esp32SerialError::Write)?;
        self.port.flush().map_err(Esp32SerialError::Write)
    }

    /// Reads at most one OS chunk and returns only typed receive-side evidence.
    pub fn read_once(
        &mut self,
        received_at: HostReceiptTimeUs,
    ) -> Result<Vec<PhysicalGatewayEvent>, Esp32SerialError> {
        let mut bytes = [0; READ_BUFFER_BYTES];
        match self.port.read(&mut bytes) {
            Ok(count) => Ok(self.stream.receive_bytes(received_at, &bytes[..count])),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                ) =>
            {
                Ok(Vec::new())
            }
            Err(error) => Err(Esp32SerialError::Read(error)),
        }
    }

    /// Clears partial packet and protocol-session state after a confirmed port boundary.
    pub fn reset_transport(&mut self) {
        self.stream.reset();
    }

    /// Returns the wrapped stream for test-only inspection or controlled shutdown.
    #[must_use]
    pub fn into_inner(self) -> P {
        self.port
    }
}

/// Opens exactly the caller-selected port with the fixed H1 receive-only profile.
pub fn open_explicit(
    path: &str,
    adapter: AdapterId,
    channel: PhysicalChannelId,
    timeout: Duration,
) -> Result<Esp32GatewaySerial<Box<dyn serialport::SerialPort>>, Esp32SerialError> {
    let port = serialport::new(path, H1_GATEWAY_BAUD_RATE)
        .timeout(timeout)
        .open()
        .map_err(Esp32SerialError::Open)?;
    Ok(Esp32GatewaySerial::new(port, adapter, channel))
}

/// Host-side serial bridge for the narrow H2 motor-target control protocol.
///
/// Constructing this value has no operating-system or CAN side effect. The
/// wrapped stream is deliberately supplied by the caller, and control packets
/// can only be created through [`GatewayTxSession`]'s arm → move → disarm
/// state machine. This type does not expose arbitrary CAN-frame transmission.
#[derive(Debug)]
pub struct Esp32H2GatewaySerial<P> {
    port: P,
    adapter: AdapterId,
    channel: PhysicalChannelId,
    decoder: GatewayPacketStreamDecoder,
    receive_session: GatewayReceiveSession,
    tx_session: GatewayTxSession,
    observation_fault_latched: bool,
}

impl<P: Read + Write> Esp32H2GatewaySerial<P> {
    /// Binds one caller-supplied stream to one selected adapter/channel.
    #[must_use]
    pub const fn new(port: P, adapter: AdapterId, channel: PhysicalChannelId) -> Self {
        Self {
            port,
            adapter,
            channel,
            decoder: GatewayPacketStreamDecoder::new(),
            receive_session: GatewayReceiveSession::new(adapter, channel),
            tx_session: GatewayTxSession::new(adapter, channel),
            observation_fault_latched: false,
        }
    }

    /// Sends the receive-side capability request needed to establish source scope.
    pub fn begin_capabilities(
        &mut self,
        request_id: GatewayRequestId,
    ) -> Result<(), Esp32H2SerialError> {
        let packet = self
            .receive_session
            .begin_capabilities(request_id)
            .map_err(Esp32H2SerialError::Capability)?;
        self.write_packet_or_reset(&packet)
    }

    /// Repeats the same receive-side capability request after a host-side
    /// serial-open reset race. This cannot arm, queue, or transmit CAN: the
    /// envelope is always the empty capability request with its original
    /// correlation ID. Callers must stop retrying once a matching report is
    /// retained.
    pub fn retry_capabilities(
        &mut self,
        request_id: GatewayRequestId,
    ) -> Result<(), Esp32H2SerialError> {
        let packet = capability_request(request_id).map_err(Esp32H2SerialError::Capability)?;
        self.write_packet_or_reset(&packet)
    }

    /// Sends the explicit fixture-specific arm request; it cannot enqueue CAN.
    pub fn begin_arm(&mut self, request_id: GatewayRequestId) -> Result<(), Esp32H2SerialError> {
        self.require_observation_continuity()?;
        let packet = self
            .tx_session
            .begin_arm(request_id)
            .map_err(Esp32H2SerialError::Control)?;
        self.write_packet_or_reset(&packet)
    }

    /// Sends the one guarded motor target command after an accepted arm grant.
    pub fn move_to(
        &mut self,
        request_id: GatewayRequestId,
        command: TargetCommand,
    ) -> Result<(), Esp32H2SerialError> {
        self.require_observation_continuity()?;
        let packet = self
            .tx_session
            .move_to(request_id, command)
            .map_err(Esp32H2SerialError::Control)?;
        self.write_packet_or_reset(&packet)
    }

    /// Sends disarm for the active H2 grant.
    pub fn begin_disarm(&mut self, request_id: GatewayRequestId) -> Result<(), Esp32H2SerialError> {
        let packet = self
            .tx_session
            .begin_disarm(request_id)
            .map_err(Esp32H2SerialError::Control)?;
        self.write_packet_or_reset(&packet)
    }

    /// Reads at most one OS chunk, preserving ordered evidence and item errors.
    ///
    /// An outer error means OS read failure. Packet/control errors are items in
    /// the batch, not early returns: a consumed chunk must not lose valid facts
    /// on either side of a fault. Callers must consume the whole batch and expose
    /// its errors, not filter them away. Arm/Move stay blocked after an item
    /// fault; retaining later observations or control results cannot restore TX.
    pub fn read_once(
        &mut self,
        received_at: HostReceiptTimeUs,
    ) -> Result<Esp32H2GatewayReadBatch, Esp32H2SerialError> {
        let mut bytes = [0; READ_BUFFER_BYTES];
        let count = match self.port.read(&mut bytes) {
            Ok(count) => count,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                ) =>
            {
                return Ok(Vec::new());
            }
            Err(error) => {
                self.observation_fault_latched = true;
                return Err(Esp32H2SerialError::Read(error));
            }
        };

        let mut output = Vec::new();
        for item in self.decoder.push(&bytes[..count]) {
            let packet = match item {
                Ok(packet) => packet,
                Err(error) => {
                    self.observation_fault_latched = true;
                    output.push(Err(Esp32H2SerialError::Packet(error)));
                    continue;
                }
            };
            match packet.packet_type() {
                GatewayPacketType::Capabilities | GatewayPacketType::GatewayEvent => {
                    output.extend(
                        self.receive_session
                            .ingest(&packet, received_at)
                            .into_iter()
                            .map(|event| Ok(Esp32H2GatewayInbound::Physical(event))),
                    );
                }
                GatewayPacketType::TxResult => {
                    let response = match self.tx_session.accept_result(&packet, received_at) {
                        Ok(response) => response,
                        Err(error) => {
                            self.observation_fault_latched = true;
                            output.push(Err(Esp32H2SerialError::Control(error)));
                            continue;
                        }
                    };
                    output.extend(
                        self.receive_session
                            .advance_through_correlated_result(response.metadata(), received_at)
                            .into_iter()
                            .map(|event| Ok(Esp32H2GatewayInbound::Physical(event))),
                    );
                    output.push(Ok(Esp32H2GatewayInbound::Control(response)));
                }
                GatewayPacketType::CapabilityRequest | GatewayPacketType::TxRequest => {
                    self.observation_fault_latched = true;
                    output.push(Err(Esp32H2SerialError::Control(
                        GatewayTxControlError::UnexpectedResponse,
                    )));
                }
            }
        }
        Ok(output)
    }

    /// Drops partial bytes, source scope, and H2 grant state at a confirmed
    /// serial disconnect/reconnect boundary. A fresh capability exchange and
    /// fresh arm are both required afterwards.
    pub fn reset_transport(&mut self) {
        self.reset_protocol_state();
        self.observation_fault_latched = false;
    }

    fn reset_protocol_state(&mut self) {
        self.decoder.reset();
        self.receive_session.reset();
        self.tx_session = GatewayTxSession::new(self.adapter, self.channel);
    }

    fn require_observation_continuity(&self) -> Result<(), Esp32H2SerialError> {
        if self.observation_fault_latched {
            Err(Esp32H2SerialError::ObservationFaultLatched)
        } else {
            Ok(())
        }
    }

    /// Returns the wrapped stream for controlled shutdown or test inspection.
    #[must_use]
    pub fn into_inner(self) -> P {
        self.port
    }

    fn write_packet(
        &mut self,
        packet: &cansim_physical::GatewayPacket,
    ) -> Result<(), Esp32H2SerialError> {
        let bytes = GatewayPacketCodec::encode(packet);
        self.port
            .write_all(&bytes)
            .map_err(Esp32H2SerialError::Write)?;
        self.port.flush().map_err(Esp32H2SerialError::Write)
    }

    fn write_packet_or_reset(
        &mut self,
        packet: &cansim_physical::GatewayPacket,
    ) -> Result<(), Esp32H2SerialError> {
        let result = self.write_packet(packet);
        if result.is_err() {
            // A partial host-to-gateway write has an unknown device-side
            // outcome. Drop the source scope and local grant rather than
            // allowing the caller to continue with ambiguous authority.
            // A write failure is not a confirmed reconnect. Never let internal
            // cleanup erase a prior observation fault and restore Arm eligibility.
            self.reset_protocol_state();
        }
        result
    }
}

// The inward application port deliberately exposes only the staged fixture
// target. This adapter remains unable to compose a raw CAN frame; it merely
// delegates to its independently guarded serial lifecycle.
impl<P: Read + Write> PhysicalMotorH2ControlPort for Esp32H2GatewaySerial<P> {
    type Error = Esp32H2SerialError;

    fn begin_arm(&mut self, request_id: GatewayRequestId) -> Result<(), Self::Error> {
        Self::begin_arm(self, request_id)
    }

    fn move_to(
        &mut self,
        request_id: GatewayRequestId,
        target: StagedMotorTarget,
    ) -> Result<(), Self::Error> {
        // `StagedMotorTarget` already admitted only 0..=1000. Reconstructing
        // the fixture's domain command cannot fail unless the two crate
        // contracts are changed inconsistently.
        let command = TargetCommand::move_to(target.target_ticks())
            .expect("a staged motor target remains valid for motor-target-v1");
        Self::move_to(self, request_id, command)
    }

    fn begin_disarm(&mut self, request_id: GatewayRequestId) -> Result<(), Self::Error> {
        Self::begin_disarm(self, request_id)
    }
}

/// Opens exactly the caller-selected port for the H2 protocol bridge.
///
/// Opening this explicit USB-UART path has no CAN effect. The returned bridge
/// still requires a successful capability exchange and a separate arm request
/// before it will encode the one fixture-specific target command.
pub fn open_h2_explicit(
    path: &str,
    adapter: AdapterId,
    channel: PhysicalChannelId,
    timeout: Duration,
) -> Result<Esp32H2GatewaySerial<Box<dyn serialport::SerialPort>>, Esp32H2SerialError> {
    let port = serialport::new(path, H1_GATEWAY_BAUD_RATE)
        .timeout(timeout)
        .open()
        .map_err(Esp32H2SerialError::Open)?;
    Ok(Esp32H2GatewaySerial::new(port, adapter, channel))
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use cansim_application::PhysicalMotorH2Session;
    use cansim_physical::{
        GatewayPacket, GatewayPacketCodec, GatewayPacketType, GatewayProtocolVersion,
    };

    use super::*;

    const ADAPTER: AdapterId = AdapterId::new(7);
    const CHANNEL: PhysicalChannelId = PhysicalChannelId::new(0);

    #[derive(Debug)]
    struct MemoryPort {
        read: Cursor<Vec<u8>>,
        written: Vec<u8>,
        max_read: usize,
    }

    #[derive(Debug)]
    struct FailFirstWritePort {
        read: Cursor<Vec<u8>>,
        written: Vec<u8>,
        failed_once: bool,
    }

    impl Read for FailFirstWritePort {
        fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
            self.read.read(output)
        }
    }

    impl Write for FailFirstWritePort {
        fn write(&mut self, input: &[u8]) -> io::Result<usize> {
            if !self.failed_once {
                self.failed_once = true;
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "test write failure",
                ));
            }
            self.written.extend_from_slice(input);
            Ok(input.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Read for MemoryPort {
        fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
            let limit = output.len().min(self.max_read);
            self.read.read(&mut output[..limit])
        }
    }

    impl Write for MemoryPort {
        fn write(&mut self, input: &[u8]) -> io::Result<usize> {
            self.written.extend_from_slice(input);
            Ok(input.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn sends_only_capability_request_and_maps_fragmented_capability_report() {
        let request = GatewayRequestId::new(9);
        let mut payload = Vec::new();
        payload.extend_from_slice(&1_u64.to_le_bytes());
        payload.extend_from_slice(&2_u64.to_le_bytes());
        payload.extend_from_slice(&0_u64.to_le_bytes());
        payload.extend_from_slice(&4_u64.to_le_bytes());
        payload.push(0);
        payload.extend_from_slice(&500_000_u32.to_le_bytes());
        payload.push(1);
        let report = GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::Capabilities,
            0,
            request,
            payload,
        )
        .unwrap();
        let report = GatewayPacketCodec::encode(&report);
        let split = report.len() / 2;
        let port = MemoryPort {
            read: Cursor::new(report),
            written: Vec::new(),
            max_read: split,
        };
        let mut serial = Esp32GatewaySerial::new(port, ADAPTER, CHANNEL);

        serial.begin_capabilities(request).unwrap();
        let first = serial.read_once(HostReceiptTimeUs::new(10)).unwrap();
        let second = serial.read_once(HostReceiptTimeUs::new(11)).unwrap();
        let port = serial.into_inner();
        assert!(GatewayPacketCodec::decode_framed(&port.written).is_ok());
        assert!(first.is_empty());
        assert!(matches!(
            second.as_slice(),
            [PhysicalGatewayEvent::Capabilities(_)]
        ));
    }

    #[test]
    fn h2_batch_retains_evidence_around_a_damaged_envelope_independent_of_read_split() {
        let input = [
            GatewayPacketCodec::encode(&capability_packet(GatewayRequestId::new(9), 13)),
            vec![2, 0], // Delimited, but missing the byte promised by COBS.
            GatewayPacketCodec::encode(&observed_packet(14, 0x101, &[1, 2, 3])),
        ]
        .concat();
        for max_read in [READ_BUFFER_BYTES, 1] {
            let mut serial = Esp32H2GatewaySerial::new(
                MemoryPort {
                    read: Cursor::new(input.clone()),
                    written: Vec::new(),
                    max_read,
                },
                ADAPTER,
                CHANNEL,
            );
            serial.begin_capabilities(GatewayRequestId::new(9)).unwrap();
            let mut kinds = Vec::new();
            for _ in 0..input.len() + 1 {
                for item in serial.read_once(HostReceiptTimeUs::new(10)).unwrap() {
                    kinds.push(match item {
                        Ok(Esp32H2GatewayInbound::Physical(
                            PhysicalGatewayEvent::Capabilities(_),
                        )) => "capability",
                        Ok(Esp32H2GatewayInbound::Physical(
                            PhysicalGatewayEvent::CanFrameObserved(_),
                        )) => "frame",
                        Err(Esp32H2SerialError::Packet(_)) => "packet-fault",
                        other => panic!("unexpected result: {other:?}"),
                    });
                }
            }
            assert_eq!(
                kinds,
                ["capability", "packet-fault", "frame"],
                "max_read={max_read}"
            );
        }
    }

    #[test]
    fn h2_batch_fault_latch_survives_write_error_cleanup_until_confirmed_reset() {
        let mut serial = Esp32H2GatewaySerial::new(
            FailFirstWritePort {
                read: Cursor::new(vec![2, 0]),
                written: Vec::new(),
                failed_once: true,
            },
            ADAPTER,
            CHANNEL,
        );
        assert!(matches!(
            serial
                .read_once(HostReceiptTimeUs::new(10))
                .unwrap()
                .as_slice(),
            [Err(Esp32H2SerialError::Packet(_))]
        ));
        // Cleanup after this failed capability write drops protocol state, but
        // it is not proof of a reconnect or renewed observation continuity.
        serial.port.failed_once = false;
        assert!(matches!(
            serial.retry_capabilities(GatewayRequestId::new(9)),
            Err(Esp32H2SerialError::Write(_))
        ));
        let written = serial.port.written.len();
        assert!(matches!(
            serial.begin_arm(GatewayRequestId::new(10)),
            Err(Esp32H2SerialError::ObservationFaultLatched)
        ));
        assert!(matches!(
            serial.move_to(
                GatewayRequestId::new(11),
                TargetCommand::move_to(725).unwrap()
            ),
            Err(Esp32H2SerialError::ObservationFaultLatched)
        ));
        assert_eq!(serial.port.written.len(), written);
        serial.reset_transport();
        assert!(matches!(
            serial.move_to(
                GatewayRequestId::new(11),
                TargetCommand::move_to(725).unwrap()
            ),
            Err(Esp32H2SerialError::Control(GatewayTxControlError::NotArmed))
        ));
        serial.begin_arm(GatewayRequestId::new(10)).unwrap();
    }

    fn established_h2_serial() -> Esp32H2GatewaySerial<MemoryPort> {
        let mut serial = Esp32H2GatewaySerial::new(
            MemoryPort {
                read: Cursor::new(GatewayPacketCodec::encode(&capability_packet(
                    GatewayRequestId::new(9),
                    13,
                ))),
                written: Vec::new(),
                max_read: READ_BUFFER_BYTES,
            },
            ADAPTER,
            CHANNEL,
        );
        serial.begin_capabilities(GatewayRequestId::new(9)).unwrap();
        assert!(matches!(
            serial
                .read_once(HostReceiptTimeUs::new(9))
                .unwrap()
                .as_slice(),
            [Ok(Esp32H2GatewayInbound::Physical(
                PhysicalGatewayEvent::Capabilities(_)
            ))]
        ));
        serial
    }

    #[test]
    fn h2_batch_preserves_pending_arm_response_after_control_error_without_restoring_move() {
        let mut serial = established_h2_serial();
        serial.begin_arm(GatewayRequestId::new(10)).unwrap();
        serial.port.read = Cursor::new(
            [
                GatewayPacketCodec::encode(&result_packet(14, GatewayRequestId::new(10), vec![1])),
                GatewayPacketCodec::encode(&result_packet(
                    14,
                    GatewayRequestId::new(10),
                    [vec![1], vec![7; 16], 99_u64.to_le_bytes().to_vec()].concat(),
                )),
                GatewayPacketCodec::encode(&observed_packet(15, 0x101, &[1, 2, 3])),
            ]
            .concat(),
        );
        assert!(matches!(
            serial
                .read_once(HostReceiptTimeUs::new(10))
                .unwrap()
                .as_slice(),
            [
                Err(Esp32H2SerialError::Control(_)),
                Ok(Esp32H2GatewayInbound::Control(GatewayTxResponse::Armed(_))),
                Ok(Esp32H2GatewayInbound::Physical(
                    PhysicalGatewayEvent::CanFrameObserved(_)
                )),
            ]
        ));
        let written = serial.port.written.len();
        assert!(matches!(
            serial.move_to(
                GatewayRequestId::new(11),
                TargetCommand::move_to(725).unwrap()
            ),
            Err(Esp32H2SerialError::ObservationFaultLatched)
        ));
        assert_eq!(serial.port.written.len(), written);
        serial.begin_disarm(GatewayRequestId::new(12)).unwrap();
        serial.port.read = Cursor::new(GatewayPacketCodec::encode(&result_packet(
            16,
            GatewayRequestId::new(12),
            vec![4],
        )));
        assert!(matches!(
            serial
                .read_once(HostReceiptTimeUs::new(11))
                .unwrap()
                .as_slice(),
            [Ok(Esp32H2GatewayInbound::Control(
                GatewayTxResponse::Disarmed(_)
            ))]
        ));
        assert!(matches!(
            serial.begin_arm(GatewayRequestId::new(13)),
            Err(Esp32H2SerialError::ObservationFaultLatched)
        ));
    }

    #[test]
    fn h2_batch_preserves_pending_acceptance_and_terminal_after_faults() {
        let mut serial = established_h2_serial();
        serial.begin_arm(GatewayRequestId::new(10)).unwrap();
        serial.port.read = Cursor::new(GatewayPacketCodec::encode(&result_packet(
            14,
            GatewayRequestId::new(10),
            [vec![1], vec![7; 16], 99_u64.to_le_bytes().to_vec()].concat(),
        )));
        assert!(matches!(
            serial
                .read_once(HostReceiptTimeUs::new(10))
                .unwrap()
                .as_slice(),
            [Ok(Esp32H2GatewayInbound::Control(
                GatewayTxResponse::Armed(_)
            ))]
        ));
        serial
            .move_to(
                GatewayRequestId::new(11),
                TargetCommand::move_to(725).unwrap(),
            )
            .unwrap();
        serial.port.read = Cursor::new(
            [
                GatewayPacketCodec::encode(&result_packet(15, GatewayRequestId::new(11), vec![2])),
                GatewayPacketCodec::encode(&result_packet(
                    15,
                    GatewayRequestId::new(11),
                    [vec![2], 42_u64.to_le_bytes().to_vec()].concat(),
                )),
                vec![2, 0],
                GatewayPacketCodec::encode(&result_packet(
                    16,
                    GatewayRequestId::new(11),
                    [vec![3], 42_u64.to_le_bytes().to_vec(), vec![0]].concat(),
                )),
                GatewayPacketCodec::encode(&observed_packet(17, 0x101, &[1, 2, 3])),
            ]
            .concat(),
        );
        assert!(matches!(
            serial
                .read_once(HostReceiptTimeUs::new(11))
                .unwrap()
                .as_slice(),
            [
                Err(Esp32H2SerialError::Control(_)),
                Ok(Esp32H2GatewayInbound::Control(GatewayTxResponse::Accepted(
                    _
                ))),
                Err(Esp32H2SerialError::Packet(_)),
                Ok(Esp32H2GatewayInbound::Control(GatewayTxResponse::Terminal(
                    _
                ))),
                Ok(Esp32H2GatewayInbound::Physical(
                    PhysicalGatewayEvent::CanFrameObserved(_)
                )),
            ]
        ));
        serial.begin_disarm(GatewayRequestId::new(12)).unwrap();
    }

    #[test]
    fn h2_batch_empty_and_unexpected_request_are_distinct() {
        let mut serial = established_h2_serial();
        assert!(
            serial
                .read_once(HostReceiptTimeUs::new(10))
                .unwrap()
                .is_empty()
        );
        // Empty reads are not faults; the existing explicit Arm path still works.
        serial.begin_arm(GatewayRequestId::new(10)).unwrap();
        serial.port.read = Cursor::new(
            [
                GatewayPacketCodec::encode(&capability_request(GatewayRequestId::new(88)).unwrap()),
                GatewayPacketCodec::encode(&observed_packet(14, 0x101, &[1, 2, 3])),
            ]
            .concat(),
        );
        assert!(matches!(
            serial
                .read_once(HostReceiptTimeUs::new(11))
                .unwrap()
                .as_slice(),
            [
                Err(Esp32H2SerialError::Control(
                    GatewayTxControlError::UnexpectedResponse
                )),
                Ok(Esp32H2GatewayInbound::Physical(
                    PhysicalGatewayEvent::CanFrameObserved(_)
                )),
            ]
        ));
    }

    #[test]
    fn h2_batch_os_read_failure_latches_but_normal_timeouts_do_not() {
        struct ReadErrorPort {
            kind: io::ErrorKind,
            written: Vec<u8>,
        }
        impl Read for ReadErrorPort {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::new(self.kind, "synthetic read result"))
            }
        }
        impl Write for ReadErrorPort {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                self.written.extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        for kind in [
            io::ErrorKind::TimedOut,
            io::ErrorKind::WouldBlock,
            io::ErrorKind::BrokenPipe,
        ] {
            let mut serial = Esp32H2GatewaySerial::new(
                ReadErrorPort {
                    kind,
                    written: Vec::new(),
                },
                ADAPTER,
                CHANNEL,
            );
            let result = serial.read_once(HostReceiptTimeUs::new(10));
            if kind == io::ErrorKind::BrokenPipe {
                assert!(matches!(result, Err(Esp32H2SerialError::Read(_))));
                assert!(matches!(
                    serial.begin_arm(GatewayRequestId::new(1)),
                    Err(Esp32H2SerialError::ObservationFaultLatched)
                ));
                assert!(serial.port.written.is_empty());
            } else {
                assert!(result.unwrap().is_empty());
                serial.begin_arm(GatewayRequestId::new(1)).unwrap();
                assert!(!serial.port.written.is_empty());
            }
        }
    }

    #[test]
    fn h2_bridge_preserves_ordered_arm_move_terminal_and_disarm_evidence() {
        let capability_request = GatewayRequestId::new(9);
        let capabilities = capability_packet(capability_request, 13);
        let arm = result_packet(
            14,
            GatewayRequestId::new(10),
            [vec![1], vec![7; 16], 99_u64.to_le_bytes().to_vec()].concat(),
        );
        let accepted = result_packet(
            15,
            GatewayRequestId::new(11),
            [vec![2], 42_u64.to_le_bytes().to_vec()].concat(),
        );
        let terminal = result_packet(
            16,
            GatewayRequestId::new(11),
            [vec![3], 42_u64.to_le_bytes().to_vec(), vec![0]].concat(),
        );
        let disarmed = result_packet(17, GatewayRequestId::new(12), vec![4]);
        let observed = observed_packet(18, 0x101, &[1, 2, 3]);
        let capability_bytes = GatewayPacketCodec::encode(&capabilities);
        let arm_bytes = GatewayPacketCodec::encode(&arm);
        let input = [
            capability_bytes.clone(),
            arm_bytes.clone(),
            GatewayPacketCodec::encode(&accepted),
            GatewayPacketCodec::encode(&terminal),
            GatewayPacketCodec::encode(&disarmed),
            GatewayPacketCodec::encode(&observed),
        ]
        .concat();
        let port = MemoryPort {
            read: Cursor::new(input),
            written: Vec::new(),
            max_read: 1,
        };
        let mut serial = Esp32H2GatewaySerial::new(port, ADAPTER, CHANNEL);

        serial.begin_capabilities(capability_request).unwrap();
        let capabilities = next_h2_inbound(&mut serial, 9);
        assert!(matches!(
            capabilities.as_slice(),
            [Esp32H2GatewayInbound::Physical(
                PhysicalGatewayEvent::Capabilities(_)
            )]
        ));
        serial.begin_arm(GatewayRequestId::new(10)).unwrap();
        let armed = next_h2_inbound(&mut serial, 10);
        serial
            .move_to(
                GatewayRequestId::new(11),
                TargetCommand::move_to(725).unwrap(),
            )
            .unwrap();
        let accepted = next_h2_inbound(&mut serial, 11);
        let terminal = next_h2_inbound(&mut serial, 12);
        serial.begin_disarm(GatewayRequestId::new(12)).unwrap();
        let disarmed = next_h2_inbound(&mut serial, 13);
        let observed = next_h2_inbound(&mut serial, 14);

        assert!(matches!(
            armed.as_slice(),
            [Esp32H2GatewayInbound::Control(GatewayTxResponse::Armed(_))]
        ));
        assert!(matches!(
            accepted.as_slice(),
            [Esp32H2GatewayInbound::Control(GatewayTxResponse::Accepted(
                _
            ))]
        ));
        assert!(matches!(
            terminal.as_slice(),
            [Esp32H2GatewayInbound::Control(GatewayTxResponse::Terminal(
                _
            ))]
        ));
        assert!(matches!(
            disarmed.as_slice(),
            [Esp32H2GatewayInbound::Control(GatewayTxResponse::Disarmed(
                _
            ))]
        ));
        assert!(matches!(
            observed.as_slice(),
            [Esp32H2GatewayInbound::Physical(
                PhysicalGatewayEvent::CanFrameObserved(_)
            )]
        ));

        let port = serial.into_inner();
        let mut written = GatewayPacketStreamDecoder::new();
        let requests = written
            .push(&port.written)
            .into_iter()
            .map(Result::unwrap)
            .collect::<Vec<_>>();
        assert_eq!(
            requests
                .iter()
                .map(GatewayPacket::packet_type)
                .collect::<Vec<_>>(),
            vec![
                GatewayPacketType::CapabilityRequest,
                GatewayPacketType::TxRequest,
                GatewayPacketType::TxRequest,
                GatewayPacketType::TxRequest
            ]
        );
        assert_eq!(
            requests[2].payload(),
            &[
                2, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 0xd5, 0x02, 1
            ]
        );
    }

    #[test]
    fn h2_bridge_rejects_a_move_before_a_correlated_arm_grant() {
        let port = MemoryPort {
            read: Cursor::new(Vec::new()),
            written: Vec::new(),
            max_read: READ_BUFFER_BYTES,
        };
        let mut serial = Esp32H2GatewaySerial::new(port, ADAPTER, CHANNEL);

        assert!(matches!(
            serial.move_to(
                GatewayRequestId::new(1),
                TargetCommand::move_to(725).unwrap(),
            ),
            Err(Esp32H2SerialError::Control(GatewayTxControlError::NotArmed))
        ));
    }

    #[test]
    fn h2_capability_retry_repeats_only_the_original_empty_capability_request() {
        let request = GatewayRequestId::new(9);
        let port = MemoryPort {
            read: Cursor::new(Vec::new()),
            written: Vec::new(),
            max_read: READ_BUFFER_BYTES,
        };
        let mut serial = Esp32H2GatewaySerial::new(port, ADAPTER, CHANNEL);

        serial.begin_capabilities(request).unwrap();
        serial.retry_capabilities(request).unwrap();

        let port = serial.into_inner();
        let mut decoder = GatewayPacketStreamDecoder::new();
        let requests = decoder
            .push(&port.written)
            .into_iter()
            .map(Result::unwrap)
            .collect::<Vec<_>>();
        assert_eq!(requests.len(), 2);
        for packet in requests {
            assert_eq!(packet.packet_type(), GatewayPacketType::CapabilityRequest);
            assert_eq!(packet.request_id(), request);
            assert!(packet.payload().is_empty());
        }
    }

    #[test]
    fn receive_only_retry_preserves_fragmented_reply_and_writes_only_capability_requests() {
        // A lost initial write/report must be recoverable without reinitializing
        // the byte decoder or acquiring any H2 control capability.
        let request = GatewayRequestId::new(9);
        let bytes = GatewayPacketCodec::encode(&capability_packet(request, 13));
        let port = MemoryPort {
            max_read: bytes.len() / 2,
            read: Cursor::new(bytes),
            written: Vec::new(),
        };
        let mut serial = Esp32GatewaySerial::new(port, ADAPTER, CHANNEL);
        serial.begin_capabilities(request).unwrap();
        assert!(
            serial
                .read_once(HostReceiptTimeUs::new(10))
                .unwrap()
                .is_empty()
        );
        serial.retry_capabilities(request).unwrap();
        let mut events = serial.read_once(HostReceiptTimeUs::new(11)).unwrap();
        events.extend(serial.read_once(HostReceiptTimeUs::new(12)).unwrap());
        assert!(matches!(
            events.as_slice(),
            [PhysicalGatewayEvent::Capabilities(_)]
        ));
        let mut decoder = GatewayPacketStreamDecoder::new();
        let requests = decoder.push(&serial.into_inner().written);
        assert_eq!(requests.len(), 2);
        for packet in requests {
            let packet = packet.unwrap();
            assert_eq!(packet.packet_type(), GatewayPacketType::CapabilityRequest);
            assert_eq!(packet.request_id(), request);
            assert!(packet.payload().is_empty());
        }
    }

    #[test]
    fn application_owned_h2_port_can_dispatch_only_its_explicit_arm_request() {
        let port = MemoryPort {
            read: Cursor::new(Vec::new()),
            written: Vec::new(),
            max_read: READ_BUFFER_BYTES,
        };
        let mut serial = Esp32H2GatewaySerial::new(port, ADAPTER, CHANNEL);
        let mut application =
            PhysicalMotorH2Session::live_esp32_gateway(ADAPTER, CHANNEL, 8, 8).unwrap();

        assert_eq!(application.request_arm(&mut serial).unwrap().value(), 1);
        let port = serial.into_inner();
        let request = GatewayPacketCodec::decode_framed(&port.written).unwrap();
        assert_eq!(request.packet_type(), GatewayPacketType::TxRequest);
        assert_eq!(request.request_id(), GatewayRequestId::new(1));
        assert_eq!(request.payload(), &[1]);
    }

    #[test]
    fn h2_bridge_fails_closed_after_a_write_with_unknown_device_outcome() {
        let port = FailFirstWritePort {
            read: Cursor::new(Vec::new()),
            written: Vec::new(),
            failed_once: false,
        };
        let mut serial = Esp32H2GatewaySerial::new(port, ADAPTER, CHANNEL);

        assert!(matches!(
            serial.begin_arm(GatewayRequestId::new(1)),
            Err(Esp32H2SerialError::Write(_))
        ));
        serial.begin_arm(GatewayRequestId::new(2)).unwrap();

        let port = serial.into_inner();
        let request = GatewayPacketCodec::decode_framed(&port.written).unwrap();
        assert_eq!(request.request_id(), GatewayRequestId::new(2));
        assert_eq!(request.payload(), &[1]);
    }

    fn capability_packet(request_id: GatewayRequestId, stream_sequence: u64) -> GatewayPacket {
        let mut payload = metadata_payload(stream_sequence);
        payload.extend_from_slice(&500_000_u32.to_le_bytes());
        payload.push(1);
        GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::Capabilities,
            0,
            request_id,
            payload,
        )
        .unwrap()
    }

    fn result_packet(
        stream_sequence: u64,
        request_id: GatewayRequestId,
        body: Vec<u8>,
    ) -> GatewayPacket {
        let mut payload = metadata_payload(stream_sequence);
        payload.extend_from_slice(&body);
        GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::TxResult,
            0,
            request_id,
            payload,
        )
        .unwrap()
    }

    fn metadata_payload(stream_sequence: u64) -> Vec<u8> {
        let mut payload = Vec::new();
        payload.extend_from_slice(&11_u64.to_le_bytes());
        payload.extend_from_slice(&12_u64.to_le_bytes());
        payload.extend_from_slice(&stream_sequence.to_le_bytes());
        payload.extend_from_slice(&14_u64.to_le_bytes());
        payload.push(0);
        payload
    }

    fn observed_packet(stream_sequence: u64, identifier: u16, data: &[u8]) -> GatewayPacket {
        let mut payload = metadata_payload(stream_sequence);
        payload.extend_from_slice(&[1, 0]);
        payload.extend_from_slice(&identifier.to_le_bytes());
        payload.push(u8::try_from(data.len()).unwrap());
        payload.extend_from_slice(data);
        GatewayPacket::new(
            GatewayProtocolVersion::V1,
            GatewayPacketType::GatewayEvent,
            0,
            GatewayRequestId::new(0),
            payload,
        )
        .unwrap()
    }

    fn next_h2_inbound(
        serial: &mut Esp32H2GatewaySerial<MemoryPort>,
        received_at: u64,
    ) -> Vec<Esp32H2GatewayInbound> {
        for _ in 0..512 {
            let inbound = serial
                .read_once(HostReceiptTimeUs::new(received_at))
                .unwrap();
            if !inbound.is_empty() {
                return inbound.into_iter().map(Result::unwrap).collect();
            }
        }
        panic!("test input did not produce a complete H2 packet");
    }
}
