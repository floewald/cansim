//! Conservative native fallback until trusted resource resolution/shared owners.

use cansim_application::{
    ConnectionReservation, ConnectionReservationRegistry, ConnectionReservationTarget,
};

#[derive(Clone)]
pub struct GatewayLeases(ConnectionReservationRegistry);

pub struct GatewayLease {
    _reservation: ConnectionReservation,
}

impl Default for GatewayLeases {
    fn default() -> Self {
        Self(ConnectionReservationRegistry::new(1).expect("constant valid registry capacity"))
    }
}

impl GatewayLeases {
    /// New inward-owned workers reserve through the very same app registry;
    /// creating a separate registry here would bypass legacy H1/H2 exclusion.
    pub(crate) fn registry(&self) -> ConnectionReservationRegistry {
        self.0.clone()
    }
    pub fn claim(&self, owner: &'static str) -> Result<GatewayLease, String> {
        // Entered paths/USB serial metadata cannot prove distinct resources.
        // Keep the old exclusion until S2/S4 supply a trusted identity resolver.
        self.0
            .claim(ConnectionReservationTarget::ExclusiveFallback, owner)
            .map(|reservation| GatewayLease {
                _reservation: reservation,
            })
            .map_err(|error| error.to_string())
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
