//! One finite, isolated logical LIN example, independent of every CAN owner.
use cansim_core::VirtualInstant;
use cansim_lin::{LinEvent, LinSession};

/// Original typed LIN facts and the profile that gives them meaning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualLinReport {
    pub profile: &'static str,
    pub network_id: &'static str,
    pub period_ms: u64,
    pub at_ns: u64,
    pub events: Vec<LinEvent>,
}

/// Run the bundled five-slot schedule without accessing devices or an owner.
pub fn virtual_lin_demo() -> Result<VirtualLinReport, String> {
    let mut session = LinSession::bundled_demo();
    session
        .advance_to(VirtualInstant::from_nanos(50_000_000))
        .map_err(|error| error.to_string())?;
    Ok(VirtualLinReport {
        profile: "lin-unconditional-enhanced-v1",
        network_id: "lin_demo",
        period_ms: 10,
        at_ns: session.now().as_nanos(),
        events: session.events().to_vec(),
    })
}
