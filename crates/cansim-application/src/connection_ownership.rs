//! Connection coordination only; typed protocol ports and authority stay separate.

use std::{
    collections::BTreeMap,
    error::Error,
    fmt,
    sync::{Arc, Mutex},
};

/// Metadata budget, not a supported high-rate device count.
pub const MAX_CONNECTION_RESERVATIONS: usize = 64;
/// Limit resolver-provided identity metadata retained by each active owner.
pub const MAX_CONNECTION_RESOURCE_KEY_BYTES: usize = 256;
const MAX_OWNER_LABEL_BYTES: usize = 128;

/// Host-resolved identity of an underlying resource, not an entered port,
/// channel, USB descriptor or authority token. Constructors validate metadata
/// only; the host must establish alias equivalence before choosing this key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConnectionResourceKey(String);

impl ConnectionResourceKey {
    /// Do not normalize here: protocol/OS adapters own identity resolution.
    pub fn new(value: impl Into<String>) -> Result<Self, ConnectionReservationError> {
        let value = value.into();
        if !valid_label(&value, MAX_CONNECTION_RESOURCE_KEY_BYTES) {
            return Err(ConnectionReservationError::InvalidResourceKey);
        }
        Ok(Self(value))
    }
}

/// Reservation scope is operational metadata, not a protocol-neutral port.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConnectionReservationTarget {
    /// Use only after the host resolves aliases to the same underlying key.
    Resolved(ConnectionResourceKey),
    /// Unknown alias equivalence must exclude all other app-owned connections.
    ExclusiveFallback,
}

/// Clone shares one app-instance registry. Separate registries do not establish
/// OS-wide exclusion; all competing native entrypoints must share this instance.
#[derive(Debug, Clone)]
pub struct ConnectionReservationRegistry(Arc<Mutex<RegistryState>>);

#[derive(Debug)]
struct RegistryState {
    capacity: usize,
    active: BTreeMap<ConnectionReservationTarget, &'static str>,
}

/// Non-cloneable ownership guard. The outer owner must close its transport
/// before dropping this lease; a reservation alone neither opens nor closes I/O.
#[derive(Debug)]
pub struct ConnectionReservation {
    registry: ConnectionReservationRegistry,
    target: ConnectionReservationTarget,
}

impl ConnectionReservationRegistry {
    /// Bounds aggregate active reservation metadata before any connection opens.
    pub fn new(capacity: usize) -> Result<Self, ConnectionReservationError> {
        if !(1..=MAX_CONNECTION_RESERVATIONS).contains(&capacity) {
            return Err(ConnectionReservationError::InvalidCapacity);
        }
        Ok(Self(Arc::new(Mutex::new(RegistryState {
            capacity,
            active: BTreeMap::new(),
        }))))
    }

    /// Atomic claim; no callbacks, transport I/O or joins run under this lock.
    pub fn claim(
        &self,
        target: ConnectionReservationTarget,
        owner: &'static str,
    ) -> Result<ConnectionReservation, ConnectionReservationError> {
        if !valid_label(owner, MAX_OWNER_LABEL_BYTES) {
            return Err(ConnectionReservationError::InvalidOwner);
        }
        let mut state = self
            .0
            .lock()
            .map_err(|_| ConnectionReservationError::Unavailable)?;
        let conflict = match &target {
            ConnectionReservationTarget::ExclusiveFallback => state.active.values().next(),
            ConnectionReservationTarget::Resolved(_) => state
                .active
                .get(&ConnectionReservationTarget::ExclusiveFallback)
                .or_else(|| state.active.get(&target)),
        };
        if let Some(owner) = conflict {
            return Err(ConnectionReservationError::Conflict { owner });
        }
        if state.active.len() >= state.capacity {
            return Err(ConnectionReservationError::CapacityReached);
        }
        state.active.insert(target.clone(), owner);
        Ok(ConnectionReservation {
            registry: self.clone(),
            target,
        })
    }
}

impl Drop for ConnectionReservation {
    fn drop(&mut self) {
        // Only this target can be removed. The guard cannot be cloned and no
        // external release API exists, so an old guard cannot free a successor.
        // Poison stays unavailable rather than claiming cleanup was safe.
        if let Ok(mut state) = self.registry.0.lock() {
            state.active.remove(&self.target);
        }
    }
}

fn valid_label(value: &str, max_bytes: usize) -> bool {
    !value.is_empty()
        && value.len() <= max_bytes
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

/// Refusals do not mutate existing connection ownership or grant TX permission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionReservationError {
    InvalidCapacity,
    InvalidResourceKey,
    InvalidOwner,
    Conflict { owner: &'static str },
    CapacityReached,
    Unavailable,
}

impl fmt::Display for ConnectionReservationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCapacity => write!(
                f,
                "connection capacity must be 1..={MAX_CONNECTION_RESERVATIONS}"
            ),
            Self::InvalidResourceKey => write!(f, "invalid resolved connection resource key"),
            Self::InvalidOwner => write!(f, "invalid connection owner label"),
            Self::Conflict { owner } => {
                write!(f, "connection is owned by {owner}; Stop that session first")
            }
            Self::CapacityReached => write!(f, "connection reservation capacity reached"),
            Self::Unavailable => write!(f, "connection ownership lock poisoned"),
        }
    }
}

impl Error for ConnectionReservationError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_metadata_byte_limit_is_exact() {
        assert!(valid_label(&"é".repeat(64), MAX_OWNER_LABEL_BYTES));
        assert!(!valid_label(&"é".repeat(65), MAX_OWNER_LABEL_BYTES));
    }

    #[test]
    fn poisoned_registry_fails_closed_even_after_lease_drop() {
        let registry = ConnectionReservationRegistry::new(2).unwrap();
        let lease = registry
            .claim(ConnectionReservationTarget::ExclusiveFallback, "active")
            .unwrap();
        let clone = registry.clone();
        assert!(
            std::thread::spawn(move || {
                let _lock = clone.0.lock().unwrap();
                panic!("synthetic poison");
            })
            .join()
            .is_err()
        );
        drop(lease);
        assert_eq!(
            registry
                .claim(ConnectionReservationTarget::ExclusiveFallback, "next")
                .unwrap_err(),
            ConnectionReservationError::Unavailable
        );
    }
}
