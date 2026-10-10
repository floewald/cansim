//! App-instance single-gateway ownership, not device identity or OS locking.

use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct GatewayLeases(Arc<Mutex<Option<&'static str>>>);

pub struct GatewayLease {
    registry: GatewayLeases,
}

impl GatewayLeases {
    pub fn claim(&self, owner: &'static str) -> Result<GatewayLease, String> {
        let mut active = self
            .0
            .lock()
            .map_err(|_| "gateway ownership lock poisoned")?;
        if let Some(active) = *active {
            return Err(format!(
                "gateway is owned by {active}; Stop that session first"
            ));
        }
        *active = Some(owner);
        Ok(GatewayLease {
            registry: self.clone(),
        })
    }
}

impl Drop for GatewayLease {
    fn drop(&mut self) {
        // Poisoned ownership stays unavailable. Never pretend a failed cleanup
        // established safe release, or hold this mutex over serial I/O/join.
        if let Ok(mut active) = self.registry.0.lock() {
            *active = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gateway_readers_share_one_lease_even_for_different_port_aliases() {
        let leases = GatewayLeases::default();
        let clone = leases.clone();
        let h1 = leases.claim("H1 receive").unwrap();
        assert!(clone.claim("H2 guarded control").is_err());
        assert!(clone.claim("H1 recording").is_err());
        drop(h1);
        let h2 = clone.claim("H2 guarded control").unwrap();
        assert!(leases.claim("H1 receive").is_err());
        drop(h2);
        assert!(leases.claim("H1 recording").is_ok());
    }

    #[test]
    fn failed_open_releases_only_its_own_lease() {
        let leases = GatewayLeases::default();
        let open = || -> Result<(), String> {
            let _lease = leases.claim("failed opener")?;
            Err("synthetic OS refusal".to_owned())
        };
        assert_eq!(open().unwrap_err(), "synthetic OS refusal");
        let active = leases.claim("active gateway").unwrap();
        assert!(open().unwrap_err().contains("active gateway"));
        assert!(leases.claim("competing reader").is_err());
        drop(active);
        assert!(leases.claim("fresh gateway").is_ok());
    }
}
