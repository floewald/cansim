//! Passive latest-message projection of one complete in-memory virtual journal.
//!
//! Counts describe observed journal entries, not physical bus traffic or ECU
//! identity. The caller owns the source association and explicit virtual clock.
//! Bounded output does not imply bounded scan time or a live streaming index.

use std::error::Error;
use std::fmt;

use cansim_core::{
    CanEndpointId, CanFrameForm, CanFrameObserved, CanIdentifier, CanJournal, CanJournalPayload,
    JournalSequence, VirtualDuration, VirtualInstant,
};

/// Interaction/storage bound for this low-rate virtual projection.
pub const MAX_VIRTUAL_LATEST_MESSAGE_ROWS: usize = 128;

/// Message identity within the supplied journal, not a globally unique ECU key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualLatestMessageKey {
    endpoint: CanEndpointId,
    identifier: CanIdentifier,
    form: CanFrameForm,
}

impl VirtualLatestMessageKey {
    /// Returns the virtual bus endpoint.
    #[must_use]
    pub const fn endpoint(self) -> CanEndpointId {
        self.endpoint
    }

    /// Returns the identifier including its standard/extended format.
    #[must_use]
    pub const fn identifier(self) -> CanIdentifier {
        self.identifier
    }

    /// Returns Classic data, Classic remote or FD data form.
    #[must_use]
    pub const fn form(self) -> CanFrameForm {
        self.form
    }
}

/// Latest raw observation and exact count for one identity in this journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualLatestMessage {
    key: VirtualLatestMessageKey,
    observed_count: usize,
    latest_sequence: JournalSequence,
    observed_at: VirtualInstant,
    age: VirtualDuration,
    latest_observation: CanFrameObserved,
}

impl VirtualLatestMessage {
    /// Returns the grouping identity; payload and FD flags are not key fields.
    #[must_use]
    pub const fn key(&self) -> VirtualLatestMessageKey {
        self.key
    }

    /// Returns observed entries in the entire supplied journal, not a trace page.
    #[must_use]
    pub const fn observed_count(&self) -> usize {
        self.observed_count
    }

    /// Returns the latest observation's canonical source sequence.
    #[must_use]
    pub const fn latest_sequence(&self) -> JournalSequence {
        self.latest_sequence
    }

    /// Returns the latest observation's virtual timestamp.
    #[must_use]
    pub const fn observed_at(&self) -> VirtualInstant {
        self.observed_at
    }

    /// Returns virtual elapsed time to the reference, not live device freshness.
    #[must_use]
    pub const fn age(&self) -> VirtualDuration {
        self.age
    }

    /// Returns the complete latest raw observation, including sender provenance.
    #[must_use]
    pub const fn latest_observation(&self) -> &CanFrameObserved {
        &self.latest_observation
    }
}

/// Stateless snapshot; the owner must keep its supplied journal association.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualLatestMessageSnapshot {
    reference_at: VirtualInstant,
    journal_head: Option<JournalSequence>,
    rows: Vec<VirtualLatestMessage>,
    total_observations: usize,
    omitted_observations: usize,
}

impl VirtualLatestMessageSnapshot {
    /// Returns the explicit virtual clock used to calculate every row's age.
    #[must_use]
    pub const fn reference_at(&self) -> VirtualInstant {
        self.reference_at
    }

    /// Returns the source tail, including non-observation lifecycle facts.
    #[must_use]
    pub const fn journal_head(&self) -> Option<JournalSequence> {
        self.journal_head
    }

    /// Returns rows ordered by descending latest observation sequence.
    #[must_use]
    pub fn rows(&self) -> &[VirtualLatestMessage] {
        &self.rows
    }

    /// Returns all canonical frame observations in this complete journal.
    #[must_use]
    pub const fn total_observations(&self) -> usize {
        self.total_observations
    }

    /// Returns excluded observations, not the number of excluded identities.
    #[must_use]
    pub const fn omitted_observations(&self) -> usize {
        self.omitted_observations
    }
}

/// Rejections that avoid silently incomplete output or invented zero age.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualLatestMessageError {
    /// The requested output bound was empty or exceeded the allowed maximum.
    InvalidRowLimit {
        /// Requested rows.
        requested: usize,
        /// Largest allowed row limit.
        maximum: usize,
    },
    /// A source fact is later than the caller's proposed snapshot reference.
    ReferenceBeforeJournalFact {
        /// Proposed reference time.
        reference: VirtualInstant,
        /// Sequence of a fact that invalidates the reference.
        sequence: JournalSequence,
        /// That fact's virtual timestamp.
        at: VirtualInstant,
    },
}

impl fmt::Display for VirtualLatestMessageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRowLimit { requested, maximum } => write!(
                formatter,
                "virtual latest-message row limit must be within 1..={maximum}, not {requested}"
            ),
            Self::ReferenceBeforeJournalFact {
                reference,
                sequence,
                at,
            } => write!(
                formatter,
                "virtual reference {} ns precedes journal fact {} at {} ns",
                reference.as_nanos(),
                sequence.value(),
                at.as_nanos()
            ),
        }
    }
}

impl Error for VirtualLatestMessageError {}

/// Queries one complete virtual journal without mutation, paging or decoding.
///
/// Auxiliary storage is O(limit); scanning is O(entries × limit). All counts
/// belong only to this source. No physical loss, stale/offline classification,
/// recording retention or representative-load throughput guarantee is implied.
pub fn query_virtual_latest_messages(
    journal: &CanJournal,
    reference: VirtualInstant,
    limit: usize,
) -> Result<VirtualLatestMessageSnapshot, VirtualLatestMessageError> {
    if limit == 0 || limit > MAX_VIRTUAL_LATEST_MESSAGE_ROWS {
        return Err(VirtualLatestMessageError::InvalidRowLimit {
            requested: limit,
            maximum: MAX_VIRTUAL_LATEST_MESSAGE_ROWS,
        });
    }

    let mut rows: Vec<VirtualLatestMessage> = Vec::with_capacity(limit);
    let mut total_observations = 0;
    let mut omitted_observations = 0;
    for entry in journal.entries().iter().rev() {
        // Validate lifecycle facts too: a later rejected intent still means
        // this journal cannot describe a snapshot at the earlier reference.
        if entry.at() > reference {
            return Err(VirtualLatestMessageError::ReferenceBeforeJournalFact {
                reference,
                sequence: entry.sequence(),
                at: entry.at(),
            });
        }
        let CanJournalPayload::FrameObserved(observation) = entry.payload() else {
            continue;
        };
        total_observations += 1;
        let key = VirtualLatestMessageKey {
            endpoint: observation.endpoint(),
            identifier: observation.frame().identifier(),
            form: observation.frame().form(),
        };
        if let Some(row) = rows.iter_mut().find(|row| row.key == key) {
            row.observed_count += 1;
        } else if rows.len() < limit {
            // Reverse sequence order selects the newest identities first. We
            // keep scanning after filling the bound to count their old entries;
            // stopping here would misrepresent page-local counts as totals.
            rows.push(VirtualLatestMessage {
                key,
                observed_count: 1,
                latest_sequence: entry.sequence(),
                observed_at: entry.at(),
                age: reference
                    .checked_duration_since(entry.at())
                    .expect("every fact is validated against the reference above"),
                latest_observation: observation.clone(),
            });
        } else {
            omitted_observations += 1;
        }
    }

    Ok(VirtualLatestMessageSnapshot {
        reference_at: reference,
        journal_head: journal.entries().last().map(|entry| entry.sequence()),
        rows,
        total_observations,
        omitted_observations,
    })
}
