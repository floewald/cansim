//! Installed backend profile limits, not discovered device capabilities.
use cansim_application::{CanChannelBinding, CanSetupError, CanSetupProvider};

pub const ESP32_GUARDED_SETUP_PROVIDER: &str = "esp32-guarded-v2";
pub struct Esp32GuardedSetupProvider;
impl CanSetupProvider for Esp32GuardedSetupProvider {
    fn provider_key(&self) -> &'static str {
        ESP32_GUARDED_SETUP_PROVIDER
    }
    fn validate_intent(&self, binding: &CanChannelBinding) -> Result<(), CanSetupError> {
        // This profile cannot reconfigure the deployed controller. Do not turn
        // desired settings into a claim that the gateway applied them.
        if binding.provider_key() != ESP32_GUARDED_SETUP_PROVIDER
            || binding.channel() != 0
            || binding.nominal_bitrate_bps() != 500_000
            || binding.data_bitrate_bps().is_some()
        {
            Err(CanSetupError::UnsupportedProfile)
        } else {
            Ok(())
        }
    }
}
