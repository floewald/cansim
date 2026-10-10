//! Fixed, explicitly fake physical-history fixture for the read-only H1.3 UI.
//!
//! This builds and reopens a private snapshot only. It has no serial port,
//! adapter discovery, arm, lease, or transmit capability.

use std::error::Error;
use std::fmt;
use std::path::Path;

use cansim_core::{AdapterId, CanCapturePoint, CanFrame, CanIdentifier, RecordingId};
use cansim_physical::{
    DeviceTimestamp, DeviceTimestampProvenance, GatewayBootId, GatewayStreamSequence,
    HostReceiptTimeUs, PhysicalAdapterCapabilities, PhysicalCanFrameObserved, PhysicalChannelId,
    PhysicalConfigEpoch, PhysicalDataLoss, PhysicalDataLossQuantity, PhysicalDataLossReason,
    PhysicalEventMetadata, PhysicalGatewayEvent, PhysicalHistoryFact, PhysicalTimeUs,
};
use cansim_recording_local::{PhysicalRecordingDisposition, PhysicalSnapshotWriterError};

use crate::{
    PhysicalRecordingAnalysis, PhysicalRecordingAnalysisError, PhysicalSessionError,
    PhysicalSessionInspection, save_physical_history_snapshot,
};

/// Fixed adapter identity used only by the host-generated development fixture.
pub const DEVELOPMENT_BENCH_ADAPTER: AdapterId = AdapterId::new(1);
/// Fixed Classic-CAN channel used only by the host-generated development fixture.
pub const DEVELOPMENT_BENCH_CHANNEL: PhysicalChannelId = PhysicalChannelId::new(0);
/// Fixed nominal bitrate shown by the development fixture.
pub const DEVELOPMENT_BENCH_BITRATE: u32 = 500_000;

/// Reopened private fixture plus its deliberately narrow adapter profile.
#[derive(Debug)]
pub struct PhysicalMotorBenchFixture {
    analysis: PhysicalRecordingAnalysis,
}

impl PhysicalMotorBenchFixture {
    /// Returns the reopened read-only snapshot analysis.
    #[must_use]
    pub const fn analysis(&self) -> &PhysicalRecordingAnalysis {
        &self.analysis
    }

    /// The fixture is Classic-CAN-only at this nominal bitrate.
    #[must_use]
    pub const fn nominal_bitrate(&self) -> u32 {
        DEVELOPMENT_BENCH_BITRATE
    }

    /// Derives a presentation-neutral read-only report from the reopened facts.
    #[must_use]
    pub fn report(&self) -> PhysicalMotorBenchReport {
        let recovery = self.analysis.recovery();
        PhysicalMotorBenchReport {
            source_label: "Fake gateway test — not live hardware",
            adapter: self.analysis.snapshot().source().adapter().value(),
            channel: self.analysis.snapshot().source().channel().value(),
            nominal_bitrate: self.nominal_bitrate(),
            finalized: matches!(
                recovery.disposition(),
                PhysicalRecordingDisposition::Finalized { .. }
            ),
            source_history_exhausted: recovery.source_history_exhausted(),
            facts: self
                .analysis
                .snapshot()
                .facts()
                .iter()
                .map(physical_fact_report)
                .collect(),
            samples: self
                .analysis
                .samples()
                .iter()
                .map(|sample| PhysicalMotorBenchSample {
                    raw_sequence: sample.raw_event().value(),
                    segment: sample.segment(),
                    device_time_us: sample.device_timestamp().time().value(),
                    actual_position_ticks: sample.actual_position_ticks(),
                    target_position_ticks: sample.target_position_ticks(),
                })
                .collect(),
        }
    }
}

/// Presentation-neutral read-only data for the one fixed Motor Bench UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalMotorBenchReport {
    source_label: &'static str,
    adapter: u64,
    channel: u16,
    nominal_bitrate: u32,
    finalized: bool,
    source_history_exhausted: bool,
    facts: Vec<PhysicalMotorBenchFact>,
    samples: Vec<PhysicalMotorBenchSample>,
}

impl PhysicalMotorBenchReport {
    #[must_use]
    pub const fn source_label(&self) -> &'static str {
        self.source_label
    }
    #[must_use]
    pub const fn adapter(&self) -> u64 {
        self.adapter
    }
    #[must_use]
    pub const fn channel(&self) -> u16 {
        self.channel
    }
    #[must_use]
    pub const fn nominal_bitrate(&self) -> u32 {
        self.nominal_bitrate
    }
    #[must_use]
    pub const fn finalized(&self) -> bool {
        self.finalized
    }
    #[must_use]
    pub const fn source_history_exhausted(&self) -> bool {
        self.source_history_exhausted
    }
    #[must_use]
    pub fn facts(&self) -> &[PhysicalMotorBenchFact] {
        &self.facts
    }
    #[must_use]
    pub fn samples(&self) -> &[PhysicalMotorBenchSample] {
        &self.samples
    }
}

/// One raw evidence row in the fixed Motor Bench report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalMotorBenchFact {
    append_sequence: u64,
    device_time_us: Option<u64>,
    kind: &'static str,
    detail: String,
    frame: Option<PhysicalMotorBenchFrame>,
}

impl PhysicalMotorBenchFact {
    #[must_use]
    pub const fn append_sequence(&self) -> u64 {
        self.append_sequence
    }
    #[must_use]
    pub const fn device_time_us(&self) -> Option<u64> {
        self.device_time_us
    }
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        self.kind
    }
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
    #[must_use]
    pub const fn frame(&self) -> Option<&PhysicalMotorBenchFrame> {
        self.frame.as_ref()
    }
}

/// Raw CAN value retained beside a physical Motor Bench row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalMotorBenchFrame {
    identifier: u32,
    standard_identifier: bool,
    payload: Vec<u8>,
}

impl PhysicalMotorBenchFrame {
    #[must_use]
    pub const fn identifier(&self) -> u32 {
        self.identifier
    }
    #[must_use]
    pub const fn standard_identifier(&self) -> bool {
        self.standard_identifier
    }
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
}

/// One decoded sample linked back to its immutable raw append sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalMotorBenchSample {
    raw_sequence: u64,
    segment: u64,
    device_time_us: u64,
    actual_position_ticks: u16,
    target_position_ticks: u16,
}

impl PhysicalMotorBenchSample {
    #[must_use]
    pub const fn raw_sequence(&self) -> u64 {
        self.raw_sequence
    }
    #[must_use]
    pub const fn segment(&self) -> u64 {
        self.segment
    }
    #[must_use]
    pub const fn device_time_us(&self) -> u64 {
        self.device_time_us
    }
    #[must_use]
    pub const fn actual_position_ticks(&self) -> u16 {
        self.actual_position_ticks
    }
    #[must_use]
    pub const fn target_position_ticks(&self) -> u16 {
        self.target_position_ticks
    }
}

/// Writes then reopens one deterministic, explicitly fake Motor Bench snapshot.
///
/// The directory must not already exist. This makes the same no-overwrite rule
/// visible to the desktop development hook as to every H1.2b caller.
pub fn create_physical_motor_bench_fixture(
    directory: impl AsRef<Path>,
) -> Result<PhysicalMotorBenchFixture, PhysicalMotorBenchFixtureError> {
    let mut inspection = PhysicalSessionInspection::fake_gateway(
        DEVELOPMENT_BENCH_ADAPTER,
        DEVELOPMENT_BENCH_CHANNEL,
        8,
    )
    .map_err(PhysicalMotorBenchFixtureError::Session)?;
    for event in development_physical_motor_bench_events() {
        inspection
            .ingest(event)
            .map_err(PhysicalMotorBenchFixtureError::Session)?;
    }

    save_physical_history_snapshot(&inspection, directory.as_ref(), RecordingId::new(1))
        .map_err(PhysicalMotorBenchFixtureError::Snapshot)?;
    let analysis = PhysicalRecordingAnalysis::open(directory.as_ref())
        .map_err(PhysicalMotorBenchFixtureError::Analysis)?;
    Ok(PhysicalMotorBenchFixture { analysis })
}

/// Pure fixed fake input for explicit software recording steps. Values include
/// one loss boundary; timestamps are fixture data, not wall-clock observations.
/// Producing these events opens no source and writes no intermediate snapshot.
#[must_use]
pub fn development_physical_motor_bench_events() -> [PhysicalGatewayEvent; 4] {
    [
        capabilities(1),
        status(2, 125, 725, 0),
        loss(3),
        status(4, 225, 725, 1),
    ]
}

/// Failure while preparing the host-generated fixture.
#[derive(Debug)]
pub enum PhysicalMotorBenchFixtureError {
    Session(PhysicalSessionError),
    Snapshot(PhysicalSnapshotWriterError),
    Analysis(PhysicalRecordingAnalysisError),
}

impl fmt::Display for PhysicalMotorBenchFixtureError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Session(error) => {
                write!(formatter, "could not build fake motor bench facts: {error}")
            }
            Self::Snapshot(error) => write!(
                formatter,
                "could not save fake motor bench snapshot: {error}"
            ),
            Self::Analysis(error) => write!(
                formatter,
                "could not reopen fake motor bench snapshot: {error}"
            ),
        }
    }
}

impl Error for PhysicalMotorBenchFixtureError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Session(error) => Some(error),
            Self::Snapshot(error) => Some(error),
            Self::Analysis(error) => Some(error),
        }
    }
}

fn metadata(sequence: u64) -> PhysicalEventMetadata {
    PhysicalEventMetadata::new(
        DEVELOPMENT_BENCH_ADAPTER,
        DEVELOPMENT_BENCH_CHANNEL,
        GatewayBootId::new(1),
        PhysicalConfigEpoch::new(1),
        GatewayStreamSequence::new(sequence),
        DeviceTimestamp::new(
            PhysicalTimeUs::new(sequence * 100_000),
            DeviceTimestampProvenance::HardwareCapture,
        ),
        HostReceiptTimeUs::new(1_000_000 + sequence * 100_000),
    )
}

fn capabilities(sequence: u64) -> PhysicalGatewayEvent {
    PhysicalGatewayEvent::Capabilities(
        PhysicalAdapterCapabilities::new(
            metadata(sequence),
            DEVELOPMENT_BENCH_BITRATE,
            true,
            false,
        )
        .expect("the fixed development capability is valid"),
    )
}

fn status(sequence: u64, actual: u16, target: u16, counter: u8) -> PhysicalGatewayEvent {
    let [a0, a1] = actual.to_le_bytes();
    let [t0, t1] = target.to_le_bytes();
    let frame = CanFrame::classic_data(
        CanIdentifier::standard(0x101).expect("fixed standard identifier is valid"),
        &[a0, a1, t0, t1, 0b0000_0011, counter, 100, 0],
    )
    .expect("fixed Classic status frame is valid");
    PhysicalGatewayEvent::CanFrameObserved(
        PhysicalCanFrameObserved::new(
            metadata(sequence),
            CanCapturePoint::AdapterBusCapture,
            frame,
        )
        .expect("adapter capture point is physical"),
    )
}

fn loss(sequence: u64) -> PhysicalGatewayEvent {
    PhysicalGatewayEvent::DataLoss(
        PhysicalDataLoss::new(
            metadata(sequence),
            PhysicalDataLossQuantity::Exact(2),
            PhysicalDataLossReason::ReceiveOverflow,
        )
        .expect("fixed positive loss count is valid"),
    )
}

fn physical_fact_report(fact: &PhysicalHistoryFact) -> PhysicalMotorBenchFact {
    let event = fact.event();
    let device_time_us = event
        .gateway_metadata()
        .map(|metadata| metadata.device_timestamp().time().value());
    let (kind, detail, frame) = match event {
        PhysicalGatewayEvent::Capabilities(capabilities) => (
            "Capabilities",
            format!(
                "Classic CAN={} · CAN FD={} · nominal {} bit/s",
                capabilities.supports_classic_can(),
                capabilities.supports_can_fd(),
                capabilities.nominal_bitrate()
            ),
            None,
        ),
        PhysicalGatewayEvent::CanFrameObserved(observed) => {
            let frame = observed.frame();
            (
                "CAN frame observed",
                format!("capture={:?}", observed.capture_point()),
                Some(PhysicalMotorBenchFrame {
                    identifier: frame.identifier().raw(),
                    standard_identifier: frame.identifier().is_standard(),
                    payload: frame.payload().map_or_else(Vec::new, ToOwned::to_owned),
                }),
            )
        }
        PhysicalGatewayEvent::DataLoss(loss) => (
            "Gateway data loss",
            format!(
                "{:?}: {:?} {}",
                loss.reason(),
                loss.quantity(),
                loss.counted_unit()
            ),
            None,
        ),
        _ => (
            "Other physical fact",
            "not used by the fixed development fixture".to_owned(),
            None,
        ),
    };
    PhysicalMotorBenchFact {
        append_sequence: fact.append_sequence().value(),
        device_time_us,
        kind,
        detail,
        frame,
    }
}
