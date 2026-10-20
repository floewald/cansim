//! Software peer: real C startup vectors, then explicitly synthetic sequenced
//! CAN evidence through the real codec. No hardware or elapsed-rate claim.
use cansim_application::*;
use cansim_physical::{
    gateway_evidence_payload_v2::EvidencePayloadV2,
    gateway_packet_v2::GatewayPacketV2Codec as Codec,
    gateway_session_payload_v2::{SessionPayloadV2 as Session, TxDispositionV2},
};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::atomic::{AtomicU64, Ordering},
};

pub struct Port {
    fixture: BTreeMap<String, Vec<u8>>,
    ready: VecDeque<u8>,
    started: bool,
    next: u64,
    frames: u64,
    fail: bool,
    recorder: RxSessionV2RecorderHandle,
}
impl Port {
    pub fn new(frames: u64, fail: bool, recorder: RxSessionV2RecorderHandle) -> Self {
        let fixture = include_str!("../../../../hil/fixtures/session-v2-rx-cli.hex")
            .lines()
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
            .map(|s| {
                let (k, h) = s.split_once(' ').unwrap();
                (
                    k.to_owned(),
                    h.as_bytes()
                        .chunks_exact(2)
                        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
                        .collect(),
                )
            })
            .collect();
        Self {
            fixture,
            ready: VecDeque::new(),
            started: false,
            next: 0,
            frames,
            fail,
            recorder,
        }
    }
}
impl RxSessionV2Port for Port {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        let p = Codec::decode_framed(bytes).map_err(|e| e.to_string())?;
        let reply = match Session::decode(&p).map_err(|e| e.to_string())? {
            Session::Discover => {
                assert_eq!(bytes, self.fixture["write.0"]);
                self.fixture["read.0"].clone()
            }
            Session::Start(_) => {
                assert_eq!(bytes, self.fixture["write.1"]);
                self.started = true;
                self.fixture["read.1"].clone()
            }
            Session::Stop(identity) => {
                self.started = false;
                Codec::encode(
                    &Session::Stopped {
                        identity,
                        next_sequence: self.next,
                        device_time_us: 120 + self.next,
                        disposition: TxDispositionV2::None,
                    }
                    .to_packet(p.request_id())
                    .unwrap(),
                )
            }
            _ => {
                return Err(
                    "unexpected control: synthetic RX peer admits capture control only".into(),
                );
            }
        };
        self.ready.extend(reply);
        Ok(())
    }
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, String> {
        if self.ready.is_empty() && self.started {
            if self.next == self.frames {
                if self.fail {
                    return Err("synthetic source disconnected".into());
                }
            } else {
                let s = self.recorder.snapshot()?;
                // Pace this correctness demo to storage, not a throughput test.
                // Failed/limited storage cannot hold the source back.
                if !s.accepting || s.submitted.saturating_sub(s.acknowledged) < 16 {
                    let mut e = EvidencePayloadV2::decode(
                        &Codec::decode_framed(&self.fixture["read.2"]).unwrap(),
                    )
                    .unwrap();
                    e.metadata.stream_sequence = self.next;
                    e.metadata.device_time_us = 110 + self.next;
                    self.next += 1;
                    self.ready.extend(Codec::encode(&e.to_packet().unwrap()));
                }
            }
        }
        let n = buffer.len().min(self.ready.len());
        for b in &mut buffer[..n] {
            *b = self.ready.pop_front().unwrap();
        }
        Ok(n)
    }
}
pub fn settings() -> BackgroundRxSessionV2Settings {
    BackgroundRxSessionV2Settings {
        nonce: [0x11; 16],
        nominal_bitrate_bps: 500000,
        limits: RxSessionV2Limits::new(32, 4096).unwrap(),
        display_capacity: 2,
    }
}
pub fn clock() -> impl FnMut() -> u64 + Send + 'static {
    let n = AtomicU64::new(0);
    move || n.fetch_add(100, Ordering::Relaxed)
}
