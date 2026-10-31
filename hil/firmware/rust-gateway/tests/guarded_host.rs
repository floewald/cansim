//! Actual Rust peer + actual audited host; only external UART/CAN/time scripted.
use cansim_application::*;
use cansim_physical::{
    gateway_packet_v2::GatewayPacketV2Codec,
    gateway_session_payload_v2::{CaptureStateV2, SessionTerminalV2},
    gateway_tx_payload_v2::{TxRequestPayloadV2, TxScopeV2},
};
use cansim_rust_gateway_experiment::Guarded;
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

struct Port {
    runtime: Guarded,
    bytes: VecDeque<u8>,
    clock: Arc<AtomicU64>,
    path: PathBuf,
    width: usize,
    calls: Arc<AtomicU64>,
    terminal: Option<SessionTerminalV2>,
}
impl Port {
    fn drain(&mut self) {
        while let Some(bytes) = self.runtime.output() {
            self.runtime.complete_write(bytes.len()).unwrap();
            self.bytes.extend(bytes);
        }
    }
}
impl RxSessionV2Port for Port {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        let packet = GatewayPacketV2Codec::decode_framed(bytes).unwrap();
        if TxRequestPayloadV2::decode(&packet).is_ok() {
            // Real audit storage must already contain the exact intent before
            // the normal host's private serial writer can dispatch these bytes.
            let archive = open_guarded_audit_v1(&self.path).unwrap();
            assert!(
                archive
                    .entries
                    .iter()
                    .any(|e| matches!(e,GuardedAuditEntryV1::Intent{
                write:RxSessionV2Record::Write{bytes:b,..},..} if b==bytes))
            );
        }
        let now = self.clock.load(Ordering::SeqCst);
        for b in bytes {
            self.runtime
                .receive_byte(*b, now)
                .map_err(|e| format!("{e:?}"))?;
        }
        self.drain();
        if self.runtime.state() == CaptureStateV2::Capturing {
            let calls = self.calls.clone();
            if self
                .runtime
                .dispatch(now, |frame| {
                    assert_eq!(frame.identifier().raw(), 0x100);
                    assert_eq!(frame.payload(), Some(&[244, 1, 1][..]));
                    calls.fetch_add(1, Ordering::SeqCst);
                    true
                })
                .map_err(|e| format!("{e:?}"))?
            {
                self.drain();
                self.runtime
                    .complete(self.runtime.controller_tx_id().unwrap(), self.terminal, now)
                    .unwrap();
                self.drain();
            }
        }
        Ok(())
    }
    fn read(&mut self, out: &mut [u8]) -> Result<usize, String> {
        let n = out.len().min(self.width).min(self.bytes.len());
        for b in &mut out[..n] {
            *b = self.bytes.pop_front().unwrap();
        }
        Ok(n)
    }
}
fn poll<P: RxSessionV2Port, C: FnMut() -> u64>(
    owner: &mut GuardedMotorSessionV2Owner<P, C>,
    predicate: impl Fn(&GuardedMotorSessionV2Snapshot) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        owner.poll();
        let s = owner.snapshot();
        if predicate(&s) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "host composition deadline: {s:?}"
        );
        std::thread::yield_now();
    }
}
#[test]
fn real_audited_host_accepts_rust_results_and_latches_unknown_without_new_control() {
    for (index, (width, terminal, late_disarm)) in [
        (1, Some(SessionTerminalV2::ControllerSuccess), false),
        (7, None, false),
        (1, Some(SessionTerminalV2::ControllerSuccess), true),
    ]
    .into_iter()
    .enumerate()
    {
        let clock = Arc::new(AtomicU64::new(0));
        let host_clock = clock.clone();
        let calls = Arc::new(AtomicU64::new(0));
        let path = std::env::temp_dir().join(format!(
            "cansim-rust-guarded-{}-{index}.audit",
            std::process::id()
        ));
        let registry = ConnectionReservationRegistry::new(1).unwrap();
        let port = Port {
            runtime: Guarded::new(7, 11),
            bytes: VecDeque::new(),
            clock: clock.clone(),
            path: path.clone(),
            width,
            calls: calls.clone(),
            terminal,
        };
        let mut rx = RxSessionV2Owner::open_guarded_observer(
            &registry,
            [1; 16],
            500000,
            RxSessionV2Limits::default(),
            || Ok(port),
            move || host_clock.fetch_add(10, Ordering::SeqCst),
        )
        .unwrap();
        for _ in 0..1024 {
            rx.poll();
            if rx.state() == RxSessionV2State::Capturing {
                break;
            }
        }
        assert_eq!(rx.state(), RxSessionV2State::Capturing);
        let context = GuardedAuditContextV1 {
            run_id: [8; 16],
            source: RxSessionV2ArchiveSource {
                origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
                adapter: 1,
                channel: 0,
            },
            scope: TxScopeV2 {
                identity: cansim_physical::gateway_session_payload_v2::CaptureIdentityV2 {
                    boot: 7,
                    capture_epoch: 1,
                    nonce: [1; 16],
                },
                configuration: 11,
            },
        };
        // SyntheticCFixture is the existing scripted-I/O origin vocabulary,
        // not a claim that these original bytes came from C or physical UART.
        let worker = GuardedAuditWorkerV1::start(
            32,
            GuardedAuditRecordingV1::create(&path, context).unwrap(),
        )
        .unwrap();
        let mut owner = GuardedMotorSessionV2Owner::attach(rx, worker).unwrap();
        owner.request_arm().unwrap();
        poll(&mut owner, |s| s.armed);
        owner.request_target(500).unwrap();
        if terminal.is_none() {
            poll(&mut owner, |s| s.first_fault.is_some());
            assert!(owner.request_arm().is_err());
            assert!(owner.request_target(500).is_err());
        } else {
            poll(&mut owner, |s| {
                s.commands
                    .iter()
                    .any(|c| matches!(c.phase, GuardedCommandPhaseV2::TerminalObserved { .. }))
            });
            if late_disarm {
                // Model an operator observing the motor past the 30s grant.
                // No wall-clock wait and no extension of target permission.
                clock.store(40_000_000, Ordering::SeqCst);
            }
            owner.request_disarm().unwrap();
            poll(&mut owner, |s| s.disarm_confirmed);
            owner.request_stop();
            poll(&mut owner, |s| {
                s.source_state == Some(RxSessionV2State::Stopped)
            });
            assert!(owner.snapshot().first_fault.is_none());
        }
        let receipt = owner.close_source().unwrap();
        assert_eq!(receipt.stop_confirmed, terminal.is_some());
        owner.finish_audit().unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        let archive = open_guarded_audit_v1(&path).unwrap();
        assert_eq!(archive.recovery, GuardedAuditRecoveryV1::Finalized);
        assert_eq!(
            archive
                .entries
                .iter()
                .filter(|e| matches!(e, GuardedAuditEntryV1::Dispatch { .. }))
                .count(),
            if terminal.is_some() { 3 } else { 2 }
        );
    }
}
