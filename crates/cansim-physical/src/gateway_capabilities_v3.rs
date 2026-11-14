//! One capability record shared by v3 discovery, Ready and receive evidence.
//! Reported configuration is not selected-profile agreement or readiness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GatewayCapabilitiesV3 {
    pub nominal_bitrate_bps: u32,
    pub supports_classic_can: bool,
    pub supports_can_fd: bool,
    pub data_bitrate_bps: Option<u32>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidGatewayCapabilitiesV3;
impl std::fmt::Display for InvalidGatewayCapabilitiesV3 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("invalid v3 capabilities")
    }
}
impl std::error::Error for InvalidGatewayCapabilitiesV3 {}
impl GatewayCapabilitiesV3 {
    pub fn validate(self) -> Result<(), InvalidGatewayCapabilitiesV3> {
        if self.nominal_bitrate_bps == 0
            || !self.supports_classic_can
            || self.supports_can_fd != self.data_bitrate_bps.is_some()
            || self.data_bitrate_bps == Some(0)
        {
            Err(InvalidGatewayCapabilitiesV3)
        } else {
            Ok(())
        }
    }
    pub fn encode(self) -> Result<[u8; 9], InvalidGatewayCapabilitiesV3> {
        self.validate()?;
        let mut bytes = [0; 9];
        bytes[..4].copy_from_slice(&self.nominal_bitrate_bps.to_le_bytes());
        bytes[4] = if self.supports_can_fd { 3 } else { 1 };
        bytes[5..].copy_from_slice(&self.data_bitrate_bps.unwrap_or(0).to_le_bytes());
        Ok(bytes)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, InvalidGatewayCapabilitiesV3> {
        if bytes.len() != 9 || !matches!(bytes[4], 1 | 3) {
            return Err(InvalidGatewayCapabilitiesV3);
        }
        let data = u32::from_le_bytes(bytes[5..9].try_into().expect("checked length"));
        let value = Self {
            nominal_bitrate_bps: u32::from_le_bytes(bytes[..4].try_into().expect("checked length")),
            supports_classic_can: true,
            supports_can_fd: bytes[4] == 3,
            data_bitrate_bps: (data != 0).then_some(data),
        };
        value.validate()?;
        Ok(value)
    }
}
