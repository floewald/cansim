//! Synthetic actual-C platform/UART/GPIO output, not a historical HIL trigger.
use cansim_application::*;
use cansim_physical::gateway_packet_v2::{GatewayPacketV2Codec, GatewayPacketV2Type};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, VecDeque},
    rc::Rc,
};

fn fixture() -> BTreeMap<String, Vec<u8>> {
    include_str!("../../../hil/fixtures/gateway-fault-signatures-v2.hex")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let (key, hex) = line.split_once(' ').unwrap();
            let bytes = if hex == "-" {
                vec![]
            } else {
                hex.as_bytes()
                    .chunks_exact(2)
                    .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
                    .collect()
            };
            (key.to_owned(), bytes)
        })
        .collect()
}
struct Port {
    request: Vec<u8>,
    reply: Vec<u8>,
    incoming: VecDeque<u8>,
    writes: Rc<RefCell<Vec<Vec<u8>>>>,
    closed: Rc<Cell<bool>>,
    width: usize,
}
impl RxSessionV2Port for Port {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        if self.writes.borrow().is_empty() {
            assert_eq!(bytes, self.request, "host must send the actual C input");
            self.incoming.extend(self.reply.iter().copied());
        }
        self.writes.borrow_mut().push(bytes.to_vec());
        Ok(())
    }
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, String> {
        let count = self.width.min(buffer.len()).min(self.incoming.len());
        for byte in &mut buffer[..count] {
            *byte = self.incoming.pop_front().unwrap();
        }
        Ok(count)
    }
}
impl Drop for Port {
    fn drop(&mut self) {
        self.closed.set(true);
    }
}

#[test]
fn actual_platform_fault_signatures_remain_distinct_at_the_host_owner() {
    let vectors = fixture();
    assert_eq!(vectors["healthy"], vectors["observer_error"]);
    assert!(vectors["execution_interrupted"].is_empty());
    for case in [
        "healthy",
        "observer_error",
        "source_failed",
        "execution_interrupted",
    ] {
        for width in [1, 7, 256] {
            let registry = ConnectionReservationRegistry::new(1).unwrap();
            let clock = Rc::new(Cell::new(0));
            let now = clock.clone();
            let writes = Rc::new(RefCell::new(vec![]));
            let closed = Rc::new(Cell::new(false));
            let port = Port {
                request: vectors["discover_request"].clone(),
                reply: vectors[case].clone(),
                incoming: VecDeque::new(),
                writes: writes.clone(),
                closed: closed.clone(),
                width,
            };
            let mut owner = RxSessionV2Owner::open(
                &registry,
                [0x11; 16],
                500000,
                RxSessionV2Limits::default(),
                || Ok(port),
                move || now.get(),
            )
            .unwrap();
            // Fragmentation has no wall-clock deadline cost in this deterministic model.
            for _ in 0..128 {
                owner.poll();
            }
            match case {
                "healthy" | "observer_error" => {
                    assert_eq!(owner.state(), RxSessionV2State::AwaitingReady);
                    assert!(owner.first_fault().is_none());
                    assert_eq!(writes.borrow().len(), 2);
                    assert_eq!(
                        GatewayPacketV2Codec::decode_framed(&writes.borrow()[1])
                            .unwrap()
                            .packet_type(),
                        GatewayPacketV2Type::Start
                    );
                }
                "source_failed" => {
                    assert_eq!(owner.state(), RxSessionV2State::Failed);
                    assert!(
                        owner
                            .first_fault()
                            .unwrap()
                            .contains("gateway reports Failed")
                    );
                    assert_eq!(writes.borrow().len(), 1, "Failed is not a reason to Start");
                    assert!(owner.records().iter().any(|record| matches!(record,
                        RxSessionV2Record::Unadmitted { packet, .. }
                        if packet.packet_type() == GatewayPacketV2Type::DiscoveryReport)));
                }
                _ => {
                    assert_eq!(owner.state(), RxSessionV2State::Discovering);
                    for instant in [500000, 1000000, 1500000, 2000000] {
                        clock.set(instant);
                        owner.poll();
                    }
                    assert_eq!(owner.state(), RxSessionV2State::Failed);
                    assert!(owner.first_fault().unwrap().contains("reply deadline"));
                    assert_eq!(writes.borrow().len(), 3);
                    assert!(
                        writes
                            .borrow()
                            .iter()
                            .all(|bytes| *bytes == vectors["discover_request"])
                    );
                }
            }
            assert_eq!(owner.frames(), 0);
            let receipt = owner.close();
            assert!(!receipt.stop_confirmed && closed.get());
            // This RX-only owner has no Arm API; no fixture grants readiness or TX.
            assert!(writes.borrow().iter().all(|bytes| matches!(
                GatewayPacketV2Codec::decode_framed(bytes).unwrap().packet_type(),
                GatewayPacketV2Type::Discover | GatewayPacketV2Type::Start)));
        }
    }
}
