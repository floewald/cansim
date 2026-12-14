#![forbid(unsafe_code)]

//! Local stdio adapter for shared application services. Virtual-only by default;
//! an explicitly attached capture profile exposes finite, host-approved receive
//! and managed receipt export, never arbitrary device or filesystem access.

mod configured_runtime;
pub use configured_runtime::ConfiguredOwner;
mod capture_runtime;
mod workflow_guide;
pub use capture_runtime::{
    CaptureApi, CaptureScopeDto, CaptureTargetDto, capture_definition_json, capture_snapshot_json,
};
mod capture_workspace;
pub use capture_workspace::inspect_capture_workspace_json;
mod bridge;
mod jira_ticket;
pub use jira_ticket::{jira_owned_example, jira_ticket_prepare};
mod local_ticket;
mod owner;
mod projection;
pub use local_ticket::{local_ticket_batch_json, local_ticket_report_json};
mod protocol;
mod tools;
pub use bridge::{BridgeInfo, DesktopBridge, DesktopClient};
pub use owner::DesktopOwner;

fn watch_source_json(source: &cansim_application::MotorWorkspaceObservation) -> serde_json::Value {
    use cansim_core::{CanCapturePoint, CanObservationProvenance};
    let observed = &source.observation;
    json!({"sequence":source.sequence.to_string(),"at_ns":source.at_ns.to_string(),
        "endpoint":observed.endpoint().value().to_string(),"frame":projection::frame(observed.frame()),
        "capture_point":match observed.capture_point(){CanCapturePoint::VirtualBusMonitor=>"virtual_bus_monitor",CanCapturePoint::AdapterBusCapture=>"adapter_bus_capture",CanCapturePoint::AdapterLocalTxEcho=>"adapter_local_tx_echo"},
        "provenance":match observed.provenance(){CanObservationProvenance::VirtualActor(actor)=>json!({"kind":"virtual_actor","id":actor.value().to_string()}),CanObservationProvenance::Adapter(adapter)=>json!({"kind":"adapter","id":adapter.value().to_string()})},
        "caused_by_tx":observed.caused_by_tx().map(|id|id.value().to_string())})
}

/// Shared desktop/MCP view of one revision-guarded passive signal catalogue.
#[must_use]
pub fn virtual_arxml_watch_json(
    value: &cansim_application::ArxmlWatchProjection,
) -> serde_json::Value {
    json!({"api_version":1,"instance_id":value.instance_id,"session_token":format!("{}:{}",value.instance_id,value.session_token),
        "session_revision":value.session_revision.to_string(),"selection_revision":value.selection_revision.to_string(),
        "definition_digest":value.definition_digest,"channel_path":value.channel_path,"virtual_time_ns":value.virtual_time_ns.to_string(),"omitted_observations":value.omitted_observations.to_string(),
        "items":value.items.iter().map(|item| {
            let sample=item.sample.as_ref().map(|sample| {
                let mut data=watch_source_json(&sample.source);
                data["raw_value"]=json!(sample.sample.raw_value().to_string());
                data["enum_label"]=json!(sample.sample.enum_label());
                data["physical_value"]=json!(sample.sample.physical_value().map(|v|json!({"numerator":v.numerator().to_string(),"denominator":v.denominator().to_string(),"display":v.display(),"unit":v.unit()})));
                data
            });
            let rejected=item.later_rejection.as_ref().map(|rejection| {
                let mut data=watch_source_json(&rejection.source);
                data["reason"]=json!(format!("{:?}",rejection.reason));
                data
            });
            json!({"identifier":item.identifier,"frame_form":projection::form(item.frame_form),"message_name":item.message_name,"signal_name":item.signal_name,"sample":sample,"later_rejection":rejected})
        }).collect::<Vec<_>>(),
        "scope":"Most recent successfully decoded sample within retained observations; later rejected frames are separate and do not update the value. No declared validity, freshness or physical claim."})
}

/// Protocol-specific original facts projected in actual shared-scheduler order.
#[must_use]
pub fn virtual_can_lin_report_json(
    report: &cansim_application::VirtualCanLinReport,
) -> serde_json::Value {
    use cansim_application::{LinFact, LinParticipant, MixedVirtualFact};
    use cansim_core::{CanCapturePoint, CanObservationProvenance, ErrorStateIndicator};
    let events = report.events.iter().map(|event| {
        let mut value = json!({"event_order":event.event_order.to_string(),"dispatch_order":event.dispatch_order.map(|id|id.to_string()),
            "at_ns":event.at_ns.to_string(),"network_id":event.network_id,"source_participant":event.source_participant,"source_port":event.source_port});
        match &event.fact {
            MixedVirtualFact::Can {sequence,observation} => {
                let frame = observation.frame();
                value["protocol"] = json!("can"); value["sequence"] = json!(sequence.to_string());
                value["endpoint"] = json!(observation.endpoint().value().to_string());
                value["capture_point"] = json!(match observation.capture_point(){CanCapturePoint::VirtualBusMonitor=>"virtual_bus_monitor",CanCapturePoint::AdapterBusCapture=>"adapter_bus_capture",CanCapturePoint::AdapterLocalTxEcho=>"adapter_local_tx_echo"});
                value["provenance"] = match observation.provenance(){CanObservationProvenance::VirtualActor(actor)=>json!({"kind":"virtual_actor","id":actor.value().to_string()}),CanObservationProvenance::Adapter(adapter)=>json!({"kind":"adapter","id":adapter.value().to_string()})};
                value["caused_by_tx"] = json!(observation.caused_by_tx().map(|id|id.value().to_string()));
                value["frame"] = json!({"identifier":frame.identifier().raw(),"identifier_format":if frame.identifier().is_extended(){"extended"}else{"standard"},
                    "frame_form":match frame.form(){cansim_core::CanFrameForm::ClassicData=>"classic_data",cansim_core::CanFrameForm::ClassicRemote=>"classic_remote",cansim_core::CanFrameForm::FdData=>"fd_data"},
                    "dlc":frame.data_length_code(),"data":frame.payload(),"fd_flags":frame.fd_flags().map(|f|json!({"bit_rate_switch":f.bit_rate_switch(),"error_state_indicator":match f.error_state_indicator(){ErrorStateIndicator::ErrorActive=>"error_active",ErrorStateIndicator::ErrorPassive=>"error_passive"}}))});
            }
            MixedVirtualFact::Lin {event} => {
                value["protocol"] = json!("lin"); value["sequence"] = json!(event.sequence.to_string());
                match &event.fact {
                    LinFact::Header {identifier,protected_id} => {value["kind"]=json!("header");value["identifier"]=json!(identifier.value());value["protected_identifier"]=json!(protected_id.byte());value["break"]=json!("symbolic");value["sync_byte"]=json!(85);}
                    LinFact::Response {header_sequence,responder,payload,checksum} => {value["kind"]=json!("response");value["header_sequence"]=json!(header_sequence.to_string());value["responder"]=json!(match responder {LinParticipant::Responder=>"lin_responder"});value["data"]=json!(payload);value["checksum"]=json!(checksum);}
                }
            }
        }
        value
    }).collect::<Vec<_>>();
    json!({"api_version":1,"ownership":"isolated_can_lin_demo","profiles":{"can":"motor-target-v1","lin":"lin-unconditional-enhanced-v1"},
        "virtual_time_ns":report.at_ns.to_string(),"motor":{"target_ticks":report.target_ticks,"position_ticks":report.position_ticks},"events":events,
        "evidence":"One 50 ms logical virtual scheduler, typed CAN observations and LIN header/response events. No forwarding, recording, LDF, physical bus or wire timing."})
}

/// The same bounded original FD fact and passive interpretation for desktop and MCP.
#[must_use]
pub fn virtual_fd_arxml_report_json(
    report: &cansim_application::VirtualFdArxmlReport,
) -> serde_json::Value {
    use cansim_application::FrameDecodeOutcome;
    use cansim_core::{CanCapturePoint, CanObservationProvenance, ErrorStateIndicator};
    let observation = &report.observation;
    let frame = observation.frame();
    let flags = frame.fd_flags();
    let decode = match &report.decode {
        FrameDecodeOutcome::NoMatchingMessage => json!({"kind":"no_match"}),
        FrameDecodeOutcome::Rejected {
            message_name,
            reason,
        } => json!({"kind":"rejected","message_name":message_name,"reason":format!("{reason:?}")}),
        FrameDecodeOutcome::Decoded(message) => {
            json!({"kind":"decoded","message_name":message.message_name(),"samples":message.samples().iter().map(|sample|json!({
            "signal_name":sample.signal_name(),"raw_value":sample.raw_value().to_string(),"label":sample.enum_label(),
            "physical_value":sample.physical_value().map(|value|json!({"numerator":value.numerator().to_string(),"denominator":value.denominator().to_string(),"display":value.display(),"unit":value.unit()}))
        })).collect::<Vec<_>>()})
        }
    };
    json!({"api_version":1,"ownership":"isolated_fd_arxml_demo","network_id":report.network_id,
        "source_participant":report.source_participant,"source_port":report.source_port,
        "definition_digest":report.definition_digest,"channel_path":report.channel_path,
        "sequence":report.sequence.to_string(),"at_ns":report.at_ns.to_string(),
        "endpoint":observation.endpoint().value().to_string(),
        "capture_point":match observation.capture_point(){CanCapturePoint::VirtualBusMonitor=>"virtual_bus_monitor",CanCapturePoint::AdapterBusCapture=>"adapter_bus_capture",CanCapturePoint::AdapterLocalTxEcho=>"adapter_local_tx_echo"},
        "provenance":match observation.provenance(){CanObservationProvenance::VirtualActor(actor)=>json!({"kind":"virtual_actor","id":actor.value().to_string()}),CanObservationProvenance::Adapter(adapter)=>json!({"kind":"adapter","id":adapter.value().to_string()})},
        "caused_by_tx":observation.caused_by_tx().map(|id|id.value().to_string()),
        "frame":{"identifier":frame.identifier().raw(),"identifier_format":if frame.identifier().is_extended(){"extended"}else{"standard"},
            "frame_form":match frame.form(){cansim_core::CanFrameForm::ClassicData=>"classic_data",cansim_core::CanFrameForm::ClassicRemote=>"classic_remote",cansim_core::CanFrameForm::FdData=>"fd_data"},
            "dlc":frame.data_length_code(),"data":frame.payload(),"bit_rate_switch":flags.map(|v|v.bit_rate_switch()),
            "error_state_indicator":flags.map(|v|match v.error_state_indicator(){ErrorStateIndicator::ErrorActive=>"error_active",ErrorStateIndicator::ErrorPassive=>"error_passive"})},
        "decode":decode,
        "evidence":"One isolated, unrecorded virtual CAN FD observation and a separate owned ARXML interpretation. No physical bus, ECU, wire timing or generic FD support."})
}

/// Shared desktop/MCP projection of typed, standalone virtual LIN facts.
#[must_use]
pub fn virtual_lin_demo_json(report: &cansim_application::VirtualLinReport) -> serde_json::Value {
    use cansim_application::{LinFact, LinParticipant};
    serde_json::json!({
        "api_version":1,"ownership":"isolated_lin_demo","profile":report.profile,"network_id":report.network_id,
        "period_ms":report.period_ms,"at_ns":report.at_ns.to_string(),
        "events":report.events.iter().map(|event| match &event.fact {
            LinFact::Header {identifier,protected_id} => serde_json::json!({
                "kind":"header","sequence":event.sequence.to_string(),"at_ns":event.at.as_nanos().to_string(),
                "participant":"lin_controller","identifier":identifier.value(),"protected_identifier":protected_id.byte(),
                "break":"symbolic","sync_byte":85
            }),
            LinFact::Response {header_sequence,responder,payload,checksum} => serde_json::json!({
                "kind":"response","sequence":event.sequence.to_string(),"at_ns":event.at.as_nanos().to_string(),
                "participant":match responder {LinParticipant::Responder=>"lin_responder"},
                "header_sequence":header_sequence.to_string(),"data":payload,"checksum":checksum
            }),
        }).collect::<Vec<_>>(),
        "evidence":"Logical LIN-only session; same-time ordered events do not model wire duration or a shared CAN clock. No LDF, recording, physical bus or hardware."
    })
}

/// Validate the submitted bench, run its private virtual check and project its
/// original observations identically for Tauri and MCP. No active owner is involved.
pub fn check_servo_bench_network(document: &str) -> Result<Value, String> {
    let bench = cansim_workspace_local::parse_servo_workbench_json(document.as_bytes())?;
    let report = bench.check_network()?;
    Ok(json!({
        "api_version": 1, "ownership": "isolated_bench_check",
        "name": bench.spec().name, "document_sha256": format!("{:x}", Sha256::digest(document.as_bytes())),
        "network": report.network_name, "network_id": report.network_id,
        "clock": "session_virtual_nanoseconds",
        "observations": projection::probe_observations(&report.observations),
        "deliveries": projection::probe_deliveries(&report.deliveries),
        "evidence": "Original virtual CAN observations and per-port mailbox counts from a finite check of the supplied bench document. Each configured publisher sends once. Regular servo measurement, recording and physical CAN are separate operations."
    }))
}

/// Shared desktop/MCP projection of a bounded isolated motor demonstration.
#[must_use]
pub fn virtual_motor_project_report_json(
    report: &cansim_application::VirtualMotorProjectReport,
) -> serde_json::Value {
    let project = &report.project;
    serde_json::json!({
        "api_version": 1,
        "ownership": "isolated_motor_demo",
        "profile": report.profile,
        "status_period_ms": report.status_period_ms,
        "project": {"version": project.version, "project_id": project.project_id,
            "revision": project.revision.to_string(), "name": project.name,
            "networks": project.networks.iter().map(|n| serde_json::json!({"id":n.id,"fd_enabled":n.fd_enabled})).collect::<Vec<_>>(),
            "participants": project.participants.iter().map(|p| serde_json::json!({"id":p.id,"ports":p.ports.iter().map(|port|serde_json::json!({"id":port.id})).collect::<Vec<_>>() })).collect::<Vec<_>>(),
            "connections": project.connections.iter().map(|c| serde_json::json!({"participant_id":c.participant_id,"port_id":c.port_id,"network_id":c.network_id})).collect::<Vec<_>>()},
        "bindings": report.bindings.iter().map(|b| serde_json::json!({"controller_participant":b.controller_participant,"controller_port":b.controller_port,"motor_participant":b.motor_participant,"motor_port":b.motor_port,"target_ticks":b.target_ticks})).collect::<Vec<_>>(),
        "at_ns": report.at_ns.to_string(),
        "motors": report.motors.iter().map(|m| serde_json::json!({"network_id":m.network_id,"motor_participant":m.motor_participant,"position_ticks":m.position_ticks})).collect::<Vec<_>>(),
        "observations": report.observations.iter().map(|o| serde_json::json!({"sequence":o.sequence.to_string(),"at_ns":o.at_ns.to_string(),"network_id":o.network_id,"source_participant":o.source_participant,"source_port":o.source_port,"identifier":o.frame.identifier().raw(),"identifier_format":if o.frame.identifier().is_extended() {"extended"} else {"standard"},"frame_form":match o.frame.form() {cansim_core::CanFrameForm::ClassicData=>"classic_data",cansim_core::CanFrameForm::ClassicRemote=>"classic_remote",cansim_core::CanFrameForm::FdData=>"fd_data"},"data":o.frame.payload()})).collect::<Vec<_>>(),
        "evidence":"Isolated Classic CAN fixture, 100 ms shared virtual time; no recording, physical bus, CAN FD behavior, LIN or wire timing."
    })
}

use cansim_application::{MotorWorkspaceDefinition, VirtualAutomationWorkspace};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json, value::RawValue};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    io::{self, BufRead, Read, Write},
    sync::{Arc, atomic::AtomicBool},
};

pub const MAX_MESSAGE_BYTES: usize = 65536;
pub const MAX_MESSAGES: usize = 4096;
pub const PROTOCOL_VERSION: &str = "2025-11-25";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    jsonrpc: String,
    #[serde(default, deserialize_with = "request_id")]
    id: Option<Value>,
    method: String,
    params: Option<Box<RawValue>>,
}

fn request_id<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Value>, D::Error> {
    // Missing means notification. Explicit null remains an invalid request ID,
    // rather than silently turning a malformed request into a notification.
    Value::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Initialize {
    protocol_version: String,
    capabilities: Value,
    client_info: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolCall {
    name: String,
    #[serde(default = "empty_raw")]
    arguments: Box<RawValue>,
}
fn empty_raw() -> Box<RawValue> {
    RawValue::from_string("{}".into()).expect("literal")
}
fn params<T: DeserializeOwned>(raw: Option<&RawValue>) -> Result<T, String> {
    serde_json::from_str(raw.map_or("{}", RawValue::get)).map_err(|e| e.to_string())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

/// Single serialized connection. Instance identity separates old-process tokens
/// without pretending that an opaque token authenticates a hostile local peer.
pub struct McpServer {
    pub(crate) backend: Backend,
    pub(crate) allow_control: bool,
    pub(crate) capture: Option<CaptureApi>,
    pub(crate) configured: Option<ConfiguredOwner>,
    pub(crate) allow_physical_capture: bool,
    pub(crate) instance: String,
    initialized: bool,
    ready: bool,
    seen_ids: HashSet<String>,
    messages: usize,
}

pub(crate) enum Backend {
    Standalone(Box<VirtualAutomationWorkspace>),
    Shared {
        owner: DesktopOwner,
        lease: Arc<AtomicBool>,
    },
    Desktop(DesktopClient),
}

impl McpServer {
    #[must_use]
    pub fn new(definition: MotorWorkspaceDefinition, allow_control: bool) -> Self {
        let owner = VirtualAutomationWorkspace::new(definition, allow_control);
        let instance = owner.inspect().expect("new standalone owner").instance_id;
        Self::from_backend(
            Backend::Standalone(Box::new(owner)),
            allow_control,
            instance,
        )
    }

    /// A revocable adapter for the desktop's exact application owner. Disable
    /// synchronizes its lease change with this mutex; tools recheck under lock.
    pub fn shared(
        owner: impl Into<DesktopOwner>,
        lease: Arc<AtomicBool>,
        allow_control: bool,
    ) -> Result<Self, String> {
        let owner = owner.into();
        let instance = owner.access(&lease, |guard| Ok(guard.instance_id().to_owned()))?;
        Ok(Self::from_backend(
            Backend::Shared { owner, lease },
            allow_control,
            instance,
        ))
    }

    /// Attach only to an explicitly enabled desktop. Failure never creates an
    /// independent engine, and a client flag cannot widen desktop permission.
    pub fn attach(endpoint: &str, token: &str, allow_control: bool) -> Result<Self, String> {
        Self::attach_with_capture(endpoint, token, allow_control, false)
    }
    pub fn attach_with_capture(
        endpoint: &str,
        token: &str,
        allow_control: bool,
        allow_physical_capture: bool,
    ) -> Result<Self, String> {
        let client = DesktopClient::connect(endpoint, token)?;
        let instance = client.info().instance_id.clone();
        let allow_control = allow_control && client.info().allow_control;
        let allow_physical_capture = allow_physical_capture && client.info().allow_physical_capture;
        let mut server = Self::from_backend(Backend::Desktop(client), allow_control, instance);
        server.allow_physical_capture = allow_physical_capture;
        Ok(server)
    }

    fn from_backend(backend: Backend, allow_control: bool, instance: String) -> Self {
        Self {
            backend,
            allow_control,
            capture: None,
            configured: None,
            allow_physical_capture: false,
            instance,
            initialized: false,
            ready: false,
            seen_ids: HashSet::new(),
            messages: 0,
        }
    }

    /// A notification never invokes a tool. Validation keeps raw argument JSON
    /// until its strict typed parser, preserving duplicate-field rejection.
    pub fn handle_line(&mut self, bytes: &[u8]) -> Option<Value> {
        self.messages = self.messages.saturating_add(1);
        if bytes.len() > MAX_MESSAGE_BYTES || self.messages > MAX_MESSAGES {
            return Some(error(
                Value::Null,
                -32000,
                "connection message/size limit exceeded",
            ));
        }
        let request: Request = match serde_json::from_slice(bytes) {
            Ok(value) => value,
            Err(_) => {
                let code = if serde_json::from_slice::<Box<RawValue>>(bytes).is_ok() {
                    -32600
                } else {
                    -32700
                };
                return Some(error(Value::Null, code, "invalid JSON-RPC message"));
            }
        };
        let id = request.id.clone().unwrap_or(Value::Null);
        if request.jsonrpc != "2.0" || request.method.len() > 128 {
            return Some(error(id, -32600, "invalid JSON-RPC request"));
        }
        if request.id.is_none() {
            if request.method == "notifications/initialized"
                && self.initialized
                && params::<Empty>(request.params.as_deref()).is_ok()
            {
                self.ready = true;
            }
            // There is no pending asynchronous task. Cancellation cannot undo
            // a completed synchronous call and must not advance the simulation.
            return None;
        }
        if !(id.as_str().is_some_and(|s| s.len() <= 128)
            || id.as_i64().is_some()
            || id.as_u64().is_some())
        {
            return Some(error(
                Value::Null,
                -32600,
                "id must be a bounded string or integer",
            ));
        }
        if !self.seen_ids.insert(id.to_string()) {
            return Some(error(
                id,
                -32600,
                "request id reused; no automatic command retry",
            ));
        }
        let modern = match protocol::is_modern(request.params.as_deref()) {
            Ok(value) => value,
            Err(protocol::MetadataError::Invalid(message)) => {
                return Some(error(id, -32602, &message));
            }
            Err(protocol::MetadataError::Unsupported(requested)) => {
                return Some(json!({"jsonrpc":"2.0","id":id,"error":{
                    "code":-32022,"message":"Unsupported protocol version",
                    "data":{"requested":requested,"supported":[protocol::MODERN_VERSION,PROTOCOL_VERSION]}
                }}));
            }
        };
        let result = if modern {
            self.dispatch_modern(&request).map(protocol::complete)
        } else {
            self.dispatch(&request)
        };
        Some(match result {
            Ok(value) => json!({"jsonrpc":"2.0","id":id,"result":value}),
            Err((code, message)) => error(id, code, &message),
        })
    }

    fn dispatch_modern(&mut self, request: &Request) -> Result<Value, (i32, String)> {
        let invalid = |message| (-32602, message);
        match request.method.as_str() {
            "server/discover" => {
                params::<protocol::ModernEmpty>(request.params.as_deref()).map_err(invalid)?;
                Ok(json!({
                    "supportedVersions":[protocol::MODERN_VERSION,PROTOCOL_VERSION],
                    "capabilities":{"tools":{"listChanged":false}},
                    "ttlMs":0,"cacheScope":"private",
                    "instructions":self.instructions()
                }))
            }
            "tools/list" => {
                params::<protocol::ModernEmpty>(request.params.as_deref()).map_err(invalid)?;
                Ok(json!({"tools":self.tool_catalogue(),"ttlMs":0,"cacheScope":"private"}))
            }
            "tools/call" => {
                let call: protocol::ModernToolCall =
                    params(request.params.as_deref()).map_err(invalid)?;
                self.call_tool(&call.name, &call.arguments).map_err(invalid)
            }
            _ => Err((-32601, "method unavailable".into())),
        }
    }

    fn instructions(&self) -> &'static str {
        if self.has_capture() {
            "Cansim API v1. Read cansim_workflow_guide for bundled workflows and examples. Shared desktop virtual and optional finite physical capture workspace. Capture tools require separate host capability, client --allow-physical-capture and current operator-reviewed workspace grant. Never self-enable, reset, flash or retry a lost request. Inspect exact capture scope/target/ordinal; Start admission is not Ready, Stop request is not confirmation, export is separate. EOF leaves admitted work intact; revocation prevents new admission. No application TX or arbitrary filesystem paths."
        } else if self.recording_jobs() {
            "Cansim API v1. Read cansim_workflow_guide for bundled workflows and examples. Shared desktop virtual workspace with bounded Cansim application jobs, not MCP tasks. Inspect exact session/revision before mutation. A running job is admission, not completion; poll its ID and never retry blindly. Busy refuses competing mutation including Stop; Stop cannot preempt storage writes. Only host-owned recording/inspection IDs, no paths. Revocation blocks new admission; admitted jobs and desktop runs survive client EOF. No physical authority or runtime Python."
        } else if matches!(self.backend, Backend::Standalone(_)) {
            "Cansim API v1. Read cansim_workflow_guide for bundled workflows and examples. Separate finite virtual session, not the desktop owner. Read capabilities first. Never infer physical authority. No runtime Python, file access, recording save, tasks or real-time pacing. Use unique IDs; never automatically retry mutations."
        } else {
            "Cansim API v1. Read cansim_workflow_guide for bundled workflows and examples. Shared desktop virtual workspace; inspect current instance/session/revision before mutation. Every mutation requires exact expected_revision. Desktop exit/revocation ends access; EOF leaves its run intact. No fallback engine, physical authority, Python execution, file tools, recording save or real-time pacing. Never retry a lost mutation; inspect instead."
        }
    }

    fn dispatch(&mut self, request: &Request) -> Result<Value, (i32, String)> {
        let invalid = |message| (-32602, message);
        if request.method == "ping" {
            params::<Empty>(request.params.as_deref()).map_err(invalid)?;
            return Ok(json!({}));
        }
        if request.method == "initialize" {
            if self.initialized {
                return Err((-32600, "already initialized".into()));
            }
            let input: Initialize = params(request.params.as_deref()).map_err(invalid)?;
            if input.protocol_version.len() > 32
                || !input.capabilities.is_object()
                || !input.client_info["name"].is_string()
                || !input.client_info["version"].is_string()
            {
                return Err(invalid("invalid initialization metadata".into()));
            }
            self.initialized = true;
            return Ok(json!({
                "protocolVersion":PROTOCOL_VERSION, "capabilities":{"tools":{"listChanged":false}},
                "serverInfo":{"name":"cansim-virtual","version":env!("CARGO_PKG_VERSION")},
                "instructions": self.instructions()
            }));
        }
        if !self.ready {
            return Err((-32000, "initialize and notify initialized first".into()));
        }
        match request.method.as_str() {
            "tools/list" => {
                params::<Empty>(request.params.as_deref()).map_err(invalid)?;
                Ok(json!({"tools":self.tool_catalogue()}))
            }
            "tools/call" => {
                let call: ToolCall = params(request.params.as_deref()).map_err(invalid)?;
                self.call_tool(&call.name, &call.arguments).map_err(invalid)
            }
            _ => Err((-32601, "method unavailable".into())),
        }
    }
}

fn error(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

/// Bounds allocation before parsing; an oversized/unterminated peer message
/// ends this local connection. stdout contains newline-delimited JSON only.
pub fn serve(
    server: &mut McpServer,
    mut input: impl BufRead,
    mut output: impl Write,
) -> io::Result<()> {
    for _ in 0..MAX_MESSAGES {
        let mut bytes = Vec::new();
        let count = input
            .by_ref()
            .take((MAX_MESSAGE_BYTES + 1) as u64)
            .read_until(b'\n', &mut bytes)?;
        if count == 0 {
            return Ok(());
        }
        if count > MAX_MESSAGE_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "MCP message exceeds65536bytes",
            ));
        }
        if let Some(response) = server.handle_line(&bytes) {
            serde_json::to_writer(&mut output, &response)?;
            output.write_all(b"\n")?;
            output.flush()?;
        }
    }
    Err(io::Error::other(
        "4096-message connection limit reached; start a fresh process",
    ))
}

mod trace_interchange;
pub use trace_interchange::{export_asc_json, inspect_asc_json};

mod blf_interchange;
pub use blf_interchange::{export_blf_json, inspect_blf_json};

mod capture_recording_jobs;
pub use capture_recording_jobs::CaptureRecordingJobs;
