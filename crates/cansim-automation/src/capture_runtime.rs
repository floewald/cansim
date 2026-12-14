//! Shared native/MCP DTOs and physical capture operations. Never holds host approval.
use cansim_application::*;
use cansim_physical::{
    gateway_capture_admission_v3::CaptureAdmissionKindV3,
    gateway_evidence_payload_v3::EvidenceBodyV3,
    session_v3_recording::{RxSessionV3ArchiveOrigin, RxSessionV3ArchiveSource},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json, value::RawValue};
use std::{path::PathBuf, time::Duration};

#[derive(Clone)]
pub struct CaptureApi {
    client: CaptureWorkspaceClient,
    archive_directory: PathBuf,
    origin: RxSessionV3ArchiveOrigin,
    recordings: crate::CaptureRecordingJobs,
    #[cfg(test)]
    pub(crate) before_start: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureScopeDto {
    pub instance: String,
    pub revision: String,
    pub grant_epoch: String,
}
impl CaptureScopeDto {
    pub fn scope(&self) -> Result<CaptureScope, String> {
        Ok(CaptureScope {
            instance: number(&self.instance)?,
            revision: number(&self.revision)?,
            grant_epoch: number(&self.grant_epoch)?,
        })
    }
}
impl From<CaptureScope> for CaptureScopeDto {
    fn from(s: CaptureScope) -> Self {
        Self {
            instance: s.instance.to_string(),
            revision: s.revision.to_string(),
            grant_epoch: s.grant_epoch.to_string(),
        }
    }
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureTargetDto {
    pub network: String,
    pub provider: String,
    pub endpoint: String,
    pub channel: u8,
    pub nominal_bitrate_bps: u32,
    pub data_bitrate_bps: Option<u32>,
}
impl CaptureTargetDto {
    fn binding(&self) -> Result<CanChannelBinding, String> {
        let result = if let Some(data) = self.data_bitrate_bps {
            CanChannelBinding::new_fd(
                &self.network,
                &self.provider,
                &self.endpoint,
                self.channel,
                self.nominal_bitrate_bps,
                data,
            )
        } else {
            CanChannelBinding::new(
                &self.network,
                &self.provider,
                &self.endpoint,
                self.channel,
                self.nominal_bitrate_bps,
            )
        };
        result.map_err(|e| e.to_string())
    }
}
impl From<&CanChannelBinding> for CaptureTargetDto {
    fn from(b: &CanChannelBinding) -> Self {
        Self {
            network: b.network().into(),
            provider: b.provider_key().into(),
            endpoint: b.endpoint().into(),
            channel: b.channel(),
            nominal_bitrate_bps: b.nominal_bitrate_bps(),
            data_bitrate_bps: b.data_bitrate_bps(),
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start {
    scope: CaptureScopeDto,
    target: CaptureTargetDto,
    attempt: String,
    lifetime_ms: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordedStart {
    scope: CaptureScopeDto,
    target: CaptureTargetDto,
    attempt: String,
    lifetime_ms: u64,
    max_bytes: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Attempt {
    scope: CaptureScopeDto,
    attempt: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cursor {
    session: String,
    next: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    scope: CaptureScopeDto,
    attempt: String,
    cursor: Option<Cursor>,
    limit: usize,
}
fn number(s: &str) -> Result<u64, String> {
    if s.is_empty() || s.len() > 20 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err("expected an unsigned decimal identity".into());
    }
    s.parse().map_err(|_| "identity out of range".into())
}
fn parse<T: serde::de::DeserializeOwned>(raw: &RawValue) -> Result<T, String> {
    serde_json::from_str(raw.get()).map_err(|e| e.to_string())
}
pub fn capture_definition_json(d: &CaptureWorkspaceDefinition) -> Value {
    json!({"id":d.id(),"name":d.name(),"target":CaptureTargetDto::from(d.target()),"policy":d.policy().key()})
}
pub fn capture_snapshot_json(s: &CaptureWorkspaceSnapshot) -> Value {
    json!({"api_version":1,"scope":CaptureScopeDto::from(s.scope),"definition":s.definition.as_ref().map(capture_definition_json),
        "grant":match s.grant { CaptureGrantState::Disabled=>"disabled",CaptureGrantState::Enabled=>"enabled",CaptureGrantState::Consumed=>"consumed",CaptureGrantState::Revoked=>"revoked",CaptureGrantState::Faulted=>"faulted" },
        "next_attempt":s.next_attempt.to_string(),
        "fault":s.fault.as_ref().map(|f|json!({"attempt":f.attempt.to_string(),"scope":CaptureScopeDto::from(f.scope),"definition":capture_definition_json(&f.definition),"message":f.message})),
        "attempt":s.attempt.as_ref().map(|a|json!({"attempt":a.attempt.to_string(),"scope":CaptureScopeDto::from(a.scope),"definition":capture_definition_json(&a.definition),
            "source":{"session":a.source.session.to_string(),"phase":a.source.phase.map(|v|format!("{v:?}")),"frames":a.source.frames.to_string(),"records":a.source.records,"first_record":a.source.first_record,"closed":a.source.closed,"first_fault":a.source.first_fault,"reason":a.source.reason.map(|v|format!("{v:?}"))},
            "recording":a.source.recording.as_ref().map(|r|json!({"submitted":r.submitted.to_string(),"acknowledged":r.acknowledged.to_string(),"accepting":r.accepting,"finished":r.finished,"closed":r.closed,"first_failure":r.first_failure,"limit_reached":r.limit_reached})),
            "collected":a.collected,"stop_confirmed":a.stop_confirmed,"export":a.export.as_ref().map(|e|match e {RxSessionV3ExportStatus::Writing=>json!({"state":"writing"}),RxSessionV3ExportStatus::Complete=>json!({"state":"complete"}),RxSessionV3ExportStatus::Failed(e)=>json!({"state":"failed","error":e})})})),
        "limits":{"lifetime_ms":[1,30000],"recorded_lifetime_ms":[1,s.recorded_lifetime_limit.as_millis() as u64],"recording_bytes":[4096,4294967296u64],"retained_attempts":1,"page_records":32},
        "authority":"Receive capture only; no application TX, reset, flash or automatic retry. A request or resource close is not confirmed device Stop."})
}
pub(crate) fn record_json(r: &RxSessionV3Record) -> Value {
    match r {
        RxSessionV3Record::Read { at, bytes } => {
            json!({"kind":"read","host_time_us":at.value().to_string(),"bytes":bytes})
        }
        RxSessionV3Record::Write {
            at,
            finished_at,
            bytes,
            outcome,
        } => {
            json!({"kind":"write","host_time_us":at.value().to_string(),"finished_host_time_us":finished_at.map(|a|a.value().to_string()),"bytes":bytes,"outcome":format!("{outcome:?}")})
        }
        RxSessionV3Record::ReadError { at, detail } => {
            json!({"kind":"read_error","host_time_us":at.value().to_string(),"detail":detail})
        }
        RxSessionV3Record::Framing {
            at,
            error,
            bootstrap,
        } => {
            json!({"kind":"framing","host_time_us":at.value().to_string(),"error":format!("{error:?}"),"bootstrap":bootstrap})
        }
        RxSessionV3Record::Unadmitted { at, packet } => {
            json!({"kind":"unadmitted","host_time_us":at.value().to_string(),"packet":format!("{packet:?}")})
        }
        RxSessionV3Record::Admission(a) => {
            let mut result = json!({"kind":"admission","host_time_us":a.received_at.value().to_string(),"classification":format!("{:?}",a.classification),"packet":format!("{:?}",a.packet)});
            if let CaptureAdmissionKindV3::Evidence { value, concern } = &a.classification {
                result["metadata"] = json!({"boot":value.metadata.identity.boot.to_string(),"capture_epoch":value.metadata.identity.capture_epoch.to_string(),"nonce":value.metadata.identity.nonce,"configuration":value.metadata.configuration.to_string(),"stream_sequence":value.metadata.stream_sequence.to_string(),"device_time_us":value.metadata.device_time_us.to_string(),"clock":"device software observation, not wire time"});
                result["concern"] = json!(concern.map(|v| format!("{v:?}")));
                result["admitted"] = json!(concern.is_none());
                if let EvidenceBodyV3::Frame {
                    capture_point,
                    frame,
                } = &value.body
                {
                    result["frame"] = crate::projection::frame(frame);
                    result["capture_point"] = json!(format!("{capture_point:?}"));
                }
            }
            result
        }
    }
}
impl CaptureApi {
    pub fn new(
        client: CaptureWorkspaceClient,
        root: PathBuf,
        origin: RxSessionV3ArchiveOrigin,
    ) -> Result<Self, String> {
        if !root.is_absolute() {
            return Err("capture archive root must be host-selected absolute path".into());
        }
        let mut nonce = [0; 16];
        getrandom::fill(&mut nonce).map_err(|_| "capture archive identity unavailable")?;
        let id = nonce.iter().map(|b| format!("{b:02x}")).collect::<String>();
        Ok(Self {
            client,
            recordings: crate::CaptureRecordingJobs::new(root.clone())?,
            archive_directory: root.join(id),
            origin,
            #[cfg(test)]
            before_start: None,
        })
    }
    pub fn connection(&self) -> Result<Self, String> {
        Ok(Self {
            client: self.client.connection()?,
            ..self.clone()
        })
    }
    pub fn revoke(&self) -> Result<(), String> {
        self.client.revoke()
    }
    pub fn snapshot(&self) -> Result<Value, String> {
        let s = self.client.snapshot()?;
        let mut value = capture_snapshot_json(&s);
        value["recording_job"] = json!(self.recordings.latest()?);
        if let Some(a) = s.attempt {
            if a.source.recording.is_some() {
                value["attempt"]["archive_path"] =
                    json!(self.stream_path(a.scope.instance, a.attempt));
            } else if a.export.is_some() {
                value["attempt"]["archive_path"] = json!(self.path(a.scope.instance, a.attempt));
            }
        }
        Ok(value)
    }
    fn path(&self, instance: u64, attempt: u64) -> PathBuf {
        self.archive_directory
            .join(format!("capture-{instance}-{attempt}.csrx"))
    }
    fn stream_path(&self, instance: u64, attempt: u64) -> PathBuf {
        self.archive_directory
            .join(format!("capture-{instance}-{attempt}.csr3"))
    }
    fn exact(&self, scope: &CaptureScopeDto) -> Result<(), String> {
        if self.client.snapshot()?.scope != scope.scope()? {
            return Err("stale capture workspace or grant scope".into());
        }
        Ok(())
    }
    pub fn call(&self, name: &str, raw: &RawValue) -> Result<Value, String> {
        match name {
            "cansim_capture_status" => {
                parse::<crate::Empty>(raw)?;
                self.snapshot()
            }
            "cansim_capture_recordings" => {
                parse::<crate::Empty>(raw)?;
                self.client.snapshot()?;
                self.recordings.list()
            }
            "cansim_capture_recording_page" => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Query {
                    recording_id: String,
                    start: u64,
                    limit: usize,
                }
                let q: Query = parse(raw)?;
                self.client.snapshot()?;
                self.recordings.page(&q.recording_id, q.start, q.limit)
            }
            "cansim_capture_recording_job" => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Query {
                    job_id: String,
                }
                let q: Query = parse(raw)?;
                self.client.snapshot()?;
                self.recordings.job(&q.job_id)
            }
            "cansim_capture_start" => {
                let v: Start = parse(raw)?;
                #[cfg(test)]
                if let Some(gate) = &self.before_start {
                    gate();
                }
                self.client.start(CaptureStartRequest {
                    scope: v.scope.scope()?,
                    target: v.target.binding()?,
                    attempt: number(&v.attempt)?,
                    lifetime: Duration::from_millis(v.lifetime_ms),
                })?;
                self.snapshot()
            }
            "cansim_capture_start_recorded" => {
                let v: RecordedStart = parse(raw)?;
                let scope = v.scope.scope()?;
                let attempt = number(&v.attempt)?;
                let target = v.target.binding()?;
                let mut run_id = [0; 16];
                getrandom::fill(&mut run_id)
                    .map_err(|_| "capture recording identity unavailable")?;
                let recording = RxSessionV3RecordingOptions {
                    path: self.stream_path(scope.instance, attempt),
                    source: RxSessionV3ArchiveSource {
                        origin: self.origin,
                        adapter: 1,
                        channel: target.channel(),
                    },
                    max_bytes: v.max_bytes,
                    run_id,
                };
                #[cfg(test)]
                if let Some(gate) = &self.before_start {
                    gate();
                }
                self.client.start_recorded(
                    CaptureStartRequest {
                        scope,
                        target,
                        attempt,
                        lifetime: Duration::from_millis(v.lifetime_ms),
                    },
                    recording,
                )?;
                self.snapshot()
            }
            "cansim_capture_page" => {
                let v: Page = parse(raw)?;
                self.exact(&v.scope)?;
                if !(1..=32).contains(&v.limit) {
                    return Err("capture page limit must be 1..32".into());
                }
                let cursor = v
                    .cursor
                    .map(|c| {
                        Ok::<_, String>(RxSessionV3LiveCursor {
                            session: number(&c.session)?,
                            next: c.next,
                        })
                    })
                    .transpose()?;
                let page = self.client.page(number(&v.attempt)?, cursor, v.limit)?;
                Ok(
                    json!({"scope":v.scope,"attempt":v.attempt,"records":page.records.iter().map(|r|record_json(r)).collect::<Vec<_>>(),"next":{"session":page.next.session.to_string(),"next":page.next.next}}),
                )
            }
            "cansim_capture_stop" | "cansim_capture_export" | "cansim_capture_release" => {
                let v: Attempt = parse(raw)?;
                let scope = v.scope.scope()?;
                let attempt = number(&v.attempt)?;
                self.exact(&v.scope)?;
                match name {
                    "cansim_capture_stop" => {
                        self.client.stop(scope, attempt)?;
                    }
                    "cansim_capture_release" => {
                        self.client.release(attempt)?;
                    }
                    _ => {
                        let snapshot = self.client.snapshot()?;
                        let a = snapshot
                            .attempt
                            .filter(|a| a.attempt == attempt)
                            .ok_or("unknown retained capture attempt")?;
                        let path = self.path(a.scope.instance, attempt);
                        let source = RxSessionV3ArchiveSource {
                            origin: self.origin,
                            adapter: 1,
                            channel: a.definition.target().channel(),
                        };
                        self.client.export_with(attempt, move |receipt| {
                            std::fs::create_dir_all(
                                path.parent().ok_or("archive parent unavailable")?,
                            )
                            .map_err(|e| e.to_string())?;
                            save_rx_session_v3_archive(path, source, &receipt)
                                .map_err(|e| e.to_string())
                        })?;
                    }
                };
                self.snapshot()
            }
            _ => Err("unsupported capture operation".into()),
        }
    }
}
