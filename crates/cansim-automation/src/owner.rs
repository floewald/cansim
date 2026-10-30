//! Host-selected ownership; client metadata never changes this boundary.
use cansim_application::{
    ArxmlSelectionInfo, ArxmlTraceProjection, ArxmlWatchProjection, BackgroundVirtualWorkspace,
    MotorWorkspaceDefinition, PreparedVirtualArxml, SharedVirtualWorkspace,
    VirtualAutomationOperation, VirtualAutomationSnapshot,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone)]
pub enum DesktopOwner {
    Synchronous(Arc<Mutex<SharedVirtualWorkspace>>),
    Background(Arc<Mutex<BackgroundVirtualWorkspace>>),
}
impl From<Arc<Mutex<SharedVirtualWorkspace>>> for DesktopOwner {
    fn from(value: Arc<Mutex<SharedVirtualWorkspace>>) -> Self {
        Self::Synchronous(value)
    }
}
impl From<Arc<Mutex<BackgroundVirtualWorkspace>>> for DesktopOwner {
    fn from(value: Arc<Mutex<BackgroundVirtualWorkspace>>) -> Self {
        Self::Background(value)
    }
}
pub(crate) enum Guard<'a> {
    Synchronous(&'a mut SharedVirtualWorkspace),
    Background(&'a mut BackgroundVirtualWorkspace),
}
impl DesktopOwner {
    pub(crate) fn recording_jobs(&self) -> bool {
        matches!(self, Self::Background(_))
    }
    pub(crate) fn access<R>(
        &self,
        lease: &AtomicBool,
        operation: impl FnOnce(&mut Guard<'_>) -> Result<R, String>,
    ) -> Result<R, String> {
        match self {
            Self::Synchronous(owner) => {
                let mut owner = owner.lock().map_err(|_| "shared virtual owner poisoned")?;
                live(lease)?;
                operation(&mut Guard::Synchronous(&mut owner))
            }
            Self::Background(owner) => {
                let mut owner = owner.lock().map_err(|_| "shared virtual owner poisoned")?;
                live(lease)?;
                operation(&mut Guard::Background(&mut owner))
            }
        }
    }
    pub(crate) fn revoke(&self, lease: &AtomicBool) -> Result<(), String> {
        // No storage/join under the request mutex. Already admitted jobs may
        // finish after revocation, but no new admission can cross this barrier.
        let result = match self {
            Self::Synchronous(owner) => owner
                .lock()
                .map(|_guard| lease.store(false, Ordering::Release))
                .map_err(|_| "shared virtual owner poisoned"),
            Self::Background(owner) => owner
                .lock()
                .map(|_guard| lease.store(false, Ordering::Release))
                .map_err(|_| "shared virtual owner poisoned"),
        };
        if result.is_err() {
            lease.store(false, Ordering::Release);
        }
        result.map_err(str::to_owned)
    }
}
fn live(lease: &AtomicBool) -> Result<(), String> {
    if lease.load(Ordering::Acquire) {
        Ok(())
    } else {
        Err("desktop AI access is disabled".into())
    }
}
impl Guard<'_> {
    pub(crate) fn arxml_selection(&mut self) -> Result<ArxmlSelectionInfo, String> {
        match self {
            Self::Synchronous(owner) => Ok(owner.arxml_selection()),
            Self::Background(owner) => owner.arxml_selection(),
        }
    }
    pub(crate) fn install_arxml(
        &mut self,
        token: u64,
        revision: u64,
        selection_revision: u64,
        definition: PreparedVirtualArxml,
    ) -> Result<ArxmlSelectionInfo, String> {
        match self {
            Self::Synchronous(owner) => {
                owner.install_arxml(token, revision, selection_revision, definition)
            }
            Self::Background(owner) => {
                owner.install_arxml(token, revision, selection_revision, definition)
            }
        }
    }
    pub(crate) fn clear_arxml(
        &mut self,
        token: u64,
        revision: u64,
        selection_revision: u64,
    ) -> Result<ArxmlSelectionInfo, String> {
        match self {
            Self::Synchronous(owner) => owner.clear_arxml(token, revision, selection_revision),
            Self::Background(owner) => owner.clear_arxml(token, revision, selection_revision),
        }
    }
    pub(crate) fn project_arxml(&mut self) -> Result<ArxmlTraceProjection, String> {
        match self {
            Self::Synchronous(owner) => owner.project_arxml(),
            Self::Background(owner) => owner.project_arxml(),
        }
    }
    pub(crate) fn watch_arxml(
        &mut self,
        instance_id: &str,
        token: u64,
        revision: u64,
        selection_revision: u64,
    ) -> Result<ArxmlWatchProjection, String> {
        match self {
            Self::Synchronous(owner) => {
                owner.watch_arxml(instance_id, token, revision, selection_revision)
            }
            Self::Background(owner) => {
                owner.watch_arxml(instance_id, token, revision, selection_revision)
            }
        }
    }
    pub(crate) fn instance_id(&self) -> &str {
        match self {
            Self::Synchronous(owner) => owner.instance_id(),
            Self::Background(owner) => owner.instance_id(),
        }
    }
    pub(crate) fn revision(&mut self) -> u64 {
        match self {
            Self::Synchronous(owner) => owner.revision(),
            Self::Background(owner) => owner.revision(),
        }
    }
    pub(crate) fn current(&mut self) -> Result<VirtualAutomationSnapshot, String> {
        match self {
            Self::Synchronous(owner) => owner.current(),
            Self::Background(owner) => owner.current(),
        }
    }
    pub(crate) fn open(
        &mut self,
        definition: MotorWorkspaceDefinition,
        revision: Option<u64>,
    ) -> Result<VirtualAutomationSnapshot, String> {
        match self {
            Self::Synchronous(owner) => owner.open(definition, revision),
            Self::Background(owner) => owner.open(definition, revision),
        }
    }
    pub(crate) fn control(
        &mut self,
        token: u64,
        revision: Option<u64>,
        operation: VirtualAutomationOperation,
    ) -> Result<VirtualAutomationSnapshot, String> {
        match self {
            Self::Synchronous(owner) => owner.control(token, revision, operation),
            Self::Background(owner) => owner.control(token, revision, operation),
        }
    }
    pub(crate) fn runtime(&mut self) -> Result<&mut BackgroundVirtualWorkspace, String> {
        match self {
            Self::Background(owner) => Ok(owner),
            Self::Synchronous(_) => Err("recording jobs are unavailable for this owner".into()),
        }
    }
}
