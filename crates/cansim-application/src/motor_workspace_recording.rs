//! Finite, synchronous recording composition. Host adapters must not execute
//! this storage work under a latency-sensitive shared-owner request lock.

use cansim_core::{
    CanEndpointId, CanFrame, RecordingId, VirtualActorId, VirtualCanSession,
    VirtualRecordingCapacity, VirtualTransmitResult,
};
use cansim_motor_target_v1::{MotorTargetScenario, MotorTargetScenarioError};
use cansim_recording_local::{
    LocalRecordingFinalization, LocalVirtualRecording, VirtualCaptureProfile,
};
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

#[derive(Debug)]
pub(super) struct MotorRecording {
    writer: LocalVirtualRecording,
    failure: Option<String>,
    finalized: bool,
    pub(super) progress: Arc<AtomicU64>,
    pub(super) finalized_fact_count: Option<u64>,
}

impl MotorRecording {
    pub fn prepare(
        scenario: &mut MotorTargetScenario,
        directory: &Path,
        id: RecordingId,
        before_initial_drain: impl FnOnce(&Path),
    ) -> Result<Self, String> {
        Self::prepare_with_progress(
            scenario,
            directory,
            id,
            before_initial_drain,
            Arc::new(AtomicU64::new(0)),
        )
    }

    pub fn prepare_with_progress(
        scenario: &mut MotorTargetScenario,
        directory: &Path,
        id: RecordingId,
        before_initial_drain: impl FnOnce(&Path),
        progress: Arc<AtomicU64>,
    ) -> Result<Self, String> {
        let mut writer = scenario.with_recording_session(|session| {
            LocalVirtualRecording::create(
                session,
                directory,
                id,
                VirtualCaptureProfile::MotorTargetV1,
                // Only one emission is pending: each callback drains before
                // the scheduler proceeds. These are queue units, not file bytes.
                VirtualRecordingCapacity::new(32, 8192).expect("fixed finite capacity"),
            )
            .map_err(|error| error.to_string())
        })?;
        before_initial_drain(directory);
        let written = scenario
            .with_recording_session(|session| writer.drain(session))
            .map_err(|error| error.to_string())?;
        progress.store(written as u64, Ordering::Release);
        Ok(Self {
            writer,
            failure: None,
            finalized: false,
            progress,
            finalized_fact_count: None,
        })
    }

    pub fn fail(&mut self, message: String) {
        if self.failure.is_none() {
            self.failure = Some(message);
        }
    }

    pub fn emit(
        &mut self,
        session: &mut VirtualCanSession,
        endpoint: CanEndpointId,
        sender: VirtualActorId,
        frame: CanFrame,
    ) -> Result<VirtualTransmitResult, MotorTargetScenarioError> {
        if let Some(failure) = &self.failure {
            return Err(MotorTargetScenarioError::Emission(failure.clone()));
        }
        let result = self.writer.transmit(session, endpoint, sender, frame);
        let result = match result {
            Ok(transmitted) => self.writer.drain(session).map(|written| {
                // Definite completed batches only. After a partial failed drain
                // this is a lower bound, not an invented commit percentage.
                self.progress.fetch_add(written as u64, Ordering::AcqRel);
                transmitted
            }),
            Err(error) => Err(error),
        };
        result.map_err(|error| {
            let message = error.to_string();
            self.fail(message.clone());
            MotorTargetScenarioError::Emission(message)
        })
    }

    pub fn save(
        &mut self,
        scenario: &mut MotorTargetScenario,
    ) -> Result<LocalRecordingFinalization, String> {
        if let Some(failure) = &self.failure {
            return Err(format!("recording failed; clean Save refused: {failure}"));
        }
        if self.finalized {
            return Err("recording is already saved".into());
        }
        let result = scenario
            .with_recording_session(|session| self.writer.finalize(session))
            .map_err(|error| error.to_string());
        match result {
            Ok(receipt) => {
                self.finalized = true;
                let LocalRecordingFinalization::FileSyncAllSucceeded { fact_count, .. } = receipt;
                self.finalized_fact_count = Some(fact_count);
                Ok(receipt)
            }
            Err(message) => {
                // Even a definite rejection is not implicitly retried by Save.
                self.fail(message.clone());
                Err(message)
            }
        }
    }

    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
}
