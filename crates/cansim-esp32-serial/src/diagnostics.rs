//! Opt-in original I/O prefix, separate from parsed CAN facts and authority.
//! No disk I/O or second reader; diagnostics never retry or replace I/O results.
use std::{
    io::{self, Read, Write},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptureLimits {
    max_events: usize,
    max_bytes: usize,
    max_us: u64,
}
impl CaptureLimits {
    /// Hard ceilings bound both record overhead and copied byte payloads.
    pub fn new(max_events: usize, max_bytes: usize, max_us: u64) -> Result<Self, &'static str> {
        if !(1..=16_384).contains(&max_events)
            || !(1..=1_048_576).contains(&max_bytes)
            || !(1..=120_000_000).contains(&max_us)
        {
            return Err("capture requires 1..16384 events, 1..1048576 bytes, 1..120000000 us");
        }
        Ok(Self {
            max_events,
            max_bytes,
            max_us,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticOperation {
    Read,
    Write,
    Flush,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagnosticOutcome {
    Ok(usize),
    Error {
        kind: io::ErrorKind,
        raw_os_error: Option<i32>,
    },
}
impl DiagnosticOutcome {
    fn from_result(result: &io::Result<usize>) -> Self {
        match result {
            Ok(n) => Self::Ok(*n),
            Err(error) => Self::Error {
                kind: error.kind(),
                raw_os_error: error.raw_os_error(),
            },
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticRecord {
    pub started_us: u64,
    pub finished_us: u64,
    pub operation: DiagnosticOperation,
    /// Read: original returned bytes. Write: full offered slice, even on error.
    /// Only `Ok(n)` establishes n host-accepted bytes; never gateway receipt.
    pub bytes: Vec<u8>,
    pub outcome: DiagnosticOutcome,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TruncationReason {
    EventLimit,
    ByteLimit,
    TimeLimit,
    ClockRegression,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptureTruncation {
    pub reason: TruncationReason,
    pub at_us: u64,
}
#[derive(Clone, Debug)]
pub struct CaptureSnapshot {
    pub limits: CaptureLimits,
    pub records: Vec<DiagnosticRecord>,
    pub retained_bytes: usize,
    pub truncation: Option<CaptureTruncation>,
}
impl CaptureSnapshot {
    /// Private v1 text: ordered lines contain call bounds, operation, outcome,
    /// then lowercase exact hex (or `-`). Never a completeness/durability claim.
    pub fn write_text(&self, mut output: impl Write) -> io::Result<()> {
        writeln!(output, "cansim-serial-diagnostic-v1")?;
        writeln!(
            output,
            "clock=host-monotonic-us-from-wrapper-creation device-receipt=unknown"
        )?;
        writeln!(
            output,
            "limits events={} bytes={} us={}",
            self.limits.max_events, self.limits.max_bytes, self.limits.max_us
        )?;
        writeln!(
            output,
            "retained events={} bytes={} truncation={:?}",
            self.records.len(),
            self.retained_bytes,
            self.truncation
        )?;
        for (index, record) in self.records.iter().enumerate() {
            let operation = match record.operation {
                DiagnosticOperation::Read => "read",
                DiagnosticOperation::Write => "write",
                DiagnosticOperation::Flush => "flush",
            };
            write!(
                output,
                "{} {} {} {operation} ",
                index + 1,
                record.started_us,
                record.finished_us
            )?;
            match record.outcome {
                DiagnosticOutcome::Ok(n) => write!(output, "ok:{n} ")?,
                DiagnosticOutcome::Error { kind, raw_os_error } => {
                    write!(output, "error:{kind:?}:{raw_os_error:?} ")?
                }
            }
            if record.bytes.is_empty() {
                write!(output, "-")?;
            }
            for byte in &record.bytes {
                write!(output, "{byte:02x}")?;
            }
            writeln!(output)?;
        }
        output.flush()
    }
}
struct SharedCapture {
    snapshot: Mutex<CaptureSnapshot>,
    observer_failed: AtomicBool,
}
/// Read-only handle for the sole wrapper's bounded evidence. Export after
/// ownership closes; snapshots copy at most the configured prefix once.
#[derive(Clone)]
pub struct DiagnosticCapture(Arc<SharedCapture>);
impl DiagnosticCapture {
    pub fn new(limits: CaptureLimits) -> Self {
        Self(Arc::new(SharedCapture {
            snapshot: Mutex::new(CaptureSnapshot {
                limits,
                records: vec![],
                retained_bytes: 0,
                truncation: None,
            }),
            observer_failed: AtomicBool::new(false),
        }))
    }
    pub fn snapshot(&self) -> Result<CaptureSnapshot, &'static str> {
        if self.0.observer_failed.load(Ordering::Relaxed) {
            return Err("diagnostic observer failed; prefix completeness unknown");
        }
        self.0
            .snapshot
            .lock()
            .map(|s| s.clone())
            .map_err(|_| "diagnostic observer poisoned; prefix completeness unknown")
    }
    fn record(
        &self,
        started_us: u64,
        finished_us: u64,
        operation: DiagnosticOperation,
        bytes: &[u8],
        outcome: DiagnosticOutcome,
    ) {
        let Ok(mut s) = self.0.snapshot.lock() else {
            // Observer failure cannot replace a successful transport result or
            // clear authority. The export handle reports failure separately.
            self.0.observer_failed.store(true, Ordering::Relaxed);
            return;
        };
        if s.truncation.is_some() {
            return;
        }
        let reason = if finished_us < started_us
            || s.records.last().is_some_and(|r| started_us < r.finished_us)
        {
            Some(TruncationReason::ClockRegression)
        } else if finished_us > s.limits.max_us {
            Some(TruncationReason::TimeLimit)
        } else if s.records.len() >= s.limits.max_events {
            Some(TruncationReason::EventLimit)
        } else if bytes.len() > s.limits.max_bytes - s.retained_bytes {
            Some(TruncationReason::ByteLimit)
        } else {
            None
        };
        if let Some(reason) = reason {
            // Never retain half a read/request and imply it is the original.
            s.truncation = Some(CaptureTruncation {
                reason,
                at_us: finished_us,
            });
            return;
        }
        s.retained_bytes += bytes.len();
        s.records.push(DiagnosticRecord {
            started_us,
            finished_us,
            operation,
            bytes: bytes.to_vec(),
            outcome,
        });
    }
}
/// Delegates each I/O call exactly once. The caller's existing write_all handles
/// short writes; the observer supplies no independent retry or packet parsing.
pub struct DiagnosticSerial<P> {
    port: P,
    capture: DiagnosticCapture,
    clock: Box<dyn FnMut() -> u64 + Send>,
}
impl<P> DiagnosticSerial<P> {
    pub fn new(port: P, capture: DiagnosticCapture) -> Self {
        let start = Instant::now();
        Self::with_clock(port, capture, move || {
            u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX)
        })
    }
    /// Supplied clock must be monotonic and relative to this wrapper's creation.
    /// Deterministic tests supply it; backwards time visibly truncates evidence.
    pub fn with_clock(
        port: P,
        capture: DiagnosticCapture,
        clock: impl FnMut() -> u64 + Send + 'static,
    ) -> Self {
        Self {
            port,
            capture,
            clock: Box::new(clock),
        }
    }
    pub fn into_inner(self) -> P {
        self.port
    }
}
impl<P: Read> Read for DiagnosticSerial<P> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let start = (self.clock)();
        let result = self.port.read(bytes);
        let end = (self.clock)();
        let returned = match &result {
            Ok(n) => &bytes[..*n],
            Err(_) => &[],
        };
        self.capture.record(
            start,
            end,
            DiagnosticOperation::Read,
            returned,
            DiagnosticOutcome::from_result(&result),
        );
        result
    }
}
impl<P: Write> Write for DiagnosticSerial<P> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let start = (self.clock)();
        let result = self.port.write(bytes);
        let end = (self.clock)();
        self.capture.record(
            start,
            end,
            DiagnosticOperation::Write,
            bytes,
            DiagnosticOutcome::from_result(&result),
        );
        result
    }
    fn flush(&mut self) -> io::Result<()> {
        let start = (self.clock)();
        let result = self.port.flush();
        let end = (self.clock)();
        let outcome = match &result {
            Ok(()) => DiagnosticOutcome::Ok(0),
            Err(error) => DiagnosticOutcome::Error {
                kind: error.kind(),
                raw_os_error: error.raw_os_error(),
            },
        };
        self.capture
            .record(start, end, DiagnosticOperation::Flush, &[], outcome);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observer_poison_is_reported_without_replacing_io_success() {
        let capture = DiagnosticCapture::new(CaptureLimits::new(10, 100, 100).unwrap());
        let poisoned = capture.clone();
        let _ = std::thread::spawn(move || {
            let _guard = poisoned.0.snapshot.lock().unwrap();
            panic!("synthetic observer failure");
        })
        .join();
        let mut stream = DiagnosticSerial::with_clock(Vec::<u8>::new(), capture.clone(), || 1);
        stream.write_all(&[1, 2, 3]).unwrap();
        assert_eq!(stream.into_inner(), [1, 2, 3]);
        assert!(capture.snapshot().is_err());
    }
}
