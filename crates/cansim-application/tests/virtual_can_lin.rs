use cansim_application::{MixedVirtualFact, virtual_can_lin_demo};
use cansim_core::{CanFrameForm, CanObservationProvenance, VirtualActorId};
use cansim_lin::LinFact;

#[test]
fn one_scheduler_orders_original_can_and_lin_facts_without_forwarding() {
    let report = virtual_can_lin_demo().unwrap();
    assert_eq!(report, virtual_can_lin_demo().unwrap());
    assert_eq!(
        (report.at_ns, report.target_ticks, report.position_ticks),
        (50_000_000, 600, 5)
    );
    assert_eq!(report.events.len(), 16);
    for (index, event) in report.events.iter().enumerate() {
        assert_eq!(event.event_order, index as u64 + 1);
    }
    let command = &report.events[0];
    assert_eq!(
        (
            command.at_ns,
            command.dispatch_order,
            command.network_id,
            command.source_participant
        ),
        (0, None, "can_demo", "controller")
    );
    let MixedVirtualFact::Can {
        sequence,
        observation,
    } = &command.fact
    else {
        panic!("expected original CAN fact")
    };
    assert_eq!(*sequence, 3);
    assert_eq!(observation.frame().identifier().raw(), 0x100);
    assert_eq!(observation.frame().payload(), Some(&[0x58, 0x02, 0x01][..]));
    for cycle in 0..5 {
        let rows = &report.events[1 + cycle * 3..4 + cycle * 3];
        let time = (cycle as u64 + 1) * 10_000_000;
        assert!(rows.iter().all(|row| row.at_ns == time));
        assert_eq!(rows[0].network_id, "can_demo");
        assert_eq!(rows[0].source_participant, "motor_ecu");
        let MixedVirtualFact::Can {
            sequence,
            observation,
        } = &rows[0].fact
        else {
            panic!("expected status")
        };
        assert_eq!(*sequence, 7 + cycle as u64 * 4);
        assert_eq!(
            observation.provenance(),
            CanObservationProvenance::VirtualActor(VirtualActorId::new(2))
        );
        assert_eq!(observation.frame().form(), CanFrameForm::ClassicData);
        assert_eq!(observation.frame().identifier().raw(), 0x101);
        assert_eq!(rows[1].network_id, "lin_demo");
        assert_eq!(rows[1].source_participant, "lin_controller");
        assert_eq!(rows[2].source_participant, "lin_responder");
        assert!(rows[0].dispatch_order < rows[1].dispatch_order);
        assert_eq!(rows[0].dispatch_order, Some(3 + cycle as u64 * 3));
        assert_eq!(rows[1].dispatch_order, Some(4 + cycle as u64 * 3));
        assert_eq!(rows[1].dispatch_order, rows[2].dispatch_order);
        let MixedVirtualFact::Lin { event: header } = &rows[1].fact else {
            panic!("expected header")
        };
        let MixedVirtualFact::Lin { event: response } = &rows[2].fact else {
            panic!("expected response")
        };
        assert_eq!(header.sequence, cycle as u64 * 2 + 1);
        assert_eq!(response.sequence, header.sequence + 1);
        assert!(
            matches!(header.fact, LinFact::Header {identifier,protected_id} if identifier.value()==0x10 && protected_id.byte()==0x50)
        );
        assert!(
            matches!(&response.fact, LinFact::Response {header_sequence,payload,checksum,..} if *header_sequence==header.sequence && payload==&[0x4a,0x55,0x93,0xe5] && *checksum==0x96)
        );
    }
}
