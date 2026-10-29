//! Explicit schema3: R5 restart evidence plus raw ROM reasons for each CPU.
use crate::{
    GatewayRequestId,
    gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Type as Kind},
    gateway_restart_payload_v2::RestartReport,
};

/// `255` means unavailable/out of byte range, not a particular reset cause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawRestartReport {
    pub restart: RestartReport,
    pub cpu0_raw: u8,
    pub cpu1_raw: u8,
}

pub fn raw_restart_request(id: GatewayRequestId) -> Result<GatewayPacketV2, &'static str> {
    if id.value() == 0 {
        return Err("zero diagnostic request ID");
    }
    GatewayPacketV2::new(Kind::FaultQuery, id, vec![3]).map_err(|_| "invalid raw restart request")
}
pub fn decode_raw_restart_request(packet: &GatewayPacketV2) -> Result<(), &'static str> {
    if packet.packet_type() != Kind::FaultQuery
        || packet.request_id().value() == 0
        || packet.payload() != [3]
    {
        return Err("invalid raw restart query");
    }
    Ok(())
}
impl RawRestartReport {
    pub fn to_packet(self, id: GatewayRequestId) -> Result<GatewayPacketV2, &'static str> {
        let mut compatible = self.restart;
        let stage = compatible.restart.previous.map(|b| b.stage);
        if let Some(b) = compatible.restart.previous.as_mut() {
            b.validate()?;
            if matches!(b.stage, 11 | 12) {
                b.stage = 10;
            }
        }
        let mut payload = compatible.to_packet(id)?.payload().to_vec();
        payload[0] = 3;
        if let Some(stage) = stage {
            let index = payload.len() - 30;
            payload[index] = stage;
        }
        payload.extend([self.cpu0_raw, self.cpu1_raw]);
        GatewayPacketV2::new(Kind::FaultReport, id, payload).map_err(|_| "schema3 report too large")
    }
    pub fn decode(packet: &GatewayPacketV2) -> Result<Self, &'static str> {
        if packet.packet_type() != Kind::FaultReport
            || packet.payload().first() != Some(&3)
            || packet.payload().len() < 60
        {
            return Err("not a schema3 fault report");
        }
        let payload = packet.payload();
        let len = payload.len();
        let mut legacy = payload[..len - 2].to_vec();
        legacy[0] = 2;
        let stage_index = legacy.len() - 30;
        let stage = legacy[stage_index];
        if matches!(stage, 11 | 12) {
            legacy[stage_index] = 10;
        }
        let mut restart = RestartReport::decode(
            &GatewayPacketV2::new(Kind::FaultReport, packet.request_id(), legacy)
                .map_err(|_| "invalid schema3")?,
        )?;
        if let Some(b) = restart.restart.previous.as_mut() {
            b.stage = stage;
            b.validate()?;
        }
        let result = Self {
            restart,
            cpu0_raw: payload[len - 2],
            cpu1_raw: payload[len - 1],
        };
        result.to_packet(packet.request_id())?;
        Ok(result)
    }
}
