#![forbid(unsafe_code)]

//! Explicit-port, receive-only transport for the H1 ESP32 gateway protocol.
//!
//! This adapter opens only a caller-named serial port. It sends the correlated
//! capability request and maps incoming COBS/CRC bytes into typed facts. It
//! does not enumerate/select ports, arm a bus, or expose CAN transmission.

use std::fmt;
use std::io::{self, Read, Write};
use std::time::Duration;

use cansim_core::AdapterId;
use cansim_physical::{
    GatewayDevicePayloadError, GatewayReceiveByteStream, GatewayRequestId, HostReceiptTimeUs,
    PhysicalChannelId, PhysicalGatewayEvent,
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

#[cfg(test)]
mod tests {
    use std::io::Cursor;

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
}
