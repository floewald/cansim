//! Explicit fixed guarded-v2 grammar, not a generic CAN transmitter or policy.
use cansim_application::RxSessionV2Port;
use cansim_physical::{
    gateway_packet_v2::GatewayPacketV2Codec, gateway_session_payload_v2::SessionPayloadV2,
    gateway_tx_payload_v2::TxRequestPayloadV2,
};
use std::io::{Read, Write};

/// Use only with the separately selected guarded image and audited application
/// owner. Grammar validation here does not establish scope/grant/audit authority.
pub struct SessionV2GuardedSerial<P> {
    port: P,
    first_fault: Option<crate::first_fault::FirstFaultProbe>,
}
impl<P> SessionV2GuardedSerial<P> {
    /// Supplied stream must bound reads; the explicit OS opener uses 50 ms.
    /// Construction sends nothing and neither probes nor infers firmware mode.
    pub const fn new(port: P) -> Self {
        Self {
            port,
            first_fault: None,
        }
    }
    pub fn with_diagnostics(
        self,
        capture: crate::DiagnosticCapture,
    ) -> SessionV2GuardedSerial<crate::DiagnosticSerial<P>> {
        SessionV2GuardedSerial {
            port: crate::DiagnosticSerial::new(self.port, capture),
            first_fault: self.first_fault,
        }
    }
    /// Explicit experimental Rust R4 selection only; never infer support from
    /// USB identity. Normal traffic/retry behavior is unchanged. This adds no
    /// query on close/Drop: an authorized caller must invoke inspection.
    pub fn with_first_fault_diagnostics(mut self, result: crate::FirstFaultCapture) -> Self {
        self.first_fault = Some(crate::first_fault::FirstFaultProbe::new(result));
        self
    }
}
impl<P: Read + Write> RxSessionV2Port for SessionV2GuardedSerial<P> {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        let packet = GatewayPacketV2Codec::decode_framed(bytes)
            .map_err(|e| format!("invalid guarded v2 envelope: {e:?}"))?;
        let capture = matches!(
            SessionPayloadV2::decode(&packet),
            Ok(SessionPayloadV2::Discover | SessionPayloadV2::Start(_) | SessionPayloadV2::Stop(_))
        );
        if !capture && TxRequestPayloadV2::decode(&packet).is_err() {
            return Err("guarded v2 port refuses unsupported or invalid request".into());
        }
        // Preserve original bytes and uncertainty. No re-encoding, fallback,
        // policy/authority mutation or retry of a failed logical dispatch.
        let result = crate::session_v2_rx::write_exact(&mut self.port, bytes);
        if result.is_err()
            && let Some(probe) = &mut self.first_fault
        {
            probe.inhibit("uncertain original write/flush");
        }
        result
    }
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, String> {
        let result = crate::session_v2_rx::read_bounded(&mut self.port, buffer);
        if let Some(probe) = &mut self.first_fault {
            match &result {
                Ok(n) if *n <= buffer.len() => probe.observe(&buffer[..*n]),
                _ => probe.inhibit("original reader unavailable"),
            }
        }
        result
    }
    fn inspect_first_fault(&mut self, original: &cansim_application::RxSessionV2Receipt) {
        if let Some(probe) = self.first_fault.take() {
            probe.inspect(&mut self.port, original)
        }
    }
}
/// Only a deliberate selected-profile action may call this: serial open can
/// change reset lines. Caller reserves ownership/preflights storage first.
pub fn open_session_v2_guarded_explicit(
    path: &str,
) -> Result<SessionV2GuardedSerial<Box<dyn serialport::SerialPort>>, String> {
    crate::session_v2_rx::open_serial_explicit(path).map(SessionV2GuardedSerial::new)
}
