//! Explicit v2-only receive byte port. No legacy fallback or CAN command path.
use cansim_application::RxSessionV2Port;
use cansim_physical::gateway_packet_v2::GatewayPacketV2Codec;
use cansim_physical::gateway_session_payload_v2::SessionPayloadV2;
use std::{
    io::{self, Read, Write},
    time::Duration,
};
pub struct SessionV2RxSerial<P> {
    port: P,
}
impl<P> SessionV2RxSerial<P> {
    /// The supplied stream must bound reads; the production opener uses 50 ms.
    pub const fn new(port: P) -> Self {
        Self { port }
    }
    pub fn with_diagnostics(
        self,
        capture: crate::DiagnosticCapture,
    ) -> SessionV2RxSerial<crate::DiagnosticSerial<P>> {
        SessionV2RxSerial::new(crate::DiagnosticSerial::new(self.port, capture))
    }
}
impl<P: Read + Write> RxSessionV2Port for SessionV2RxSerial<P> {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        let packet = GatewayPacketV2Codec::decode_framed(bytes)
            .map_err(|e| format!("invalid session control envelope: {e:?}"))?;
        if !matches!(
            SessionPayloadV2::decode(&packet),
            Ok(SessionPayloadV2::Discover | SessionPayloadV2::Start(_) | SessionPayloadV2::Stop(_))
        ) {
            return Err("receive-only v2 port refuses non-capture control".into());
        }
        write_exact(&mut self.port, bytes)
    }
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, String> {
        read_bounded(&mut self.port, buffer)
    }
}
// Private transport mechanics shared by explicit profiles; never public raw TX.
pub(crate) fn write_exact(port: &mut impl Write, bytes: &[u8]) -> Result<(), String> {
    port.write_all(bytes)
        .and_then(|()| port.flush())
        .map_err(|e| format!("uncertain write/flush: {e}"))
}
pub(crate) fn read_bounded(port: &mut impl Read, buffer: &mut [u8]) -> Result<usize, String> {
    let n = buffer.len().min(256);
    match port.read(&mut buffer[..n]) {
        Ok(0) => Err("serial byte stream closed".into()),
        Ok(n) => Ok(n),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
            ) =>
        {
            Ok(0)
        }
        Err(e) => Err(e.to_string()),
    }
}
/// Caller reserves the endpoint before opening. Opening a serial device can
/// affect board reset lines; never invoke from automatic discovery/UI queries.
pub fn open_session_v2_rx_explicit(
    path: &str,
) -> Result<SessionV2RxSerial<Box<dyn serialport::SerialPort>>, String> {
    open_serial_explicit(path).map(SessionV2RxSerial::new)
}
pub(crate) fn open_serial_explicit(path: &str) -> Result<Box<dyn serialport::SerialPort>, String> {
    if path.is_empty()
        || path.len() > 256
        || path.trim() != path
        || path.chars().any(char::is_control)
    {
        return Err("explicit bounded serial endpoint required".into());
    }
    serialport::new(path, crate::H1_GATEWAY_BAUD_RATE)
        .timeout(Duration::from_millis(50))
        .open()
        .map_err(|e| e.to_string())
}
