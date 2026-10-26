use crate::{Empty, McpServer, params, projection};
use cansim_application::VirtualAutomationOperation;
use serde::Deserialize;
use serde_json::{Value, json, value::RawValue};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    document: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Token {
    session_token: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Action {
    session_token: String,
    action_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Advance {
    session_token: String,
    delta_ms: u64,
}

pub(crate) fn catalogue(control: bool) -> Vec<Value> {
    let mut list = vec![
        tool(
            "cansim_capabilities",
            "Read API version, policy, bounds and non-capabilities. No I/O or time advance.",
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
            "Passive current-run recovery and bounded raw-linked status/trace. No Start or clock advancement; may include historical status outside the64-row raw window.",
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
            tool("cansim_virtual_new_run", "Create a fresh Ready run from the current definition when not Running. Invalidates old tokens and discards this process's previous in-memory run.", json!({"session_token":token}), &["session_token"], false),
        ]);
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
        if !catalogue(self.allow_control)
            .iter()
            .any(|tool| tool["name"] == name)
        {
            return Err("tool unavailable under this launch policy".into());
        }
        if name == "cansim_capabilities" {
            params::<Empty>(Some(raw))?;
            return Ok(result(
                json!({"api_version":1,"mode":"virtual","read_only":!self.allow_control,
                    "workspace_versions":[1,2,3],"profile":"motor-target-v1","same_engine_as":"desktop Bench MotorWorkspaceSession; independent owner",
                    "tools":catalogue(self.allow_control).iter().map(|t| t["name"].clone()).collect::<Vec<_>>(),
                    "limits":{"message_bytes":65536,"messages_per_connection":4096,"document_bytes":16384,"raw_rows":64,"operation_receipts":64,"virtual_duration_ms":60000,"input_actions":256,"advance_ms":[1,1000]},
                    "unavailable":["physical control","serial access","filesystem tools","runtime Python","recording save/reopen","GUI session attachment","real-time pacing","asynchronous tasks"],
                    "privacy":"Only stdio to the launching client. That client may send results to its provider. No server network listener or upload.",
                    "cancellation":"Serialized bounded synchronous calls; cancellation does not preempt or roll back completed work. EOF drops this in-memory session. No automatic retries; request IDs must be unique within connection."
                }),
            ));
        }
        if name == "cansim_workspace_validate" || name == "cansim_workspace_open" {
            let input: Document = params(Some(raw))?;
            let definition =
                match cansim_workspace_local::parse_motor_workspace_json(input.document.as_bytes())
                {
                    Ok(definition) => definition,
                    Err(error) => return Ok(execution_error(error)),
                };
            return Ok(if name == "cansim_workspace_validate" {
                result(
                    json!({"api_version":1,"valid":true,"mode":"virtual","name":definition.spec().name,"workspace_version":definition.spec().version,"profile":"motor-target-v1","actions":definition.spec().actions.iter().map(|a| &a.id).collect::<Vec<_>>(),"cyclic":definition.spec().cyclic_command.is_some(),"started":false}),
                )
            } else {
                match self.owner.open(definition) {
                    Ok(snapshot) => result(projection::snapshot(&self.instance, snapshot)),
                    Err(error) => execution_error(error),
                }
            });
        }
        if name == "cansim_session_inspect" {
            params::<Empty>(Some(raw))?;
            return Ok(match self.owner.inspect() {
                Ok(snapshot) => result(projection::snapshot(&self.instance, snapshot)),
                Err(error) => execution_error(error),
            });
        }
        let (token, operation) = match name {
            "cansim_virtual_action" => {
                let input: Action = params(Some(raw))?;
                if input.action_id.is_empty() || input.action_id.len() > 64 {
                    return Err("action_id must be1..64bytes".into());
                }
                (
                    input.session_token,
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
                (input.session_token, operation)
            }
        };
        if token.len() > 128 {
            return Err("session_token exceeds128bytes".into());
        }
        Ok(
            match self
                .token(&token)
                .and_then(|token| self.owner.control(token, operation))
            {
                Ok(snapshot) => result(projection::snapshot(&self.instance, snapshot)),
                Err(error) => execution_error(error),
            },
        )
    }
}
