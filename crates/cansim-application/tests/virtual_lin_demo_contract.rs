use cansim_application::{LinFact, virtual_lin_demo};

#[test]
fn bundled_lin_demo_reports_distinct_timed_header_and_response_facts() {
    let report = virtual_lin_demo().unwrap();
    assert_eq!(report.profile, "lin-unconditional-enhanced-v1");
    assert_eq!(report.network_id, "lin_demo");
    assert_eq!(report.period_ms, 10);
    assert_eq!(report.at_ns, 50_000_000);
    assert_eq!(report.events.len(), 10);
    for (index, pair) in report.events.chunks_exact(2).enumerate() {
        let header = &pair[0];
        let response = &pair[1];
        assert_eq!(header.sequence, 2 * index as u64 + 1);
        assert_eq!(response.sequence, header.sequence + 1);
        assert_eq!(header.at.as_nanos(), (index as u64 + 1) * 10_000_000);
        assert_eq!(response.at, header.at);
        let LinFact::Header {
            identifier,
            protected_id,
        } = &header.fact
        else {
            panic!("expected header")
        };
        assert_eq!(identifier.value(), 0x10);
        assert_eq!(protected_id.byte(), 0x50);
        let LinFact::Response {
            header_sequence,
            payload,
            checksum,
            ..
        } = &response.fact
        else {
            panic!("expected response")
        };
        assert_eq!(*header_sequence, header.sequence);
        assert_eq!(payload, &[0x4a, 0x55, 0x93, 0xe5]);
        assert_eq!(*checksum, 0x96);
    }
    assert_eq!(
        virtual_lin_demo().unwrap(),
        report,
        "identical input produces the same original facts"
    );
}
