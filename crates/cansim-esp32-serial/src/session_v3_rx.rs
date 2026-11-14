//! Explicit wire3 capture-only byte adapter. No fallback or application TX.
use cansim_application::RxSessionV3Port;
use cansim_physical::gateway_packet_v3::GatewayPacketV3Codec;
use cansim_physical::gateway_session_payload_v3::SessionPayloadV3;
use std::io::{Read, Write};

pub struct SessionV3RxSerial<P> {
    port: P,
}
impl<P> SessionV3RxSerial<P> {
    /// Caller supplies bounded I/O. The production opener uses 50 ms reads;
    /// OS open/write/flush calls cannot be preempted by the application deadline.
    pub const fn new(port: P) -> Self {
        Self { port }
    }
    pub fn with_diagnostics(
        self,
        capture: crate::DiagnosticCapture,
    ) -> SessionV3RxSerial<crate::DiagnosticSerial<P>> {
        SessionV3RxSerial::new(crate::DiagnosticSerial::new(self.port, capture))
    }
}
impl<P: Read + Write> RxSessionV3Port for SessionV3RxSerial<P> {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        let packet = GatewayPacketV3Codec::decode_framed(bytes)
            .map_err(|e| format!("invalid wire3 control envelope: {e:?}"))?;
        if !matches!(
            SessionPayloadV3::decode(&packet),
            Ok(SessionPayloadV3::Discover | SessionPayloadV3::Start(_) | SessionPayloadV3::Stop(_))
        ) {
            return Err("wire3 receive port refuses non-capture control".into());
        }
        crate::session_v2_rx::write_exact(&mut self.port, bytes)
    }
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, String> {
        crate::session_v2_rx::read_bounded(&mut self.port, buffer)
    }
}
/// Must be called only by an explicitly selected reserved source factory.
/// Serial open can affect board reset lines; enumeration/status never calls it.
pub fn open_session_v3_rx_explicit(
    path: &str,
) -> Result<SessionV3RxSerial<Box<dyn serialport::SerialPort>>, String> {
    crate::session_v2_rx::open_serial_explicit(path).map(SessionV3RxSerial::new)
}
