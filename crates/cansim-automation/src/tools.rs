use crate::{Backend, Empty, McpServer, params, projection};
use cansim_application::{
    MotorWorkspaceDefinition, VirtualAutomationOperation, VirtualAutomationSnapshot,
};
use serde::Deserialize;
use serde_json::{Value, json, value::RawValue};
use std::sync::atomic::Ordering;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    document: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Open {
    document: String,
    expected_revision: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Token {
    session_token: String,
    expected_revision: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Action {
    session_token: String,
    action_id: String,
    expected_revision: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Advance {
    session_token: String,
    delta_ms: u64,
    expected_revision: Option<String>,
}

pub(crate) fn catalogue(control: bool, shared: bool) -> Vec<Value> {
    let mut list = vec![
        tool(
            "cansim_capabilities",
            "Read API version, policy, bounds and non-capabilities. No device access or time advance.",
            json!({}),
            &[],
            true,
        ),
        tool(
            "cansim_workspace_validate",
            "Validate inert generated JSON, versions1–3 motor-target-v1 only. Never runs Python, opens files, starts or replaces a run.",
            json!({"document":{"type":"string","maxLength":16384,"description":"Complete generated workspace JSON text, not a file path or Python source."}}),
            &["document"],
            true,
        ),
        tool(
            "cansim_session_inspect",
            "Passive current-run recovery and bounded raw-linked status/trace. Empty shared owners report has_workspace:false and revision0. No Start or clock advancement; historical status may reference an evicted raw row.",
            json!({}),
            &[],
            true,
        ),
    ];
    if control {
        let token = json!({"type":"string","maxLength":128,"description":"Exact session_token from this connection's most recent snapshot."});
        list.extend([
            tool("cansim_workspace_open", "Explicitly install validated inert JSON as a fresh Ready virtual run. Refuses Running replacement. Invalidates old tokens; no Start.", json!({"document":{"type":"string","maxLength":16384}}), &["document"], false),
            tool("cansim_virtual_start", "Start this fresh Ready virtual run; never hardware. No wall-clock pacing.", json!({"session_token":token}), &["session_token"], false),
            tool("cansim_virtual_action", "Apply a declared named action. V1/2 sends once; V3 stages latest input for a later native cyclic deadline. Does not advance time.", json!({"session_token":token,"action_id":{"type":"string","minLength":1,"maxLength":64}}), &["session_token","action_id"], false),
            tool("cansim_virtual_advance", "Explicitly advance1..1000 virtual milliseconds in the Running session, up to60000ms total. No wall-clock timing claim.", json!({"session_token":token,"delta_ms":{"type":"integer","minimum":1,"maximum":1000}}), &["session_token","delta_ms"], false),
            tool("cansim_virtual_stop", "Freeze the virtual run and retain bounded evidence. Not a CAN stop command, saved recording, or physical actuator stop.", json!({"session_token":token}), &["session_token"], false),
            tool("cansim_virtual_new_run", "Create a fresh Ready run from the current definition when not Running. Invalidates old tokens and replaces the previous in-memory run; no saved recording.", json!({"session_token":token}), &["session_token"], false),
        ]);
    }
    for entry in &mut list {
        if entry["annotations"]["readOnlyHint"] == false {
            entry["inputSchema"]["properties"]["expected_revision"] = json!({"type":"string","maxLength":20,"pattern":"^(0|[1-9][0-9]*)$","description":"Exact decimal revision from current shared session inspection; 0 only when no workspace is open. Stale requests refuse without retry."});
            if shared {
                entry["inputSchema"]["required"]
                    .as_array_mut()
                    .expect("tool required array")
                    .push(json!("expected_revision"));
            }
        }
    }
    list
}

fn tool(
    name: &str,
    description: &str,
    properties: Value,
    required: &[&str],
    read_only: bool,
) -> Value {
    json!({"name":name,"description":description,"inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false},
        "annotations":{"readOnlyHint":read_only,"destructiveHint":!read_only,"idempotentHint":read_only,"openWorldHint":false}})
}

fn result(value: Value) -> Value {
    // Text fallback is the same bounded object, not a separately maintained
    // human summary that could lose original references or clock precision.
    json!({"content":[{"type":"text","text":value.to_string()}],"structuredContent":value,"isError":false})
}
fn execution_error(message: String) -> Value {
    json!({"content":[{"type":"text","text":message}],"isError":true})
}

impl McpServer {
    fn is_shared(&self) -> bool {
        !matches!(self.backend, Backend::Standalone(_))
    }

    fn require_live(&self) -> Result<(), String> {
        if let Backend::Shared { owner, lease } = &self.backend {
            let _guard = owner.lock().map_err(|_| "shared virtual owner poisoned")?;
            if !lease.load(Ordering::SeqCst) {
                return Err("desktop AI access is disabled".into());
            }
        }
        Ok(())
    }

    fn revision(&self, value: Option<String>) -> Result<Option<u64>, String> {
        match value {
            None if self.is_shared() => Err("expected_revision is required for shared mutations; inspect the current owner first".into()),
            None => Ok(None),
            Some(value) => {
                let parsed = value.parse::<u64>().map_err(|_| "expected_revision must be a canonical decimal u64 string")?;
                if parsed.to_string() != value { return Err("expected_revision must be a canonical decimal u64 string".into()); }
                Ok(Some(parsed))
            }
        }
    }

    fn view(&self) -> Result<(String, u64, Option<VirtualAutomationSnapshot>), String> {
        match &self.backend {
            Backend::Standalone(owner) => {
                let snapshot = owner.inspect()?;
                Ok((
                    snapshot.instance_id.clone(),
                    snapshot.revision,
                    Some(snapshot),
                ))
            }
            Backend::Shared { owner, lease } => {
                let owner = owner.lock().map_err(|_| "shared virtual owner poisoned")?;
                if !lease.load(Ordering::SeqCst) {
                    return Err("desktop AI access is disabled".into());
                }
                let snapshot = match owner.current() {
                    Ok(snapshot) => Some(snapshot),
                    Err(error) if error == "no virtual workspace is open" => None,
                    Err(error) => return Err(error),
                };
                Ok((owner.instance_id().to_owned(), owner.revision(), snapshot))
            }
            Backend::Desktop(_) => Err("attached calls require the desktop bridge".into()),
        }
    }

    fn open(
        &mut self,
        definition: MotorWorkspaceDefinition,
        revision: Option<u64>,
    ) -> Result<VirtualAutomationSnapshot, String> {
        match &mut self.backend {
            Backend::Standalone(owner) => {
                if revision.is_some_and(|expected| {
                    owner
                        .inspect()
                        .map(|s| s.revision != expected)
                        .unwrap_or(true)
                }) {
                    return Err(
                        "stale virtual workspace revision; inspect before another action".into(),
                    );
                }
                owner.open(definition)
            }
            Backend::Shared { owner, lease } => {
                let mut owner = owner.lock().map_err(|_| "shared virtual owner poisoned")?;
                // The flag is checked again at the mutation linearization
                // point, after JSON parsing and concurrent Disable can finish.
                if !lease.load(Ordering::SeqCst) {
                    return Err("desktop AI access is disabled".into());
                }
                owner.open(definition, revision)
            }
            Backend::Desktop(_) => Err("attached calls require the desktop bridge".into()),
        }
    }

    fn control(
        &mut self,
        token: u64,
        revision: Option<u64>,
        operation: VirtualAutomationOperation,
    ) -> Result<VirtualAutomationSnapshot, String> {
        match &mut self.backend {
            Backend::Standalone(owner) => {
                if revision.is_some_and(|expected| {
                    owner
                        .inspect()
                        .map(|s| s.revision != expected)
                        .unwrap_or(true)
                }) {
                    return Err(
                        "stale virtual workspace revision; inspect before another action".into(),
                    );
                }
                owner.control(token, operation)
            }
            Backend::Shared { owner, lease } => {
                let mut owner = owner.lock().map_err(|_| "shared virtual owner poisoned")?;
                if !lease.load(Ordering::SeqCst) {
                    return Err("desktop AI access is disabled".into());
                }
                owner.control(token, revision, operation)
            }
            Backend::Desktop(_) => Err("attached calls require the desktop bridge".into()),
        }
    }

    fn token(&self, value: &str) -> Result<u64, String> {
        let suffix = value
            .strip_prefix(&format!("{}:", self.instance))
            .ok_or("foreign/stale session token")?;
        let number = suffix.parse::<u64>().map_err(|_| "invalid session token")?;
        if number.to_string() != suffix || number == 0 {
            return Err("invalid session token".into());
        }
        Ok(number)
    }

    pub(crate) fn call_tool(&mut self, name: &str, raw: &RawValue) -> Result<Value, String> {
        if !catalogue(self.allow_control, self.is_shared())
            .iter()
            .any(|tool| tool["name"] == name)
        {
            return Err("tool unavailable under this launch policy".into());
        }
        let allowed_tools = catalogue(self.allow_control, self.is_shared());
        if let Backend::Desktop(client) = &mut self.backend {
            let mut response = client.call_tool(name, raw)?;
            if name == "cansim_capabilities"
                && let Some(capabilities) = response.get_mut("structuredContent")
            {
                // Desktop grant and local launch restriction both apply. Do
                // not report write permission merely because the host has it.
                capabilities["read_only"] = json!(!self.allow_control);
                capabilities["tools"] = json!(
                    allowed_tools
                        .iter()
                        .map(|t| t["name"].clone())
                        .collect::<Vec<_>>()
                );
                return Ok(result(capabilities.clone()));
            }
            return Ok(response);
        }
        self.require_live()?;
        if name == "cansim_capabilities" {
            params::<Empty>(Some(raw))?;
            let (instance, revision, snapshot) = self.view()?;
            let shared = self.is_shared();
            return Ok(result(
                json!({"api_version":1,"mode":"virtual","read_only":!self.allow_control,
                    "instance_id":instance,"revision":revision.to_string(),"has_workspace":snapshot.is_some(),
                    "session_ownership":if shared {"shared_desktop"} else {"standalone"},
                    "workspace_versions":[1,2,3],"profile":"motor-target-v1","same_engine_as":if shared {"desktop Bench; exact shared application owner"} else {"desktop Bench MotorWorkspaceSession; independent owner"},
                    "tools":allowed_tools.iter().map(|t| t["name"].clone()).collect::<Vec<_>>(),
                    "limits":{"message_bytes":65536,"messages_per_connection":4096,"document_bytes":16384,"raw_rows":64,"operation_receipts":64,"virtual_duration_ms":60000,"input_actions":256,"advance_ms":[1,1000]},
                    "unavailable": if shared { vec!["physical control","serial access","filesystem tools","runtime Python","recording save/reopen","real-time pacing","asynchronous tasks"] } else { vec!["physical control","serial access","filesystem tools","runtime Python","recording save/reopen","GUI session attachment","real-time pacing","asynchronous tasks"] },
                    "privacy":if shared {"Explicitly enabled authenticated loopback bridge to the desktop; MCP remains stdio. Client may send results to its model provider. No server upload."} else {"Only stdio to the launching client. That client may send results to its provider. No server network listener or upload."},
                    "cancellation":if shared {"Serialized bounded synchronous calls; cancellation cannot preempt or roll back completed work. EOF leaves the desktop run intact. Inspect after lost replies; never automatically retry mutations. Unique request IDs are required."} else {"Serialized bounded synchronous calls; cancellation does not preempt or roll back completed work. EOF drops this in-memory session. No automatic retries; request IDs must be unique within connection."}
                }),
            ));
        }
        if name == "cansim_workspace_validate" || name == "cansim_workspace_open" {
            let (document, revision) = if name == "cansim_workspace_validate" {
                let input: Document = params(Some(raw))?;
                (input.document, None)
            } else {
                let input: Open = params(Some(raw))?;
                (input.document, self.revision(input.expected_revision)?)
            };
            let definition =
                match cansim_workspace_local::parse_motor_workspace_json(document.as_bytes()) {
                    Ok(definition) => definition,
                    Err(error) => return Ok(execution_error(error)),
                };
            return Ok(if name == "cansim_workspace_validate" {
                result(
                    json!({"api_version":1,"valid":true,"mode":"virtual","name":definition.spec().name,"workspace_version":definition.spec().version,"profile":"motor-target-v1","actions":definition.spec().actions.iter().map(|a| &a.id).collect::<Vec<_>>(),"cyclic":definition.spec().cyclic_command.is_some(),"started":false}),
                )
            } else {
                match self.open(definition, revision) {
                    Ok(snapshot) => result(projection::snapshot(&self.instance, snapshot)),
                    Err(error) => execution_error(error),
                }
            });
        }
        if name == "cansim_session_inspect" {
            params::<Empty>(Some(raw))?;
            let (instance, revision, snapshot) = self.view()?;
            return Ok(result(match snapshot {
                Some(snapshot) => projection::snapshot(&self.instance, snapshot),
                None => {
                    json!({"api_version":1,"mode":"virtual","profile":"motor-target-v1","instance_id":instance,"revision":revision.to_string(),"has_workspace":false,"session_token":null,"phase":"empty","observations":[],"latest_status":null,"virtual_time_ns":null,"recording":"unavailable; no workspace is open"})
                }
            }));
        }
        let (token, revision, operation) = match name {
            "cansim_virtual_action" => {
                let input: Action = params(Some(raw))?;
                if input.action_id.is_empty() || input.action_id.len() > 64 {
                    return Err("action_id must be1..64bytes".into());
                }
                (
                    input.session_token,
                    self.revision(input.expected_revision)?,
                    VirtualAutomationOperation::Action {
                        action_id: input.action_id,
                    },
                )
            }
            "cansim_virtual_advance" => {
                let input: Advance = params(Some(raw))?;
                if !(1..=1000).contains(&input.delta_ms) {
                    return Err("delta_ms must be1..1000".into());
                }
                (
                    input.session_token,
                    self.revision(input.expected_revision)?,
                    VirtualAutomationOperation::Advance {
                        delta_ms: input.delta_ms,
                    },
                )
            }
            _ => {
                let input: Token = params(Some(raw))?;
                let operation = match name {
                    "cansim_virtual_start" => VirtualAutomationOperation::Start,
                    "cansim_virtual_stop" => VirtualAutomationOperation::Stop,
                    "cansim_virtual_new_run" => VirtualAutomationOperation::NewRun,
                    _ => return Err("unknown operation".into()),
                };
                (
                    input.session_token,
                    self.revision(input.expected_revision)?,
                    operation,
                )
            }
        };
        if token.len() > 128 {
            return Err("session_token exceeds128bytes".into());
        }
        Ok(
            match self
                .token(&token)
                .and_then(|token| self.control(token, revision, operation))
            {
                Ok(snapshot) => result(projection::snapshot(&self.instance, snapshot)),
                Err(error) => execution_error(error),
            },
        )
    }
}
