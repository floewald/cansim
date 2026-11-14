//! Active process-local CAN setup. Explicit snapshot I/O is a separate adapter;
//! these configuration operations never enumerate or open hardware.
use cansim_application::{CanChannelBinding, CanHardwareSetup};
use cansim_esp32_serial::{
    C5_RECEIVE_SETUP_PROVIDER, C5ReceiveSetupProvider, ESP32_GUARDED_SETUP_PROVIDER,
    Esp32GuardedSetupProvider,
};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct SetupBinding {
    pub network: String,
    pub provider_key: String,
    pub endpoint: String,
    pub channel: u8,
    pub nominal_bitrate_bps: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_bitrate_bps: Option<u32>,
}
impl SetupBinding {
    pub(super) fn into_binding(self) -> Result<CanChannelBinding, String> {
        // Missing/null data rate is Classic intent, never an inferred FD default.
        // The C5 policy consequently refuses either form when FD is selected.
        match self.data_bitrate_bps {
            Some(data) => CanChannelBinding::new_fd(
                self.network,
                self.provider_key,
                self.endpoint,
                self.channel,
                self.nominal_bitrate_bps,
                data,
            ),
            None => CanChannelBinding::new(
                self.network,
                self.provider_key,
                self.endpoint,
                self.channel,
                self.nominal_bitrate_bps,
            ),
        }
        .map_err(|e| e.to_string())
    }
}
impl From<&CanChannelBinding> for SetupBinding {
    fn from(b: &CanChannelBinding) -> Self {
        Self {
            network: b.network().into(),
            provider_key: b.provider_key().into(),
            endpoint: b.endpoint().into(),
            channel: b.channel(),
            nominal_bitrate_bps: b.nominal_bitrate_bps(),
            data_bitrate_bps: b.data_bitrate_bps(),
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SetupProvider {
    key: &'static str,
    label: &'static str,
    installed: bool,
    detail: &'static str,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetupSnapshot {
    pub revision: String,
    pub(super) bindings: Vec<SetupBinding>,
    providers: Vec<SetupProvider>,
}
fn snapshot(setup: &CanHardwareSetup) -> SetupSnapshot {
    SetupSnapshot {
        revision: setup.revision().to_string(),
        bindings: setup.bindings().iter().map(SetupBinding::from).collect(),
        providers: vec![
            SetupProvider {
                key: ESP32_GUARDED_SETUP_PROVIDER,
                label: "ESP32 guarded v2",
                installed: true,
                detail: "Backend profile: Classic CAN, channel 0, 500000 bit/s; required session-v2-guarded firmware. Device/firmware unverified until connection handshake.",
            },
            SetupProvider {
                key: C5_RECEIVE_SETUP_PROVIDER,
                label: "ESP32-C5 CAN FD receive",
                installed: true,
                detail: "Configuration only: CAN FD, channel 0, 500000 nominal / 2000000 data bit/s. Product capture UI is pending; commissioning uses the explicit wire3 command. Device/firmware unverified.",
            },
            SetupProvider {
                key: "vector",
                label: "Vector",
                installed: false,
                detail: "Not implemented. Exact interface, SDK and operating-system compatibility must be selected.",
            },
            SetupProvider {
                key: "custom",
                label: "Third-party / custom",
                installed: false,
                detail: "No driver installed. A specific adapter must implement the CAN contracts; not necessarily the ESP protocol.",
            },
        ],
    }
}
fn revision(text: &str) -> Result<u64, String> {
    if text.is_empty()
        || text.len() > 20
        || !text.bytes().all(|b| b.is_ascii_digit())
        || (text.len() > 1 && text.starts_with('0'))
    {
        return Err("invalid CAN setup revision".into());
    }
    text.parse()
        .map_err(|_| "CAN setup revision out of range".into())
}
#[derive(Default)]
pub(crate) struct NativeCanSetup(Mutex<CanHardwareSetup>);
impl NativeCanSetup {
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, CanHardwareSetup>, String> {
        self.0.lock().map_err(|_| "CAN setup unavailable".into())
    }
    fn get(&self) -> Result<SetupSnapshot, String> {
        let setup = self.lock()?;
        Ok(snapshot(&setup))
    }
    pub(crate) fn save(&self, expected: &str, row: SetupBinding) -> Result<SetupSnapshot, String> {
        let expected = revision(expected)?;
        let binding = row.into_binding()?;
        let mut setup = self.lock()?;
        setup
            .set(
                expected,
                binding,
                &[&Esp32GuardedSetupProvider, &C5ReceiveSetupProvider],
            )
            .map_err(|e| e.to_string())?;
        Ok(snapshot(&setup))
    }
    pub(super) fn export(&self, expected: &str) -> Result<SetupSnapshot, String> {
        let setup = self.lock()?;
        if revision(expected)? != setup.revision() {
            return Err("CAN setup changed; refresh before saving".into());
        }
        Ok(snapshot(&setup))
    }
    pub(super) fn replace(
        &self,
        expected: &str,
        rows: Vec<SetupBinding>,
    ) -> Result<SetupSnapshot, String> {
        let bindings = rows
            .into_iter()
            .map(SetupBinding::into_binding)
            .collect::<Result<Vec<_>, _>>()?;
        let mut setup = self.lock()?;
        setup
            .replace_all(
                revision(expected)?,
                bindings,
                &[&Esp32GuardedSetupProvider, &C5ReceiveSetupProvider],
            )
            .map_err(|e| e.to_string())?;
        Ok(snapshot(&setup))
    }
    fn remove(&self, expected: &str, network: &str) -> Result<SetupSnapshot, String> {
        if network.len() > 64 {
            return Err("invalid CAN setup network".into());
        }
        let mut setup = self.lock()?;
        setup
            .remove(revision(expected)?, network)
            .map_err(|e| e.to_string())?;
        Ok(snapshot(&setup))
    }
    pub(crate) fn resolve(
        &self,
        expected: &str,
        network: &str,
    ) -> Result<CanChannelBinding, String> {
        if network.len() > 64 {
            return Err("invalid CAN setup network".into());
        }
        // This method belongs to guarded-v2 Connect, not generic provider dispatch.
        // C5 setup being installed must never make this route open a wire3 endpoint.
        self.lock()?
            .resolve(revision(expected)?, network, &[&Esp32GuardedSetupProvider])
            .map_err(|e| e.to_string())
    }
}
#[tauri::command]
pub(crate) fn get_can_hardware_setup(
    state: tauri::State<'_, NativeCanSetup>,
) -> Result<SetupSnapshot, String> {
    state.get()
}
#[tauri::command]
pub(crate) fn save_can_hardware_binding(
    state: tauri::State<'_, NativeCanSetup>,
    expected_revision: String,
    binding: SetupBinding,
) -> Result<SetupSnapshot, String> {
    state.save(&expected_revision, binding)
}
#[tauri::command]
pub(crate) fn remove_can_hardware_binding(
    state: tauri::State<'_, NativeCanSetup>,
    expected_revision: String,
    network: String,
) -> Result<SetupSnapshot, String> {
    state.remove(&expected_revision, &network)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fd_configuration_retains_both_rates_and_refuses_legacy_resolution() {
        let state = NativeCanSetup::default();
        let row = serde_json::json!({"network":"C5 FD", "providerKey":"esp32-c5-wire3-rx",
            "endpoint":"fake-c5", "channel":0, "nominalBitrateBps":500000,"dataBitrateBps":2000000});
        let value = serde_json::to_value(
            state
                .save("0", serde_json::from_value(row.clone()).unwrap())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(value["bindings"][0]["dataBitrateBps"], 2000000);
        assert_eq!(value["bindings"][0]["nominalBitrateBps"], 500000);
        assert!(
            state.resolve("1", "C5 FD").is_err(),
            "guarded route must refuse C5 before any opener"
        );
        if std::env::var_os("CANSIM_PRINT_FD_SETUP_FIXTURE").is_some() {
            println!("FD_SETUP_FIXTURE={value}");
        } else {
            assert_eq!(
                value,
                serde_json::from_str::<serde_json::Value>(include_str!(
                    "../../tests/fixtures/can-hardware-setup-fd.json"
                ))
                .unwrap()
            );
        }
        for rate in [
            serde_json::Value::Null,
            serde_json::json!(0),
            serde_json::json!(1000000),
            serde_json::json!("2000000"),
        ] {
            let mut bad = row.clone();
            bad["dataBitrateBps"] = rate;
            let result = serde_json::from_value::<SetupBinding>(bad)
                .map_err(|e| e.to_string())
                .and_then(|r| state.save("1", r));
            assert!(result.is_err());
            assert_eq!(serde_json::to_value(state.get().unwrap()).unwrap(), value);
        }
        let mut missing = row.clone();
        missing.as_object_mut().unwrap().remove("dataBitrateBps");
        assert!(
            state
                .save("1", serde_json::from_value(missing).unwrap())
                .is_err()
        );
        let mut classic = row.clone();
        classic["providerKey"] = serde_json::json!("esp32-guarded-v2");
        assert!(
            state
                .save("1", serde_json::from_value(classic).unwrap())
                .is_err()
        );
        let mut unknown = row;
        unknown["transmit"] = true.into();
        assert!(serde_json::from_value::<SetupBinding>(unknown).is_err());
    }

    #[test]
    fn configuration_fixture_is_real_native_output_and_failed_changes_are_atomic() {
        let state = NativeCanSetup::default();
        let row = SetupBinding {
            network: "Bench CAN".into(),
            provider_key: ESP32_GUARDED_SETUP_PROVIDER.into(),
            endpoint: "fake-endpoint".into(),
            channel: 0,
            nominal_bitrate_bps: 500_000,
            data_bitrate_bps: None,
        };
        let value = serde_json::to_value(state.save("0", row.clone()).unwrap()).unwrap();
        if std::env::var_os("CANSIM_PRINT_SETUP_FIXTURE").is_some() {
            println!("SETUP_FIXTURE={value}");
        } else {
            assert_eq!(
                value,
                serde_json::from_str::<serde_json::Value>(include_str!(
                    "../../tests/fixtures/can-hardware-setup.json"
                ))
                .unwrap()
            );
        }
        for (rev, row) in [
            ("0", row.clone()),
            ("01", row.clone()),
            (
                "1",
                SetupBinding {
                    provider_key: "vector".into(),
                    ..row.clone()
                },
            ),
            (
                "1",
                SetupBinding {
                    channel: 1,
                    ..row.clone()
                },
            ),
            (
                "1",
                SetupBinding {
                    network: "Other CAN".into(),
                    ..row.clone()
                },
            ),
        ] {
            assert!(state.save(rev, row).is_err());
            assert_eq!(serde_json::to_value(state.get().unwrap()).unwrap(), value);
        }
        assert!(state.resolve("0", "Bench CAN").is_err());
        assert!(state.remove("0", "Bench CAN").is_err());
        assert!(state.remove("1", "missing").is_err());
        assert!(state.remove("1", "Bench CAN").unwrap().bindings.is_empty());
        assert!(state.resolve("2", "Bench CAN").is_err());
    }
}
