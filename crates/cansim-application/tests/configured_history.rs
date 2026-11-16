use cansim_application::{
    ConfiguredHistoryFilter, ConfiguredNodeObservation, query_configured_history,
};
fn rows() -> Vec<ConfiguredNodeObservation> {
    [
        (4, 0, "a", 0x100),
        (9, 10, "b", 0x100),
        (14, 10, "a", 0x101),
        (19, 20, "a", 0x100),
    ]
    .into_iter()
    .map(
        |(sequence, time_ns, source, can_id)| ConfiguredNodeObservation {
            sequence,
            time_ns,
            source: source.into(),
            can_id,
            data: vec![sequence as u8],
            fd: None,
        },
    )
    .collect()
}
#[test]
fn filters_before_paging_and_preserves_original_identity_at_inclusive_boundaries() {
    let rows = rows();
    let filter = ConfiguredHistoryFilter {
        source: Some("a".into()),
        can_id: Some(0x100),
        from_ns: Some(0),
        to_ns: Some(20),
    };
    let p = query_configured_history(&rows, &filter, 0, 1).unwrap();
    assert_eq!(p.rows, vec![rows[0].clone()]);
    assert_eq!(p.matched, 2);
    assert_eq!(p.next_offset, 1);
    assert!(p.has_more);
    let p = query_configured_history(&rows, &filter, p.next_offset, 1).unwrap();
    assert_eq!(p.rows, vec![rows[3].clone()]);
    assert!(!p.has_more);
    let p = query_configured_history(&rows, &filter, 2, 128).unwrap();
    assert!(p.rows.is_empty());
    assert!(query_configured_history(&rows, &filter, 3, 128).is_err());
    let exact = ConfiguredHistoryFilter {
        from_ns: Some(10),
        to_ns: Some(10),
        ..Default::default()
    };
    assert_eq!(
        query_configured_history(&rows, &exact, 0, 128)
            .unwrap()
            .rows,
        rows[1..3]
    );
    let absent = ConfiguredHistoryFilter {
        source: Some("unknown".into()),
        ..Default::default()
    };
    assert_eq!(
        query_configured_history(&rows, &absent, 0, 128)
            .unwrap()
            .matched,
        0
    );
    for bad in [
        ConfiguredHistoryFilter {
            from_ns: Some(11),
            to_ns: Some(10),
            ..Default::default()
        },
        ConfiguredHistoryFilter {
            can_id: Some(0x800),
            ..Default::default()
        },
        ConfiguredHistoryFilter {
            source: Some("".into()),
            ..Default::default()
        },
    ] {
        assert!(query_configured_history(&rows, &bad, 0, 128).is_err());
    }
    for limit in [0, 129] {
        assert!(query_configured_history(&rows, &filter, 0, limit).is_err());
    }
}
#[test]
fn u64_time_is_exact_and_retained_history_is_bounded() {
    let mut rows = rows();
    rows[0].time_ns = u64::MAX;
    let filter = ConfiguredHistoryFilter {
        from_ns: Some(u64::MAX),
        to_ns: Some(u64::MAX),
        ..Default::default()
    };
    assert_eq!(
        query_configured_history(&rows, &filter, 0, 1).unwrap().rows,
        rows[..1]
    );
    assert!(query_configured_history(&vec![rows[0].clone(); 1025], &filter, 0, 1).is_err());
}
