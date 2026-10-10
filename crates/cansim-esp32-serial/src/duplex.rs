//! H2 wire adapter for the application-owned duplex worker.
use crate::{Esp32H2GatewayInbound, Esp32H2GatewaySerial, Esp32H2SerialError, open_h2_explicit};
use cansim_application::{
    MotorH2DuplexPort, MotorH2Intake, PhysicalMotorH2ControlPort, StagedMotorTarget,
};
use cansim_core::AdapterId;
use cansim_physical::{
    GatewayRequestId, HostReceiptTimeUs, PhysicalChannelId, PhysicalGatewayEvent,
};
use std::{
    io::{Read, Write},
    time::Duration,
};

pub struct Esp32H2Duplex<P> {
    serial: Esp32H2GatewaySerial<P>,
    capability_attempts: u8,
    capability_seen: bool,
}
impl<P: Read + Write + Send + 'static> Esp32H2Duplex<P> {
    /// Supplied streams must bound their I/O. This writes only the receive-side
    /// capability request; construction neither arms nor sends CAN.
    pub fn new(mut serial: Esp32H2GatewaySerial<P>) -> Result<Self, Esp32H2SerialError> {
        serial.begin_capabilities(GatewayRequestId::new(1))?;
        Ok(Self {
            serial,
            capability_attempts: 1,
            capability_seen: false,
        })
    }
    pub fn into_inner(self) -> P {
        self.serial.into_inner()
    }
}
impl<P: Read + Write + Send + 'static> PhysicalMotorH2ControlPort for Esp32H2Duplex<P> {
    type Error = Esp32H2SerialError;
    fn begin_arm(&mut self, id: GatewayRequestId) -> Result<(), Self::Error> {
        self.serial.begin_arm(id)
    }
    fn move_to(
        &mut self,
        id: GatewayRequestId,
        target: StagedMotorTarget,
    ) -> Result<(), Self::Error> {
        PhysicalMotorH2ControlPort::move_to(&mut self.serial, id, target)
    }
    fn begin_disarm(&mut self, id: GatewayRequestId) -> Result<(), Self::Error> {
        self.serial.begin_disarm(id)
    }
}
impl<P: Read + Write + Send + 'static> MotorH2DuplexPort for Esp32H2Duplex<P> {
    fn poll(&mut self, time: HostReceiptTimeUs) -> Result<Vec<MotorH2Intake>, String> {
        if !self.capability_seen
            && self.capability_attempts < 3
            && time.value() >= u64::from(self.capability_attempts) * 500_000
        {
            // Count even an uncertain write. Retry before read: consumed input
            // must never be discarded because a later handshake write failed.
            self.capability_attempts += 1;
            self.serial
                .retry_capabilities(GatewayRequestId::new(1))
                .map_err(|error| error.to_string())?;
        }
        let batch = self
            .serial
            .read_once(time)
            .map_err(|error| error.to_string())?;
        Ok(batch
            .into_iter()
            .map(|item| match item {
                Ok(Esp32H2GatewayInbound::Physical(event)) => {
                    self.capability_seen |= matches!(event, PhysicalGatewayEvent::Capabilities(_));
                    MotorH2Intake::Observation(event)
                }
                Ok(Esp32H2GatewayInbound::Control(response)) => MotorH2Intake::Response(response),
                Err(error) => MotorH2Intake::Fault(error.to_string()),
            })
            .collect())
    }
}
/// Caller acquires the shared reservation first. Read timeout is 50 ms;
/// it does not establish a total write_all/flush deadline or OS-wide exclusion.
pub fn open_duplex_explicit(
    path: &str,
    adapter: AdapterId,
    channel: PhysicalChannelId,
) -> Result<Esp32H2Duplex<Box<dyn serialport::SerialPort>>, Esp32H2SerialError> {
    Esp32H2Duplex::new(open_h2_explicit(
        path,
        adapter,
        channel,
        Duration::from_millis(50),
    )?)
}
