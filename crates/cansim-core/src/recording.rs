//! Recording-facing access to canonical journal facts.
//!
//! This module is deliberately only the T2.0 contract seam. It does not make
//! the in-memory journal durable, bounded, or suitable for long capture. A
//! later engine-owned recorder coordinator owns pre-admission, queue limits,
//! health facts, and durable writer lifecycle. The tap exists so that recorder
//! code consumes every typed canonical fact rather than a UI-shaped frame list.

use std::sync::Arc;

use crate::{CanJournal, CanJournalEntry};

/// An inward-owned port for a recording adapter to receive canonical facts.
///
/// Implementations belong in an outer adapter layer. The port deliberately
/// receives the complete typed journal entry, not only raw frame observations:
/// transmit intent, lifecycle, controller/loss facts added later, and raw
/// observations retain their distinct analysis meaning.
pub trait CanJournalFactSink {
    /// Adapter-specific failure returned while accepting one fact.
    type Error;

    /// Reports whether an attempted append was accepted, rejected, or cannot
    /// be known after a writer-side fault.
    fn append(&mut self, entry: &CanJournalEntry) -> CanJournalFactSinkAppend<Self::Error>;
}

/// The result of one recording-writer append attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanJournalFactSinkAppend<E> {
    /// The writer definitely accepted the fact.
    Accepted,
    /// The writer definitely did not accept the fact, so a later retry is safe.
    Rejected(E),
    /// The writer may have accepted the fact before reporting a fault.
    ///
    /// Retrying could create duplicate evidence, so the T2.0 tap becomes
    /// terminal until later recorder-health/finalization work handles it.
    Indeterminate(E),
}

/// Failure while pumping one recording tap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanJournalFactTapError<E> {
    /// The caller attempted to use the tap with another journal/session.
    SourceChanged,
    /// The sink definitely rejected the current fact; the tap remains retryable.
    Rejected(E),
    /// The sink may have accepted the current fact; the tap becomes terminal.
    Indeterminate(E),
    /// A prior append was indeterminate, so retrying would risk duplication.
    IndeterminatePreviousAppend,
}

/// Failure to start the virtual-only T2.0 tap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanJournalFactTapStartError {
    /// T2.0 permits recording only before the selected virtual journal has facts.
    JournalAlreadyContainsFacts,
}

/// A passive cursor over canonical session facts for one recording consumer.
///
/// The tap advances only after its sink accepts an entry. After a definite
/// rejection, the next call starts again at that entry; an indeterminate append
/// instead becomes terminal to avoid a duplicate. This cursor has no queue
/// limit or durable semantics; those are intentionally T2.1/T2.2 work.
#[derive(Debug)]
pub struct CanJournalFactTap {
    source_marker: Arc<()>,
    next_entry_index: usize,
    terminal_after_indeterminate_append: bool,
}

impl CanJournalFactTap {
    /// Starts only for an empty, newly selected virtual session journal.
    ///
    /// Binding to the journal identity prevents a cursor from silently skipping
    /// facts when reused with another session. Starting after facts exist would
    /// record unmarked prehistory, which is intentionally deferred beyond T2.0.
    pub fn for_new_virtual_session(
        journal: &CanJournal,
    ) -> Result<Self, CanJournalFactTapStartError> {
        if !journal.entries().is_empty() {
            return Err(CanJournalFactTapStartError::JournalAlreadyContainsFacts);
        }

        Ok(Self {
            source_marker: Arc::clone(journal.source_marker()),
            next_entry_index: 0,
            terminal_after_indeterminate_append: false,
        })
    }

    /// Offers all not-yet-accepted canonical facts to one sink in append order.
    ///
    /// Returns the number of entries accepted during this call. It neither
    /// changes the journal nor advances virtual time, receiver mailboxes, or
    /// fixture state.
    pub fn pump_into<S: CanJournalFactSink>(
        &mut self,
        journal: &CanJournal,
        sink: &mut S,
    ) -> Result<usize, CanJournalFactTapError<S::Error>> {
        if !Arc::ptr_eq(&self.source_marker, journal.source_marker()) {
            return Err(CanJournalFactTapError::SourceChanged);
        }
        if self.terminal_after_indeterminate_append {
            return Err(CanJournalFactTapError::IndeterminatePreviousAppend);
        }

        let entries = journal.entries();
        let mut accepted = 0;

        while let Some(entry) = entries.get(self.next_entry_index) {
            match sink.append(entry) {
                CanJournalFactSinkAppend::Accepted => {
                    self.next_entry_index += 1;
                    accepted += 1;
                }
                CanJournalFactSinkAppend::Rejected(error) => {
                    return Err(CanJournalFactTapError::Rejected(error));
                }
                CanJournalFactSinkAppend::Indeterminate(error) => {
                    self.terminal_after_indeterminate_append = true;
                    return Err(CanJournalFactTapError::Indeterminate(error));
                }
            }
        }

        Ok(accepted)
    }
}
