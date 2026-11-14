//! Monotonic freshness for explicitly admitted observations, independent of CAN routing.

/// A timeout in one caller-supplied clock domain. Call observe before evaluate
/// when the scenario permits a replacement exactly at the previous deadline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreshnessMonitor {
    timeout_ns: u64,
    last_call_ns: u64,
    deadline_ns: Option<u64>,
}

impl FreshnessMonitor {
    pub fn new(timeout_ns: u64) -> Result<Self, &'static str> {
        if timeout_ns == 0 {
            return Err("freshness timeout must be positive");
        }
        Ok(Self {
            timeout_ns,
            last_call_ns: 0,
            deadline_ns: None,
        })
    }

    /// Admit an observation only after the caller has validated its identity.
    /// Refusal leaves the previous state intact, including on deadline overflow.
    pub fn observe(&mut self, at_ns: u64) -> Result<(), &'static str> {
        if at_ns < self.last_call_ns {
            return Err("freshness time moved backwards");
        }
        let deadline = at_ns
            .checked_add(self.timeout_ns)
            .ok_or("freshness deadline overflow")?;
        self.last_call_ns = at_ns;
        self.deadline_ns = Some(deadline);
        Ok(())
    }

    /// None means no observation, not zero data or a healthy source.
    pub fn evaluate(&mut self, at_ns: u64) -> Result<Option<bool>, &'static str> {
        if at_ns < self.last_call_ns {
            return Err("freshness time moved backwards");
        }
        self.last_call_ns = at_ns;
        Ok(self.deadline_ns.map(|deadline| at_ns < deadline))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_deadline_refresh_and_missing_observation_are_explicit() {
        let mut state = FreshnessMonitor::new(300).unwrap();
        assert_eq!(state.evaluate(0), Ok(None));
        state.observe(200).unwrap();
        assert_eq!(state.evaluate(499), Ok(Some(true)));
        let mut no_refresh = state.clone();
        assert_eq!(no_refresh.evaluate(500), Ok(Some(false)));
        state.observe(500).unwrap();
        assert_eq!(state.evaluate(500), Ok(Some(true)));
        assert_eq!(state.evaluate(800), Ok(Some(false)));
    }
    #[test]
    fn invalid_time_and_overflow_are_atomic() {
        assert!(FreshnessMonitor::new(0).is_err());
        let mut state = FreshnessMonitor::new(300).unwrap();
        state.observe(200).unwrap();
        let saved = state.clone();
        assert!(state.observe(199).is_err());
        assert!(state.evaluate(199).is_err());
        assert!(state.observe(u64::MAX).is_err());
        assert_eq!(state, saved);
    }
}
