use cansim_application::RxSessionV3Port;
use cansim_esp32_serial::SessionV3RxSerial;
use cansim_physical::{
    GatewayRequestId, gateway_packet_v3::*, gateway_session_payload_v2::CaptureProposalV2,
    gateway_session_payload_v3::*,
};
use std::{
    cell::RefCell,
    io::{self, Read, Write},
    rc::Rc,
};
#[derive(Default)]
struct Io {
    writes: Vec<u8>,
    mode: u8,
    reads: usize,
}
struct Port(Rc<RefCell<Io>>);
impl Read for Port {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let mut i = self.0.borrow_mut();
        i.reads += 1;
        match i.mode {
            0 => Err(io::ErrorKind::TimedOut.into()),
            1 => Ok(0),
            _ => {
                out.fill(7);
                Ok(out.len())
            }
        }
    }
}
impl Write for Port {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut i = self.0.borrow_mut();
        let n = bytes.len().min(3);
        i.writes.extend_from_slice(&bytes[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.0.borrow().mode == 3 {
            Err(io::ErrorKind::BrokenPipe.into())
        } else {
            Ok(())
        }
    }
}
#[test]
fn exact_capture_controls_only_and_fragmented_io_preserved() {
    let io = Rc::new(RefCell::new(Io::default()));
    let mut port = SessionV3RxSerial::new(Port(io.clone()));
    for op in [
        SessionPayloadV3::Discover,
        SessionPayloadV3::Start(CaptureProposalV2 {
            boot: 7,
            predecessor_epoch: 0,
            nonce: [1; 16],
        }),
    ] {
        let bytes = GatewayPacketV3Codec::encode(&op.to_packet(GatewayRequestId::new(1)).unwrap());
        let old = io.borrow().writes.len();
        port.write_frame(&bytes).unwrap();
        assert_eq!(&io.borrow().writes[old..], bytes);
    }
    let old = io.borrow().writes.len();
    for bytes in [
        GatewayPacketV3Codec::encode(
            &GatewayPacketV3::new(
                GatewayPacketV3Type::Evidence,
                GatewayRequestId::new(0),
                vec![],
            )
            .unwrap(),
        ),
        vec![3, 1, 0],
        cansim_physical::gateway_packet_v2::GatewayPacketV2Codec::encode(
            &cansim_physical::gateway_session_payload_v2::SessionPayloadV2::Discover
                .to_packet(GatewayRequestId::new(1))
                .unwrap(),
        ),
    ] {
        assert!(port.write_frame(&bytes).is_err());
    }
    assert_eq!(io.borrow().writes.len(), old);
    assert_eq!(port.read(&mut [0; 300]).unwrap(), 0);
    io.borrow_mut().mode = 1;
    assert!(port.read(&mut [0; 300]).is_err());
    io.borrow_mut().mode = 2;
    assert_eq!(port.read(&mut [0; 300]).unwrap(), 256);
    io.borrow_mut().mode = 3;
    assert!(
        port.write_frame(&GatewayPacketV3Codec::encode(
            &SessionPayloadV3::Discover
                .to_packet(GatewayRequestId::new(1))
                .unwrap()
        ))
        .is_err()
    );
}
