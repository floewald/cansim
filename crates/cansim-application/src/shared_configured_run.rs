//! Single configured measurement authority, independent of UI, JSON and storage.
use crate::{ConfiguredNodeMeasurement, ConfiguredNodeReport, ServoWorkbenchDefinition};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(1);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfiguredRunScope {
    pub instance: String,
    pub revision: u64,
}
pub enum ConfiguredRunOperation {
    Send(String),
    Advance(u64),
}
pub struct SharedConfiguredRun {
    scope: ConfiguredRunScope,
    next_run: u64,
    current: Option<(u64, ConfiguredNodeMeasurement)>,
}
impl Default for SharedConfiguredRun {
    fn default() -> Self {
        Self {
            scope: ConfiguredRunScope {
                instance: format!(
                    "configured-{}-{}-{}",
                    std::process::id(),
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .expect("host clock before epoch")
                        .as_nanos(),
                    NEXT_INSTANCE
                        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
                        .expect("configured instance space exhausted")
                ),
                revision: 0,
            },
            next_run: 1,
            current: None,
        }
    }
}
impl SharedConfiguredRun {
    pub fn scope(&self) -> ConfiguredRunScope {
        self.scope.clone()
    }
    pub fn current_run(&self) -> Option<u64> {
        self.current.as_ref().map(|(id, _)| *id)
    }
    fn check(&self, scope: ConfiguredRunScope) -> Result<(), String> {
        if self.scope != scope {
            return Err("stale configured measurement scope; inspect before acting".into());
        }
        Ok(())
    }
    fn advance_revision(&mut self) -> Result<(), String> {
        self.scope.revision = self
            .scope
            .revision
            .checked_add(1)
            .ok_or("configured revision exhausted")?;
        Ok(())
    }
    pub fn start(
        &mut self,
        scope: ConfiguredRunScope,
        definition: ServoWorkbenchDefinition,
    ) -> Result<u64, String> {
        self.check(scope)?;
        if self.current.is_some() {
            return Err("measurement already running".into());
        }
        let next = self
            .next_run
            .checked_add(1)
            .ok_or("configured run space exhausted")?;
        let measurement = ConfiguredNodeMeasurement::start(&definition)?;
        self.advance_revision()?;
        let run = self.next_run;
        self.next_run = next;
        self.current = Some((run, measurement));
        Ok(run)
    }
    pub fn report(&self, run: u64) -> Result<ConfiguredNodeReport, String> {
        self.current
            .as_ref()
            .filter(|(id, _)| *id == run)
            .map(|(_, m)| m.report())
            .ok_or_else(|| "stale measurement session".into())
    }
    pub fn operate(
        &mut self,
        scope: ConfiguredRunScope,
        run: u64,
        operation: ConfiguredRunOperation,
    ) -> Result<(), String> {
        self.check(scope)?;
        if self.current_run() != Some(run) {
            return Err("stale measurement session".into());
        }
        // A bounded operation may retain a partial prefix before failing. Consume
        // its revision on admission so a lost/error reply can never be retried.
        self.advance_revision()?;
        let (_, m) = self.current.as_mut().expect("run checked");
        match operation {
            ConfiguredRunOperation::Send(id) => m.send(&id),
            ConfiguredRunOperation::Advance(ms) => m.advance_ms(ms),
        }
    }
    pub fn stop(
        &mut self,
        scope: ConfiguredRunScope,
        run: u64,
    ) -> Result<ConfiguredNodeReport, String> {
        self.check(scope)?;
        if self.current_run() != Some(run) {
            return Err("stale measurement session".into());
        }
        self.advance_revision()?;
        let (_, mut m) = self.current.take().expect("run checked");
        m.stop();
        Ok(m.report())
    }
}
