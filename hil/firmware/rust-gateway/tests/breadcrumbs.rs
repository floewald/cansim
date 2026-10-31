use cansim_physical::gateway_restart_payload_v2::*;
use cansim_rust_gateway_experiment::breadcrumbs::*;

#[test]
fn failure_only_policy_keeps_failures_but_skips_routine_progress() {
    for phase in [ProgressPhase::Entered, ProgressPhase::Completed] {
        assert!(should_publish_progress(false, phase));
        assert!(!should_publish_progress(true, phase));
    }
    assert!(should_publish_progress(false, ProgressPhase::Failed));
    assert!(should_publish_progress(true, ProgressPhase::Failed));
}

#[test]
fn failure_only_journal_retains_boot_then_first_handled_failure() {
    let mut tracker = Tracker::new(7);
    let mut words = [0; JOURNAL_WORDS];
    let boot = tracker
        .advance(1, ProgressPhase::Entered, Some(1), 0, 0)
        .unwrap();
    initialize(&mut words, boot).unwrap();
    for phase in [ProgressPhase::Entered, ProgressPhase::Completed] {
        if should_publish_progress(true, phase) {
            let b = tracker.advance(10, phase, Some(2), 0, 0).unwrap();
            apply(
                &mut words,
                &update(((b.sequence - 1) % 2) as usize, b).unwrap(),
            );
        }
    }
    assert_eq!(recover(5, &words).previous, Some(boot));
    assert!(should_publish_progress(true, ProgressPhase::Failed));
    let failed = tracker
        .advance(80, ProgressPhase::Failed, Some(3), -1, 0)
        .unwrap();
    apply(
        &mut words,
        &update(((failed.sequence - 1) % 2) as usize, failed).unwrap(),
    );
    assert_eq!(recover(5, &words).previous, Some(failed));
    assert!(
        tracker
            .advance(80, ProgressPhase::Failed, Some(4), -2, 0)
            .is_none()
    );
    assert_eq!(recover(5, &words).previous, Some(failed));
}

fn entry(sequence: u32) -> Breadcrumb {
    Breadcrumb {
        boot: 7,
        sequence,
        stage: 40,
        phase: ProgressPhase::Entered,
        device_time_us: Some(123),
        error_code: 0,
        alerts: 0,
    }
}
#[test]
fn two_slot_retention_rejects_every_torn_replacement_and_cold_stale_revival() {
    let mut words = [0u32; JOURNAL_WORDS];
    initialize(&mut words, entry(1)).unwrap();
    apply(&mut words, &update(1, entry(2)).unwrap());
    assert_eq!(recover(5, &words).previous, Some(entry(2)));
    let replacement = update(0, entry(3)).unwrap();
    // Both slots already contain valid old data. Reset at each intermediate
    // store must yield only an old complete record, never a hybrid/new one.
    for cut in 0..replacement.len() {
        let mut torn = words;
        apply(&mut torn, &replacement[..cut]);
        assert_eq!(recover(5, &torn).previous, Some(entry(2)), "cut {cut}");
    }
    apply(&mut words, &replacement);
    assert_eq!(recover(5, &words).previous, Some(entry(3)));
    let mut next = entry(1);
    next.boot = 8;
    let boot = boot_update(next).unwrap();
    // A reset before the first invalidation store leaves an old record. The
    // current warm-reset reason cannot detect an intervening excluded boot.
    assert_eq!(recover(5, &words).previous, Some(entry(3)));
    for cut in 1..boot.len() {
        let mut interrupted = words;
        apply(&mut interrupted, &boot[..cut]);
        assert!(
            recover(5, &interrupted).previous.is_none(),
            "boot store {cut}"
        );
    }
    let mut complete = words;
    apply(&mut complete, &boot);
    assert_eq!(recover(5, &complete).previous, Some(next));
    for reset in [0, 1, 2, 9, 11, 13, 14, 255] {
        assert_eq!(
            recover(reset, &words).disposition,
            RetentionDisposition::Excluded
        );
        // First boot-entry store invalidates the whole journal before any
        // slot reuse; an interrupted cold boot cannot revive an older slot.
        invalidate(&mut words);
        assert!(recover(5, &words).previous.is_none());
        initialize(&mut words, entry(1)).unwrap();
    }
}
#[test]
fn checksum_tags_ambiguity_and_sequence_exhaustion_fail_closed() {
    let mut words = [0; JOURNAL_WORDS];
    initialize(&mut words, entry(1)).unwrap();
    for i in 0..JOURNAL_WORDS {
        let mut bad = words;
        bad[i] ^= 1;
        if i < 1 + SLOT_WORDS {
            assert!(recover(5, &bad).previous.is_none(), "word {i}");
        }
    }
    apply(&mut words, &update(1, entry(1)).unwrap());
    assert_eq!(
        recover(5, &words).disposition,
        RetentionDisposition::Invalid
    );
    assert!(update(0, entry(0)).is_err());
    let mut tracker = Tracker::new(7);
    let a = tracker
        .advance(10, ProgressPhase::Entered, Some(1), 0, 0)
        .unwrap();
    assert_eq!(a.sequence, 1);
    let failed = tracker
        .advance(20, ProgressPhase::Failed, None, -1102, 0x200)
        .unwrap();
    assert_eq!(failed.phase, ProgressPhase::Failed);
    assert!(
        tracker
            .advance(40, ProgressPhase::Completed, Some(3), 0, 0)
            .is_none()
    );
}

#[test]
fn uart_substage_retention_never_recovers_a_torn_record() {
    for stage in [11, 12] {
        let mut words = [0u32; JOURNAL_WORDS];
        initialize(&mut words, entry(1)).unwrap();
        let mut next = entry(2);
        next.stage = stage;
        let writes = update(1, next).unwrap();
        for cut in 0..writes.len() {
            let mut torn = words;
            apply(&mut torn, &writes[..cut]);
            assert_eq!(recover(7, &torn).previous, Some(entry(1)));
        }
        apply(&mut words, &writes);
        assert_eq!(recover(7, &words).previous, Some(next));
    }
}
