use cansim_core::{
    CanEndpointId, CanFrame, CanIdentifier, CanJournalEntry, CanJournalFactSink,
    CanJournalFactSinkAppend, CanJournalFactTap, CanJournalFactTapError,
    CanJournalFactTapStartError, VirtualActorId, VirtualCanSession,
};

const ENDPOINT: CanEndpointId = CanEndpointId::new(91);
const SENDER: VirtualActorId = VirtualActorId::new(92);
const RECEIVER: VirtualActorId = VirtualActorId::new(93);

#[test]
fn recording_tap_receives_every_typed_fact_once_in_canonical_order() {
    let mut session = ready_session();
    let mut tap = CanJournalFactTap::for_new_virtual_session(session.journal()).unwrap();
    session
        .transmit(ENDPOINT, SENDER, classic_frame())
        .expect("the virtual transmission must succeed");
    let journal_before = session.journal().entries().to_vec();
    let time_before = session.now();
    let mailbox_before = session
        .received_by(ENDPOINT, RECEIVER)
        .expect("the receiver must exist")
        .to_vec();

    let mut sink = CollectingSink::default();

    assert_eq!(tap.pump_into(session.journal(), &mut sink).unwrap(), 4);
    assert_eq!(sink.entries, journal_before);
    assert_eq!(tap.pump_into(session.journal(), &mut sink).unwrap(), 0);
    assert_eq!(session.now(), time_before);
    assert_eq!(session.journal().entries(), journal_before.as_slice());
    assert_eq!(
        session
            .received_by(ENDPOINT, RECEIVER)
            .expect("the receiver must exist"),
        mailbox_before.as_slice()
    );
}

#[test]
fn recording_tap_does_not_advance_past_a_failed_writer_append() {
    let mut session = ready_session();
    let mut tap = CanJournalFactTap::for_new_virtual_session(session.journal()).unwrap();
    session
        .transmit(ENDPOINT, SENDER, classic_frame())
        .expect("the virtual transmission must succeed");
    let expected = session.journal().entries().to_vec();
    let mut sink = CollectingSink {
        fail_once_on_call: Some(2),
        ..CollectingSink::default()
    };

    assert_eq!(
        tap.pump_into(session.journal(), &mut sink),
        Err(CanJournalFactTapError::Rejected(
            TestSinkError::InjectedFailure
        ))
    );
    assert_eq!(sink.entries, expected[..1]);

    assert_eq!(tap.pump_into(session.journal(), &mut sink).unwrap(), 3);
    assert_eq!(sink.entries, expected);
}

#[test]
fn recording_tap_rejects_a_different_journal_and_mid_session_start() {
    let first_session = ready_session();
    let second_session = ready_session();
    let mut tap = CanJournalFactTap::for_new_virtual_session(first_session.journal()).unwrap();
    let mut sink = CollectingSink::default();

    assert_eq!(
        tap.pump_into(second_session.journal(), &mut sink),
        Err(CanJournalFactTapError::<TestSinkError>::SourceChanged)
    );

    let mut already_running = ready_session();
    already_running
        .transmit(ENDPOINT, SENDER, classic_frame())
        .expect("the virtual transmission must succeed");
    assert!(matches!(
        CanJournalFactTap::for_new_virtual_session(already_running.journal()),
        Err(CanJournalFactTapStartError::JournalAlreadyContainsFacts)
    ));
}

#[test]
fn recording_tap_stops_after_a_writer_reports_an_indeterminate_append() {
    let mut session = ready_session();
    let mut tap = CanJournalFactTap::for_new_virtual_session(session.journal()).unwrap();
    session
        .transmit(ENDPOINT, SENDER, classic_frame())
        .expect("the virtual transmission must succeed");
    let mut sink = CollectingSink {
        indeterminate_once_on_call: Some(1),
        ..CollectingSink::default()
    };

    assert_eq!(
        tap.pump_into(session.journal(), &mut sink),
        Err(CanJournalFactTapError::Indeterminate(
            TestSinkError::InjectedFailure
        ))
    );
    assert_eq!(sink.entries.len(), 1);
    assert_eq!(
        tap.pump_into(session.journal(), &mut sink),
        Err(CanJournalFactTapError::<TestSinkError>::IndeterminatePreviousAppend)
    );
    assert_eq!(sink.entries.len(), 1);
}

fn ready_session() -> VirtualCanSession {
    let mut session = VirtualCanSession::new();
    session.add_bus(ENDPOINT).unwrap();
    session.register_receiver(ENDPOINT, RECEIVER).unwrap();
    session
}

fn classic_frame() -> CanFrame {
    CanFrame::classic_data(CanIdentifier::standard(0x512).unwrap(), &[0xCA, 0xFE]).unwrap()
}

#[derive(Default)]
struct CollectingSink {
    entries: Vec<CanJournalEntry>,
    calls: usize,
    fail_once_on_call: Option<usize>,
    indeterminate_once_on_call: Option<usize>,
}

impl CanJournalFactSink for CollectingSink {
    type Error = TestSinkError;

    fn append(&mut self, entry: &CanJournalEntry) -> CanJournalFactSinkAppend<Self::Error> {
        self.calls += 1;
        if self.fail_once_on_call == Some(self.calls) {
            self.fail_once_on_call = None;
            return CanJournalFactSinkAppend::Rejected(TestSinkError::InjectedFailure);
        }
        self.entries.push(entry.clone());
        if self.indeterminate_once_on_call == Some(self.calls) {
            self.indeterminate_once_on_call = None;
            return CanJournalFactSinkAppend::Indeterminate(TestSinkError::InjectedFailure);
        }
        CanJournalFactSinkAppend::Accepted
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TestSinkError {
    InjectedFailure,
}
