//! Local ticket text is evidence input, never executable scenario or authority.
use sha2::{Digest, Sha256};

pub const MAX_TICKET_BYTES: usize = 32768;
pub fn ticket_source_digest(source: &str) -> String {
    format!("{:x}", Sha256::digest(source.as_bytes()))
}
pub fn valid_ticket_key(key: &str) -> bool {
    let Some((project, number)) = key.split_once('-') else {
        return false;
    };
    key.len() <= 64
        && !project.is_empty()
        && project
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_uppercase())
        && project
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        && !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
}
pub fn valid_ticket_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 32 && id.bytes().all(|b| b.is_ascii_digit())
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketSnapshot {
    pub site_id: String,
    pub issue_id: String,
    pub key: String,
    pub updated: String,
    pub summary: String,
    pub description_json: String,
    pub acceptance_field: Option<String>,
    pub acceptance_json: Option<String>,
    pub original_json: String,
    pub source_digest: String,
}
impl TicketSnapshot {
    pub fn validate(&self) -> Result<(), TicketError> {
        if self.site_id.is_empty()
            || self.site_id.len() > 128
            || self.site_id.chars().any(char::is_control)
            || !valid_ticket_key(&self.key)
            || !valid_ticket_id(&self.issue_id)
            || self.updated.is_empty()
            || self.updated.len() > 64
            || self.summary.is_empty()
            || self.summary.len() > 512
            || self.original_json.len() > MAX_TICKET_BYTES
            || self.description_json.len() > MAX_TICKET_BYTES
            || self
                .acceptance_json
                .as_ref()
                .is_some_and(|s| s.len() > MAX_TICKET_BYTES)
            || self.source_digest != ticket_source_digest(&self.original_json)
        {
            return Err(TicketError::Invalid("invalid or oversized ticket snapshot"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TicketError {
    Invalid(&'static str),
    Denied,
    NotFound,
    RateLimited { retry_after_seconds: Option<u64> },
    Transport,
    RemoteStatus(u16),
    Changed,
    ApprovalRequired,
    AlreadyAttempted,
    UncertainWrite,
}
impl std::fmt::Display for TicketError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for TicketError {}
/// A future host binds one trusted site and credential context. The adapter
/// must not derive destinations or access rights from imported ticket text.
pub trait TicketRemote {
    fn site_id(&self) -> &str;
    fn fetch(
        &mut self,
        key: &str,
        acceptance_field: Option<&str>,
    ) -> Result<TicketSnapshot, TicketError>;
    fn publish(&mut self, issue_id: &str, text: &str) -> Result<String, TicketError>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublicationState {
    Prepared,
    Blocked,
    Published { comment_id: String },
    Rejected,
    Uncertain,
}
/// This owns one submission attempt and cannot be duplicated. Copy the inert
/// snapshot/text for review, never the terminal-state/authority owner.
/// ```compile_fail
/// use cansim_application::TicketPublication;
/// fn duplicate(draft: TicketPublication) {
///     let _second_attempt = draft.clone();
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct TicketPublication {
    snapshot: TicketSnapshot,
    text: String,
    state: PublicationState,
    error: Option<TicketError>,
}
impl TicketPublication {
    pub fn prepare(snapshot: TicketSnapshot, text: &str) -> Result<Self, TicketError> {
        snapshot.validate()?;
        if text.trim().is_empty()
            || text.len() > 4096
            || text
                .chars()
                .any(|c| c.is_control() && c != '\n' && c != '\t')
        {
            return Err(TicketError::Invalid(
                "result text requires 1–4096 bytes without control characters",
            ));
        }
        Ok(Self {
            snapshot,
            text: text.into(),
            state: PublicationState::Prepared,
            error: None,
        })
    }
    pub fn snapshot(&self) -> &TicketSnapshot {
        &self.snapshot
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn state(&self) -> &PublicationState {
        &self.state
    }
    pub fn error(&self) -> Option<&TicketError> {
        self.error.as_ref()
    }
    pub fn submit(
        &mut self,
        remote: &mut dyn TicketRemote,
        approved: bool,
    ) -> Result<PublicationState, TicketError> {
        if self.state != PublicationState::Prepared {
            return Err(TicketError::AlreadyAttempted);
        }
        if !approved {
            return Err(TicketError::ApprovalRequired);
        }
        // Consume this in-memory attempt before any I/O. Even a failed re-read
        // requires deliberate re-preparation, never a silent retry of a POST.
        self.state = PublicationState::Blocked;
        if remote.site_id() != self.snapshot.site_id {
            self.error = Some(TicketError::Changed);
            return Ok(self.state.clone());
        }
        let current = match remote.fetch(
            &self.snapshot.key,
            self.snapshot.acceptance_field.as_deref(),
        ) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                self.error = Some(error.clone());
                return Err(error);
            }
        };
        // This is a conservative freshness check, not an atomic server-side
        // revision lock. Jira can still change between this GET and the POST.
        if current != self.snapshot {
            self.error = Some(TicketError::Changed);
            return Ok(self.state.clone());
        }
        match remote.publish(&self.snapshot.issue_id, &self.text) {
            Ok(id) if valid_ticket_id(&id) => {
                self.state = PublicationState::Published { comment_id: id }
            }
            Ok(_) | Err(TicketError::UncertainWrite) => {
                self.state = PublicationState::Uncertain;
                self.error = Some(TicketError::UncertainWrite);
            }
            Err(
                error @ (TicketError::Denied
                | TicketError::NotFound
                | TicketError::RateLimited { .. }
                | TicketError::RemoteStatus(400..=499)),
            ) => {
                self.state = PublicationState::Rejected;
                self.error = Some(error);
            }
            Err(_) => {
                self.state = PublicationState::Uncertain;
                self.error = Some(TicketError::UncertainWrite);
            }
        }
        Ok(self.state.clone())
    }
}
