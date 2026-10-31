//! Native host lifecycle observation, never device receipt or authority.
use cansim_application::RxSessionV2Port;
use serde::Serialize;
use std::{
    sync::{Arc, Mutex, OnceLock},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const MAX_EVENTS: usize = 8;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConnectionEvent {
    pub(crate) kind: &'static str,
    pub(crate) at_us: u64,
    pub(crate) outcome: Option<&'static str>,
}
#[derive(Default)]
struct Events {
    events: Vec<ConnectionEvent>,
    incomplete: bool,
}
struct Inner {
    clock: Box<dyn Fn() -> u64 + Send + Sync>,
    events: Mutex<Events>,
}
#[derive(Clone)]
pub(crate) struct ConnectionLifecycle(Arc<Inner>);

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProcessIdentity {
    pid: u32,
    instance_token: String,
    executable_kind: &'static str,
    platform: &'static str,
    architecture: &'static str,
}
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BuildIdentity {
    package_version: &'static str,
    profile: &'static str,
    source_revision: &'static str,
    source_status_at_build_script: &'static str,
}
#[derive(Serialize)]
pub(crate) struct AppIdentity {
    process: ProcessIdentity,
    build: BuildIdentity,
}
pub(crate) fn app_identity() -> AppIdentity {
    AppIdentity {
        process: process_identity().clone(),
        build: BuildIdentity {
            package_version: env!("CARGO_PKG_VERSION"),
            profile: option_env!("CANSIM_BUILD_PROFILE").unwrap_or("unknown"),
            source_revision: option_env!("CANSIM_SOURCE_REVISION").unwrap_or("unknown"),
            source_status_at_build_script: option_env!("CANSIM_SOURCE_STATUS").unwrap_or("unknown"),
        },
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConnectionSnapshot {
    schema: &'static str,
    clock: &'static str,
    pub(crate) serial_clock_origin: &'static str,
    opener_scope: &'static str,
    close_scope: &'static str,
    max_events: usize,
    pub(crate) events: Vec<ConnectionEvent>,
    #[serde(rename = "eventRetentionIncomplete")]
    pub(crate) incomplete: bool,
    opener_return_observed: bool,
    port_drop_return_observed: bool,
    process: ProcessIdentity,
    build: BuildIdentity,
}
fn process_identity() -> &'static ProcessIdentity {
    static IDENTITY: OnceLock<ProcessIdentity> = OnceLock::new();
    IDENTITY.get_or_init(|| {
        let pid = std::process::id();
        // Process-local correlation token, not OS start time or authentication.
        let token = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| format!("{pid}-{:x}", d.as_nanos()))
            .unwrap_or_else(|_| format!("{pid}-time-unavailable"));
        let kind = std::env::current_exe()
            .ok()
            .map(|path| {
                if path
                    .components()
                    .any(|p| p.as_os_str().to_string_lossy().ends_with(".app"))
                {
                    "appBundle"
                } else {
                    "unbundledExecutable"
                }
            })
            .unwrap_or("unknown");
        ProcessIdentity {
            pid,
            instance_token: token,
            executable_kind: kind,
            platform: std::env::consts::OS,
            architecture: std::env::consts::ARCH,
        }
    })
}
impl ConnectionLifecycle {
    pub(crate) fn new() -> Self {
        // Resolve process metadata outside the measured opener and port worker.
        let _ = process_identity();
        let start = Instant::now();
        Self::with_clock(move || u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX))
    }
    fn with_clock(clock: impl Fn() -> u64 + Send + Sync + 'static) -> Self {
        Self(Arc::new(Inner {
            clock: Box::new(clock),
            events: Mutex::new(Events {
                events: Vec::with_capacity(MAX_EVENTS),
                incomplete: false,
            }),
        }))
    }
    fn record(&self, kind: &'static str, outcome: Option<&'static str>) {
        let at_us = (self.0.clock)();
        let Ok(mut s) = self.0.events.lock() else {
            return;
        };
        if s.events.len() == MAX_EVENTS || s.events.last().is_some_and(|e| e.at_us > at_us) {
            s.incomplete = true;
            return;
        }
        s.events.push(ConnectionEvent {
            kind,
            at_us,
            outcome,
        });
    }
    pub(crate) fn observe_open<P>(
        &self,
        open: impl FnOnce() -> Result<P, String>,
    ) -> Result<TrackedPort<P>, String> {
        self.record("openerEnter", None);
        let result = open(); // No observer lock, retry, extra I/O or policy change.
        self.record(
            "openerReturned",
            Some(if result.is_ok() { "ok" } else { "error" }),
        );
        result.map(|port| TrackedPort {
            port: Some(port),
            lifecycle: self.clone(),
        })
    }
    pub(crate) fn snapshot(&self) -> ConnectionSnapshot {
        let identity = app_identity();
        let (s, poisoned) = match self.0.events.lock() {
            Ok(s) => (s, false),
            Err(e) => (e.into_inner(), true),
        };
        ConnectionSnapshot {
            schema: "cansim-native-connection-diagnostic-v1",
            clock: "host-monotonic-us-from-lifecycle-creation; not serial.diag or device time",
            serial_clock_origin: "post-open-wrapper-creation; not this lifecycle clock",
            opener_scope: "reserved native opener callback including I/O-wrapper construction; not individual OS syscalls",
            close_scope: "underlying Rust port destructor returned; not device Stop or OS driver acknowledgement",
            max_events: MAX_EVENTS,
            events: s.events.clone(),
            incomplete: s.incomplete || poisoned,
            opener_return_observed: s.events.iter().any(|e| e.kind == "openerReturned"),
            port_drop_return_observed: s.events.iter().any(|e| e.kind == "portDropReturned"),
            process: identity.process,
            build: identity.build,
        }
    }
    #[cfg(test)]
    fn poison_for_test(&self) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = self.0.events.lock().unwrap();
            panic!("synthetic observer failure");
        }));
    }
}

pub(crate) struct TrackedPort<P> {
    port: Option<P>,
    lifecycle: ConnectionLifecycle,
}
impl<P: RxSessionV2Port> RxSessionV2Port for TrackedPort<P> {
    fn read(&mut self, b: &mut [u8]) -> Result<usize, String> {
        self.port.as_mut().expect("owned until drop").read(b)
    }
    fn write_frame(&mut self, b: &[u8]) -> Result<(), String> {
        self.port.as_mut().expect("owned until drop").write_frame(b)
    }
    fn inspect_first_fault(&mut self, original: &cansim_application::RxSessionV2Receipt) {
        self.port
            .as_mut()
            .expect("owned until drop")
            .inspect_first_fault(original)
    }
}
impl<P> Drop for TrackedPort<P> {
    fn drop(&mut self) {
        self.lifecycle.record("portDropEnter", None);
        drop(self.port.take());
        self.lifecycle.record("portDropReturned", Some("returned"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_application::RxSessionV2Port;
    use std::sync::{Arc, Mutex};

    struct Port(Arc<Mutex<Vec<&'static str>>>);
    impl Drop for Port {
        fn drop(&mut self) {
            self.0.lock().unwrap().push("drop");
        }
    }
    impl RxSessionV2Port for Port {
        fn read(&mut self, _: &mut [u8]) -> Result<usize, String> {
            self.0.lock().unwrap().push("read");
            Ok(0)
        }
        fn write_frame(&mut self, _: &[u8]) -> Result<(), String> {
            self.0.lock().unwrap().push("write");
            Ok(())
        }
    }

    #[test]
    fn connection_receipt_brackets_one_open_and_underlying_drop_without_io() {
        let life = ConnectionLifecycle::with_clock(|| 12);
        let calls = Arc::new(Mutex::new(Vec::new()));
        let mut port = life
            .observe_open(|| {
                assert_eq!(life.snapshot().events[0].kind, "openerEnter");
                calls.lock().unwrap().push("open");
                Ok::<_, String>(Port(calls.clone()))
            })
            .unwrap();
        port.read(&mut [0]).unwrap();
        port.write_frame(&[1]).unwrap();
        assert_eq!(*calls.lock().unwrap(), ["open", "read", "write"]);
        drop(port);
        assert_eq!(*calls.lock().unwrap(), ["open", "read", "write", "drop"]);
        let s = life.snapshot();
        assert_eq!(
            s.events.iter().map(|e| e.kind).collect::<Vec<_>>(),
            [
                "openerEnter",
                "openerReturned",
                "portDropEnter",
                "portDropReturned"
            ]
        );
        assert!(s.events.iter().all(|e| e.at_us == 12));
        assert_eq!(s.events[1].outcome, Some("ok"));
        assert_eq!(
            s.serial_clock_origin,
            "post-open-wrapper-creation; not this lifecycle clock"
        );
    }

    #[test]
    fn connection_receipt_retains_open_failure_and_no_fabricated_close() {
        let life = ConnectionLifecycle::with_clock(|| 7);
        let result = life.observe_open::<Port>(|| Err("original error".into()));
        assert_eq!(result.err().unwrap(), "original error");
        let s = life.snapshot();
        assert_eq!(s.events.len(), 2);
        assert_eq!(s.events[1].outcome, Some("error"));
        assert!(
            !format!("{s:?}").contains("original error"),
            "no free-form error/path dump"
        );
    }

    #[test]
    fn connection_receipt_keeps_unfinished_open_without_inventing_return() {
        let life = ConnectionLifecycle::with_clock(|| 1);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            life.observe_open::<Port>(|| panic!("synthetic open unwind"))
        }));
        assert_eq!(life.snapshot().events.len(), 1);
        assert!(!life.snapshot().opener_return_observed);
    }

    #[test]
    fn connection_receipt_does_not_invent_return_from_panicking_destructor() {
        struct PanicPort;
        impl Drop for PanicPort {
            fn drop(&mut self) {
                panic!("synthetic destructor unwind");
            }
        }
        let life = ConnectionLifecycle::with_clock(|| 10);
        let p = life.observe_open(|| Ok::<_, String>(PanicPort)).unwrap();
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(p)));
        let s = life.snapshot();
        assert_eq!(s.events.last().unwrap().kind, "portDropEnter");
        assert!(!s.port_drop_return_observed);
    }

    #[test]
    fn connection_receipt_flags_clock_regression_and_stable_process_identity() {
        let clock = Arc::new(std::sync::atomic::AtomicU64::new(20));
        let c = clock.clone();
        let life =
            ConnectionLifecycle::with_clock(move || c.load(std::sync::atomic::Ordering::Relaxed));
        let _ = life.observe_open::<Port>(|| {
            clock.store(5, std::sync::atomic::Ordering::Relaxed);
            Err("no device".into())
        });
        assert!(life.snapshot().incomplete);
        assert!(!life.snapshot().opener_return_observed);
        assert_eq!(
            life.snapshot().process.instance_token,
            ConnectionLifecycle::new().snapshot().process.instance_token
        );
        assert!(serde_json::to_vec(&life.snapshot()).unwrap().len() < 8192);
    }

    #[test]
    fn connection_receipt_bounds_events_and_observer_failure_cannot_change_io() {
        let life = ConnectionLifecycle::with_clock(|| 1);
        for _ in 0..20 {
            let _ = life.observe_open::<Port>(|| Err("no device".into()));
        }
        assert_eq!(life.snapshot().events.len(), 8);
        assert!(life.snapshot().incomplete);
        life.poison_for_test();
        let calls = Arc::new(Mutex::new(Vec::new()));
        let p = life
            .observe_open(|| Ok::<_, String>(Port(calls.clone())))
            .unwrap();
        drop(p);
        assert_eq!(*calls.lock().unwrap(), ["drop"]);
        assert!(life.snapshot().incomplete);
    }
}
