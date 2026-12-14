use crate::{Backend, Empty, McpServer, params, projection};
use cansim_application::{
    MotorWorkspaceDefinition, VirtualAutomationOperation, VirtualAutomationSnapshot,
};
use serde::Deserialize;
use serde_json::{Value, json, value::RawValue};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JiraTicketInput {
    site_label: String,
    issue_key: String,
    acceptance_field: Option<String>,
    document: String,
    result_text: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BinaryDocument {
    data_base64: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BinaryExport {
    data_base64: String,
    accept_metadata_loss: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceExport {
    document: String,
    accept_metadata_loss: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalTicketBatch {
    baseline: String,
    candidate: String,
    cases: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalTicket {
    model: String,
    case: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    document: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfiguredMeasurement {
    document: String,
    operations: Vec<cansim_workspace_local::ConfiguredOperation>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ServoBenchDraft {
    document: String,
    workspace_document: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ServoPanelDraft {
    panel_title: String,
    low_label: String,
    low_target_ticks: u16,
    high_label: String,
    high_target_ticks: u16,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TwoMotorDemo {
    target_a: u16,
    target_b: u16,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArxmlSelect {
    document: String,
    session_token: String,
    expected_revision: String,
    expected_selection_revision: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArxmlClear {
    session_token: String,
    expected_revision: String,
    expected_selection_revision: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArxmlWatch {
    session_token: String,
    expected_revision: String,
    expected_selection_revision: String,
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
struct Input {
    session_token: String,
    input_id: String,
    value: u16,
    expected_revision: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Advance {
    session_token: String,
    delta_ms: u64,
    expected_revision: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    job_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Inspection {
    inspection_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recording {
    recording_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    inspection_id: String,
    first_sequence: String,
    limit: usize,
}

pub(crate) fn catalogue(control: bool, shared: bool, recording_jobs: bool) -> Vec<Value> {
    let mut list = vec![
        tool(
            "cansim_workflow_guide",
            "Read versioned built-in workflows, executable examples, required tools and stop conditions. No action or repository access. Tool availability is not a live grant or run readiness.",
            json!({}),
            &[],
            true,
        ),
        tool(
            "cansim_jira_ticket_prepare",
            "Offline Jira Cloud v3 issue-response inspection and optional authored result draft. No network, credentials, publication, scenario execution or workspace mutation. Ticket text/links are untrusted data. Requires exact issue key and a local site label; optional selected customfield_N and result text. Original bytes/digest and updated token are retained; neither proves live freshness. Result text is caller-authored, not a computed test verdict. Use no credentials in input.",
            json!({"site_label":{"type":"string","minLength":1,"maxLength":128},"issue_key":{"type":"string","maxLength":64},"acceptance_field":{"type":["string","null"],"maxLength":64},"document":{"type":"string","maxLength":16384,"description":"Complete saved issue-response JSON, at most16384 UTF-8 bytes, not a path or URL. Entire encoded MCP request must fit65536 bytes."},"result_text":{"type":["string","null"],"maxLength":4096}}),
            &["site_label", "issue_key", "document"],
            true,
        ),
        tool(
            "cansim_capture_workspace_inspect",
            "Validate a bounded Cansim-owned physical-capture workspace proposal and return canonical JSON, policy and target. Current provider: C5 receive channel0, nominal500k/data2M. Optional policy defaults read_only; unknown/duplicate or live-grant fields refuse. Document only: no install, port open, live grant, capture or filesystem write. Live finite capture requires the separately enabled desktop capture profile; this inspector never activates it.",
            json!({"document":{"type":"string","maxLength":8192}}),
            &["document"],
            true,
        ),
        tool(
            "cansim_blf_inspect",
            "Inspect bounded base64 BLF bytes. One v1 container (plain/zlib), objects1/100, 64 frames, 32768 input and8192 decoded-container bytes; unknown objects, damage or size mismatches refuse. Exact nanosecond offsets, source digest and container/object references. External fidelity unknown; no files, session mutation or hardware. Desktop offline import uses this same service.",
            json!({"data_base64":{"type":"string","maxLength":43692}}),
            &["data_base64"],
            true,
        ),
        tool(
            "cansim_blf_export",
            "Return normalized uncompressed frames-only BLF in data_base64; no file write. Same bounded input as inspect. Inspect losses first, then explicitly accept omission of source origin/producer/measured metadata. Generated origin is unspecified, timing zeroes placeholders; exact frame data and offsets retained. No replay/transmission.",
            json!({"data_base64":{"type":"string","maxLength":43692},"accept_metadata_loss":{"type":"boolean"}}),
            &["data_base64", "accept_metadata_loss"],
            true,
        ),
        tool(
            "cansim_asc_inspect",
            "Inspect inline bounded ASC Classic/FD frames. Hex, absolute microsecond offsets, one trigger block, 64 frames/256 lines/32768 ASCII bytes. Unsupported events refuse; external Rx/Tx labels do not prove acknowledgement or completeness. Returns original line references, source digest and export losses. No files, owner mutation or hardware.",
            json!({"document":{"type":"string","maxLength":32768}}),
            &["document"],
            true,
        ),
        tool(
            "cansim_asc_export",
            "Return normalized frames-only ASC text from the same bounded input profile; no file write. Preserves frame identities/channels/directions/offsets, replaces date context with nominal epoch and timing/CRC with placeholders. Inspect losses first; accept_metadata_loss must explicitly allow omitted metadata. No replay or transmission.",
            json!({"document":{"type":"string","maxLength":32768},"accept_metadata_loss":{"type":"boolean"}}),
            &["document", "accept_metadata_loss"],
            true,
        ),
        tool(
            "cansim_capabilities",
            "Read API version, policy, bounds and non-capabilities. No device access or time advance.",
            json!({}),
            &[],
            true,
        ),
        tool(
            "cansim_scenario_validate",
            "Validate/export an inert authored configured scenario document. Returns exact document and digests for client-owned file saving, no engine, paths, scripts, network or workspace changes. At most 32768 UTF-8 bytes; whole encoded request must fit 65536 bytes.",
            json!({"document":{"type":"string","maxLength":32768}}),
            &["document"],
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
            "cansim_virtual_project_validate",
            "Validate an inert v1 virtual CAN project topology. No session is opened and no ECU behavior, LIN or hardware operation is implemented by this tool.",
            json!({"document":{"type":"string","maxLength":49152,"description":"Complete virtual project JSON text, at most 49152 UTF-8 bytes; no filesystem path. The example illustrates the entire v1 document shape.","examples":[include_str!("../../../examples/virtual-project/two-can-networks.json")]}}),
            &["document"],
            true,
        ),
        tool(
            "cansim_virtual_motor_project_validate",
            "Validate inline version 1 virtual motor project topology and explicit motor-target-v1 port bindings. Read-only; no filesystem, active workspace mutation, time advance, recording or hardware. Only a finite 100 ms isolated Classic CAN fixture run is supported.",
            json!({"document":{"type":"string","maxLength":49152,"description":"Complete Cansim-owned virtual motor project JSON, not a path; at most 49152 UTF-8 bytes. The encoded MCP request also must fit 65536 bytes.","examples":[include_str!("../../../examples/virtual-project/two-motor-project.json")]}}),
            &["document"],
            true,
        ),
        tool(
            "cansim_servo_bench_prepare",
            "Validate an inert v1–v4 bench and return its canonical project. Versions 1–3 also return a motor-only virtual document; v4 explicitly returns null there and execution_profile configured_virtual_nodes. Version 4 supports standard-ID Classic/FD virtual nodes, no physical binding. For a bench with additional nodes use its canonical document with cansim_configured_measurement_run. Optional workspace_document imports a version 2 on-demand panel: replaces name/presets/status period/panel and clears virtual_cycle_ms, preserving topology and gateway. No files, Python execution, hardware, permission, owner mutation or time advance. Physical targets use separate guarded UI permission.",
            json!({"document":{"type":"string","maxLength":32768,"examples":[include_str!("../../../examples/servo-workbench/servo.bench.json")]},"workspace_document":{"type":"string","maxLength":16384,"description":"Optional complete generated version 2 motor workspace JSON, not a path. At most 16384 UTF-8 bytes; the whole encoded MCP request must fit 65536 bytes."}}),
            &["document"],
            true,
        ),
        tool(
            "cansim_servo_panel_create",
            "Create validated inert version 2 virtual motor-target-v1 panel JSON with two fixed targets. Read-only: does not save files, select a workspace, start a run, access hardware or execute Python. Text must be nonblank, without control characters, at most 120 UTF-8 bytes.",
            json!({"panel_title":{"type":"string","minLength":1,"maxLength":120},"low_label":{"type":"string","minLength":1,"maxLength":120},"low_target_ticks":{"type":"integer","minimum":0,"maximum":1000},"high_label":{"type":"string","minLength":1,"maxLength":120},"high_target_ticks":{"type":"integer","minimum":0,"maximum":1000}}),
            &[
                "panel_title",
                "low_label",
                "low_target_ticks",
                "high_label",
                "high_target_ticks",
            ],
            true,
        ),
        tool(
            "cansim_arxml_matrix_inspect",
            "Inspect definitions in bounded inline ARXML independently of any run. Returns the source digest, one channel, message IDs and expected frame forms, raw signal encodings, supported TEXTTABLE labels and exact LINEAR coefficients and optional unit. Raw ranges describe representable encodings. Unlisted values can still be valid. The CAN profile accepts Classic data and explicitly tagged CAN FD data of 1–8, 12, 16, 20, 24, 32, 48 or 64 bytes. Signal positions are absolute frame bit offsets (up to 511). LIN and general conversions remain unsupported. No filesystem access, source storage or control.",
            json!({"document":{"type":"string","maxLength":32768,"description":"Complete ARXML text, not a path; maximum 32768 UTF-8 bytes. The encoded MCP request also must fit 65536 bytes.","examples":[include_str!("../../../examples/arxml/virtual-servo.arxml")]}}),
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
        tool(
            "cansim_arxml_inspect",
            "Inspect the current run's selected in-memory ARXML definition digest and channel binding; no source text or mutation. Busy during a storage job.",
            json!({}),
            &[],
            true,
        ),
        tool(
            "cansim_arxml_decode",
            "Passively decode the current selected ARXML definition against the shared run's retained original virtual observations. Each sample's zero-based signal_index refers to signal_names; raw_value is an unsigned decimal string. Optional label_index refers to label_catalog and absence does not imply invalidity. Optional physical_value has reduced exact numerator and positive denominator decimal strings, an exact display string, and a nullable zero-based unit_index into unit_catalog. Results identify exact session/revisions, raw rows, channel interpretation and omissions. Busy during a storage job; no replay, transmission or physical access.",
            json!({}),
            &[],
            true,
        ),
        tool(
            "cansim_arxml_watch",
            "Read the current bound ARXML signal catalogue and latest successfully decoded sample per signal within the retained observation window. Requires the exact current session token, run revision and ARXML selection revision; stale identities refuse. Returns complete definition identity, omissions, original frame/source and later rejections without inferring validity or freshness. No selection, time advance, file, control or hardware operation.",
            json!({"session_token":{"type":"string","maxLength":128},"expected_revision":{"type":"string","maxLength":20},"expected_selection_revision":{"type":"string","maxLength":20}}),
            &[
                "session_token",
                "expected_revision",
                "expected_selection_revision",
            ],
            true,
        ),
    ];
    if control {
        let token = json!({"type":"string","maxLength":128,"description":"Exact session_token from this connection's most recent snapshot."});
        list.extend([
            tool("cansim_arxml_select", "Explicitly bind validated inline ARXML to the current virtual run. Requires virtual-control grant and exact run/selection revisions. This interpretation does not configure an ECU, advance time or grant physical authority.", json!({"document":{"type":"string","maxLength":32768,"description":"Bounded UTF-8 ARXML source text, not a path. Existing 65536-byte encoded request limit also applies.","examples":[include_str!("../../../examples/arxml/virtual-servo.arxml")]},"session_token":token,"expected_revision":{"type":"string","maxLength":20},"expected_selection_revision":{"type":"string","maxLength":20}}), &["document","session_token","expected_revision","expected_selection_revision"], false),
            tool("cansim_arxml_clear", "Explicitly clear the current run's ARXML interpretation with exact run and selection revisions. Does not change the simulation or its evidence.", json!({"session_token":token,"expected_revision":{"type":"string","maxLength":20},"expected_selection_revision":{"type":"string","maxLength":20}}), &["session_token","expected_revision","expected_selection_revision"], false),
            tool("cansim_configured_measurement_run", "Run explicit operations in an isolated, finite configured-node virtual measurement. Requires virtual-control permission. Returns original observations, receiver counts, security decisions and exact document SHA-256. Does not alter the active workspace, open files or access physical hardware. Oversized results are refused.", json!({"document":{"type":"string","maxLength":32768,"description":"Complete inline servo bench JSON, at most 32768 UTF-8 bytes; encoded request limit is 65536 bytes."},"operations":{"type":"array","maxItems":1024,"items":{"oneOf":[{"type":"object","properties":{"kind":{"const":"send"},"nodeId":{"type":"string"}},"required":["kind","nodeId"],"additionalProperties":false},{"type":"object","properties":{"kind":{"const":"advance"},"deltaMs":{"type":"integer","minimum":0,"maximum":1000}},"required":["kind","deltaMs"],"additionalProperties":false}]}}}), &["document","operations"], false),
            tool("cansim_servo_bench_network_check", "Run a finite check of the supplied servo bench on a private virtual CAN network. Each configured publisher sends one Classic frame. Returns SHA-256 of the supplied UTF-8 document, network label, original observations with source IDs, raw bytes, journal sequence and virtual nanoseconds, plus per-port received counts. Requires virtual-control permission. The current workspace, servo measurement, physical gateway and files are outside this check.", json!({"document":{"type":"string","maxLength":32768,"description":"Complete v1 or v2 servo bench JSON text, up to 32768 UTF-8 bytes. The encoded MCP request must fit 65536 bytes.","examples":[include_str!("../../../examples/servo-workbench/body-can.bench.json")]}}), &["document"], false),
            tool("cansim_virtual_project_probe", "Run a bounded fixed-frame probe in an isolated virtual session made from a validated v1 CAN project. Requires virtual-control permission. Does not start or change the current workspace; no ECU behavior, LIN or hardware.", json!({"document":{"type":"string","maxLength":49152,"description":"Complete v1 virtual project JSON, at most 49152 UTF-8 bytes.","examples":[include_str!("../../../examples/virtual-project/two-can-networks.json")]}}), &["document"], false),
            tool("cansim_virtual_motor_project_run", "Run an inline validated motor-target-v1 virtual project for exactly 100 ms in a private session. Requires virtual-control permission. Returns the complete frozen topology and bindings with network/source-labelled original observations. One command per motor, one motor per network; no recording, CAN FD behavior, LIN, filesystem or hardware.", json!({"document":{"type":"string","maxLength":49152,"description":"Complete virtual motor project JSON, at most 49152 UTF-8 bytes; encoded request must also fit 65536 bytes.","examples":[include_str!("../../../examples/virtual-project/two-motor-project.json")]}}), &["document"], false),
            tool("cansim_virtual_two_motor_demo", "Run two real target-motor fixtures on separate virtual CAN networks for 100 ms in a private session. Requires virtual-control permission; does not change the current workspace. Returns the frozen topology, bindings, motor positions and original raw observations; no recording, hardware, CAN FD behavior or LIN.", json!({"target_a":{"type":"integer","minimum":0,"maximum":1000},"target_b":{"type":"integer","minimum":0,"maximum":1000}}), &["target_a","target_b"], false),
            tool("cansim_virtual_lin_demo", "Run a finite, isolated logical LIN schedule for 50 ms of virtual time. Requires virtual-control permission and does not change the CAN workspace. Returns separate original header and enhanced-checksum response facts; no LDF, shared CAN clock, recording or hardware.", json!({}), &[], false),
            tool("cansim_scenario_run", "Run an authored configured scenario once on a fresh isolated virtual engine. Requires virtual control. Explicit Send/Advance operations and inclusive millisecond-window frame-count assertions. Pass/fail/inconclusive; frame-limit errors retain original prefix and are never pass. At most256 operations,32 assertions,1024 original frames. No active workspace changes, hardware, files or arbitrary ticket execution. Lost replies never auto-retry.",json!({"document":{"type":"string","maxLength":32768}}),&["document"],false),
            tool("cansim_local_ticket_compare", "Compare 1–7 unique owned LOCAL-001 cases in selection order, once per baseline/candidate built-in model. Requires virtual control. Independent finite sessions; no active workspace mutation, files, Jira or hardware. Returns both original reports per row; references/clocks are row-and-side local. Inconclusive is never pass. No retries/cancellation; disconnect does not undo admitted work.", json!({"baseline":{"type":"string","enum":["faulty","corrected"]},"candidate":{"type":"string","enum":["faulty","corrected"]},"cases":{"type":"array","minItems":1,"maxItems":7,"uniqueItems":true,"items":{"type":"string","enum":["missing","at_deadline","wrong_bus","extended_id","wrong_form","wrong_length","evidence_gap"]}}}), &["baseline","candidate","cases"], false),
            tool("cansim_local_ticket_run", "Run owned LOCAL-001 in an isolated finite virtual session. Choose a faulty/corrected model and a controlled input case; returns original frames, delivery decisions, freshness checks and pass/fail/inconclusive verdict. Requires virtual control; does not alter the active workspace, access files, publish tickets or touch hardware.", json!({"model":{"type":"string","enum":["faulty","corrected"]},"case":{"type":"string","enum":["missing","at_deadline","wrong_bus","extended_id","wrong_form","wrong_length","evidence_gap"]}}), &["model","case"], false),
            tool("cansim_virtual_fd_arxml_demo", "Run one isolated virtual CAN FD observation and decode it using the owned ARXML example. Requires virtual-control permission; returns original raw identity, flags and bytes plus source-identified interpretation; no current-workspace change, file access, recording, hardware or wire timing.", json!({}), &[], false),
            tool("cansim_virtual_can_lin_demo", "Run existing CAN motor and LIN slot fixtures on one shared deterministic scheduler for 50 ms. Requires virtual-control permission. Returns ordered typed original facts with protocol-local sequences and source identities; no active-workspace change, forwarding, recording, LDF, hardware or wire timing.", json!({}), &[], false),
            tool("cansim_workspace_open", "Explicitly install validated inert JSON as a fresh Ready virtual run. Refuses Running replacement and an unsaved recording; Save or explicitly discard it first. Invalidates old tokens; no Start.", json!({"document":{"type":"string","maxLength":16384}}), &["document"], false),
            tool("cansim_virtual_start", "Start this fresh Ready virtual run; never hardware. No wall-clock pacing.", json!({"session_token":token}), &["session_token"], false),
            tool("cansim_virtual_input", "Send one explicitly declared target input value. Range and step are validated against the frozen panel. Does not advance time or operate hardware; V3 stages for its declared virtual deadline.", json!({"session_token":token,"input_id":{"type":"string","minLength":1,"maxLength":64},"value":{"type":"integer","minimum":0,"maximum":1000}}), &["session_token","input_id","value"], false),
            tool("cansim_virtual_action", "Apply a declared named action. V1/2 sends once; V3 stages latest input for a later native cyclic deadline. Does not advance time.", json!({"session_token":token,"action_id":{"type":"string","minLength":1,"maxLength":64}}), &["session_token","action_id"], false),
            tool("cansim_virtual_advance", "Explicitly advance1..1000 virtual milliseconds in the Running session, up to60000ms total. No wall-clock timing claim.", json!({"session_token":token,"delta_ms":{"type":"integer","minimum":1,"maximum":1000}}), &["session_token","delta_ms"], false),
            tool("cansim_virtual_stop", "Freeze the virtual run and retain bounded evidence. Not a CAN stop command, saved recording, or physical actuator stop.", json!({"session_token":token}), &["session_token"], false),
            tool("cansim_virtual_new_run", "Create a fresh Ready run from the current definition when not Running. Refuses an unsaved recording until Save or explicit discard. Invalidates old tokens and replaces the previous in-memory run.", json!({"session_token":token}), &["session_token"], false),
        ]);
    }
    if recording_jobs {
        let id = json!({"type":"string","minLength":1,"maxLength":128,"description":"Exact application-owned ID returned by this desktop; never a filesystem path."});
        list.extend([
            tool("cansim_recordings_list","List at most8 retained recording attempts. State/write completion is distinct from clean Save. No filesystem paths or source execution.",json!({}),&[],true),
            tool("cansim_recording_discover","Admit a read-only background scan of the host-configured virtual recording root. Poll the returned job. At most128 candidate names; candidates are not verified until opened. Refresh invalidates earlier catalog handles.",json!({}),&[],true),
            tool("cansim_recording_catalog_open","Open an exact candidate handle from the latest successful discovery using the immutable reader. Poll the returned job. No filesystem path input, replay or control.",json!({"recording_id":id}),&["recording_id"],true),
            tool("cansim_job_inspect","Passively inspect one retained application job; running is not completed. Never retries, cancels or advances virtual time. Results may be evicted after16 jobs.",json!({"job_id":id}),&["job_id"],true),
            tool("cansim_recording_open","Admit a bounded read-only application job opening an owned artifact with the existing immutable reader. Pass the returned job's id to cansim_job_inspect; no replay or arbitrary paths. At most4 inspections.",json!({"recording_id":id}),&["recording_id"],true),
            tool("cansim_recording_close", "Release one immutable recording inspection handle. No file deletion, replay or live-run mutation; cannot release an active job.",json!({"inspection_id":id}), &["inspection_id"],true),
            tool("cansim_recording_page","Admit a read-only job for1..256 original typed facts at a one-based sequence. Poll the returned job; an unclean verified prefix is not a finalized recording.",json!({"inspection_id":id,"first_sequence":{"type":"string","pattern":"^[1-9][0-9]*$","maxLength":20},"limit":{"type":"integer","minimum":1,"maximum":256}}),&["inspection_id","first_sequence","limit"],true),
        ]);
        if control {
            list.push(tool("cansim_recording_save","Admit explicit background finalization of a healthy stopped/completed recording. Admission is not saved completion; poll job. Busy refuses; Stop cannot preempt an OS write. No implicit retry.",json!({"session_token":{"type":"string","maxLength":128}}),&["session_token"],false));
            list.push(tool("cansim_recording_discard","Explicitly give up the current stopped or failed virtual recording's clean Save opportunity so the run can later be replaced. Requires the exact session token and current revision. Retains attempt metadata and existing files; they may be incomplete and are not a clean saved recording. Does not replace the run, delete files, or retry.",json!({"session_token":{"type":"string","maxLength":128}}),&["session_token"],false));
        }
    }
    for entry in &mut list {
        // These read-only operations admit jobs and consume or invalidate
        // process-local handles. A client must inspect a lost reply, not retry.
        if matches!(
            entry["name"].as_str(),
            Some(
                "cansim_recording_discover"
                    | "cansim_recording_catalog_open"
                    | "cansim_recording_open"
                    | "cansim_recording_page"
            )
        ) {
            entry["annotations"]["idempotentHint"] = json!(false);
        }
        if recording_jobs
            && matches!(
                entry["name"].as_str(),
                Some(
                    "cansim_virtual_start"
                        | "cansim_virtual_action"
                        | "cansim_virtual_input"
                        | "cansim_virtual_advance"
                )
            )
        {
            let description = entry["description"].as_str().expect("tool description");
            entry["description"] = json!(format!(
                "{description} When recording is configured this admits a background job, not completed execution; inspect/poll its ID. Busy refuses competing mutations, never queues or retries."
            ));
        }
        // This operation owns a separate finite session; it neither selects
        // nor mutates the shared workspace and must not pretend its revision
        // guards the isolated probe's input.
        if entry["annotations"]["readOnlyHint"] == false
            && entry["name"] != "cansim_servo_bench_network_check"
            && entry["name"] != "cansim_configured_measurement_run"
            && entry["name"] != "cansim_virtual_project_probe"
            && entry["name"] != "cansim_virtual_motor_project_run"
            && entry["name"] != "cansim_virtual_two_motor_demo"
            && entry["name"] != "cansim_virtual_lin_demo"
            && entry["name"] != "cansim_virtual_fd_arxml_demo"
            && entry["name"] != "cansim_local_ticket_run"
            && entry["name"] != "cansim_scenario_run"
            && entry["name"] != "cansim_local_ticket_compare"
            && entry["name"] != "cansim_virtual_can_lin_demo"
            && entry["name"] != "cansim_arxml_select"
            && entry["name"] != "cansim_arxml_clear"
        {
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
    pub(crate) fn recording_jobs(&self) -> bool {
        match &self.backend {
            Backend::Shared { owner, .. } => owner.recording_jobs(),
            Backend::Desktop(client) => client.info().recording_jobs,
            Backend::Standalone(_) => false,
        }
    }
    fn is_shared(&self) -> bool {
        !matches!(self.backend, Backend::Standalone(_))
    }

    fn require_live(&self) -> Result<(), String> {
        if let Backend::Shared { owner, lease } = &self.backend {
            owner.access(lease, |_| Ok(()))?;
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
            Backend::Shared { owner, lease } => owner.access(lease, |owner| {
                let snapshot = match owner.current() {
                    Ok(snapshot) => Some(snapshot),
                    Err(error) if error == "no virtual workspace is open" => None,
                    Err(error) => return Err(error),
                };
                Ok((owner.instance_id().to_owned(), owner.revision(), snapshot))
            }),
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
                owner.access(lease, |owner| owner.open(definition, revision))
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
                owner.access(lease, |owner| owner.control(token, revision, operation))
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

    fn recording_tool(&mut self, name: &str, raw: &RawValue) -> Result<Value, String> {
        enum Query {
            List,
            Discover,
            CatalogOpen(String),
            Job(String),
            Open(String),
            Page(String, u64, usize),
            Close(String),
            Save(u64, Option<u64>),
            Discard(u64, u64),
        }
        let bounded = |id: String| {
            if id.is_empty() || id.len() > 128 {
                Err("owned ID must be1..128 bytes".to_owned())
            } else {
                Ok(id)
            }
        };
        let query = match name {
            "cansim_recordings_list" => {
                params::<Empty>(Some(raw))?;
                Query::List
            }
            "cansim_recording_discover" => {
                params::<Empty>(Some(raw))?;
                Query::Discover
            }
            "cansim_recording_catalog_open" => {
                Query::CatalogOpen(bounded(params::<Recording>(Some(raw))?.recording_id)?)
            }
            "cansim_job_inspect" => Query::Job(bounded(params::<Job>(Some(raw))?.job_id)?),
            "cansim_recording_open" => {
                Query::Open(bounded(params::<Recording>(Some(raw))?.recording_id)?)
            }
            "cansim_recording_close" => {
                Query::Close(bounded(params::<Inspection>(Some(raw))?.inspection_id)?)
            }
            "cansim_recording_page" => {
                let page: Page = params(Some(raw))?;
                let sequence = page
                    .first_sequence
                    .parse::<u64>()
                    .map_err(|_| "first_sequence must be a canonical positive u64 string")?;
                if sequence == 0
                    || sequence.to_string() != page.first_sequence
                    || !(1..=256).contains(&page.limit)
                {
                    return Err("invalid recording sequence/page limit".into());
                }
                Query::Page(bounded(page.inspection_id)?, sequence, page.limit)
            }
            "cansim_recording_save" => {
                let input: Token = params(Some(raw))?;
                if input.session_token.len() > 128 {
                    return Err("session_token exceeds128bytes".into());
                }
                Query::Save(
                    self.token(&input.session_token)?,
                    self.revision(input.expected_revision)?,
                )
            }
            "cansim_recording_discard" => {
                let input: Token = params(Some(raw))?;
                if input.session_token.len() > 128 {
                    return Err("session_token exceeds128bytes".into());
                }
                Query::Discard(
                    self.token(&input.session_token)?,
                    self.revision(input.expected_revision)?
                        .ok_or("expected_revision is required for discard")?,
                )
            }
            _ => return Err("unknown recording operation".into()),
        };
        let Backend::Shared { owner, lease } = &self.backend else {
            return Err("recording jobs unavailable".into());
        };
        Ok(match owner.access(lease,|guard|{
            let runtime=guard.runtime()?;
            Ok(match query {
                Query::List=>json!({"recordings":runtime.recordings()?.iter().map(|recording|projection::recording(&self.instance,recording)).collect::<Vec<_>>()}),
                Query::Discover=>projection::job(&self.instance,&runtime.discover_recordings()?),
                Query::CatalogOpen(id)=>projection::job(&self.instance,&runtime.open_catalog_recording(&id)?),
                Query::Job(id)=>projection::job(&self.instance,&runtime.job(&id)?),
                Query::Open(id)=>projection::job(&self.instance,&runtime.open_recording(&id)?),
                Query::Close(id)=>{runtime.close_recording_inspection(&id)?;json!({"closed":true,"inspection_id":id})},
                Query::Page(id,first,limit)=>projection::job(&self.instance,&runtime.read_recording(&id,first,limit)?),
                Query::Save(token,revision)=>projection::snapshot(&self.instance,runtime.save_recording(token,revision)?),
                Query::Discard(token,revision)=>projection::snapshot(&self.instance,runtime.discard_recording(token,revision)?),
            })
        }) {Ok(value)=>result(value),Err(error)=>execution_error(error)})
    }

    pub(crate) fn call_tool(&mut self, name: &str, raw: &RawValue) -> Result<Value, String> {
        if !self
            .tool_catalogue()
            .iter()
            .any(|tool| tool["name"] == name)
        {
            return Err("tool unavailable under this launch policy".into());
        }
        let allowed_tools = self.tool_catalogue();
        if let Backend::Desktop(client) = &mut self.backend {
            let mut response = client.call_tool(name, raw)?;
            if name == "cansim_capabilities"
                && let Some(capabilities) = response.get_mut("structuredContent")
            {
                // Desktop grant and local launch restriction both apply. Do
                // not report write permission merely because the host has it.
                capabilities["read_only"] =
                    json!(!self.allow_control && !self.allow_physical_capture);
                capabilities["physical_capture_control"] = json!(self.allow_physical_capture);
                capabilities["tools"] = json!(
                    allowed_tools
                        .iter()
                        .map(|t| t["name"].clone())
                        .collect::<Vec<_>>()
                );
                return Ok(result(capabilities.clone()));
            }
            if name == "cansim_workflow_guide" && response["isError"] == false {
                // The host validates access; the local launch may expose fewer tools.
                return Ok(result(crate::workflow_guide::guide(&allowed_tools)));
            }
            return Ok(response);
        }
        self.require_live()?;
        if matches!(
            name,
            "cansim_configured_archive_save"
                | "cansim_configured_archive_list"
                | "cansim_configured_archive_open"
                | "cansim_configured_archive_job"
                | "cansim_configured_archive_page"
                | "cansim_configured_archive_query"
                | "cansim_configured_inspect"
                | "cansim_configured_start"
                | "cansim_configured_operate"
                | "cansim_configured_stop"
                | "cansim_configured_page"
        ) {
            return Ok(match self.configured_call(name, raw) {
                Ok(value) => result(value),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_workflow_guide" {
            let _: Empty = params(Some(raw))?;
            return Ok(result(crate::workflow_guide::guide(&allowed_tools)));
        }
        if name.starts_with("cansim_capture_") && name != "cansim_capture_workspace_inspect" {
            let api = self
                .capture
                .as_ref()
                .ok_or("physical capture capability unavailable")?;
            return Ok(match api.call(name, raw) {
                Ok(value) => result(value),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_capture_workspace_inspect" {
            let input: Document = params(Some(raw))?;
            return Ok(
                match crate::inspect_capture_workspace_json(&input.document) {
                    Ok(value) => result(value),
                    Err(error) => execution_error(error),
                },
            );
        }
        if name == "cansim_jira_ticket_prepare" {
            let input: JiraTicketInput = params(Some(raw))?;
            return Ok(
                match crate::jira_ticket_prepare(
                    &input.site_label,
                    &input.issue_key,
                    input.acceptance_field.as_deref(),
                    &input.document,
                    input.result_text.as_deref(),
                ) {
                    Ok(report) => result(report),
                    Err(error) => execution_error(error),
                },
            );
        }
        if name == "cansim_blf_inspect" {
            let input: BinaryDocument = params(Some(raw))?;
            return Ok(match crate::inspect_blf_json(&input.data_base64) {
                Ok(value) => result(value),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_blf_export" {
            let input: BinaryExport = params(Some(raw))?;
            return Ok(
                match crate::export_blf_json(&input.data_base64, input.accept_metadata_loss) {
                    Ok(value) => result(value),
                    Err(error) => execution_error(error),
                },
            );
        }

        if name == "cansim_asc_inspect" {
            let input: Document = params(Some(raw))?;
            return Ok(match crate::inspect_asc_json(&input.document) {
                Ok(value) => result(value),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_asc_export" {
            let input: TraceExport = params(Some(raw))?;
            return Ok(
                match crate::export_asc_json(&input.document, input.accept_metadata_loss) {
                    Ok(value) => result(value),
                    Err(error) => execution_error(error),
                },
            );
        }

        if name == "cansim_arxml_inspect" {
            params::<Empty>(Some(raw))?;
            let info = match &mut self.backend {
                Backend::Standalone(owner) => Ok(owner.arxml_selection()),
                Backend::Shared { owner, lease } => {
                    owner.access(lease, |guard| guard.arxml_selection())
                }
                Backend::Desktop(_) => unreachable!("desktop calls are forwarded"),
            };
            return Ok(match info {
                Ok(info) => result(projection::arxml_selection(&info)),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_arxml_decode" {
            params::<Empty>(Some(raw))?;
            let report = match &mut self.backend {
                Backend::Standalone(owner) => owner.project_arxml(),
                Backend::Shared { owner, lease } => {
                    owner.access(lease, |guard| guard.project_arxml())
                }
                Backend::Desktop(_) => unreachable!("desktop calls are forwarded"),
            };
            return Ok(match report {
                Ok(report) => result(projection::arxml_trace(&report)),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_arxml_watch" {
            let input: ArxmlWatch = params(Some(raw))?;
            let token = self.token(&input.session_token)?;
            let revision = self
                .revision(Some(input.expected_revision))?
                .expect("supplied revision");
            let selection = input.expected_selection_revision.parse::<u64>().map_err(
                |_| "expected_selection_revision must be a canonical decimal u64 string",
            )?;
            if selection.to_string() != input.expected_selection_revision {
                return Err(
                    "expected_selection_revision must be a canonical decimal u64 string".into(),
                );
            }
            let instance = self.instance.clone();
            let report = match &mut self.backend {
                Backend::Standalone(owner) => {
                    owner.watch_arxml(&instance, token, revision, selection)
                }
                Backend::Shared { owner, lease } => owner.access(lease, |guard| {
                    guard.watch_arxml(&instance, token, revision, selection)
                }),
                Backend::Desktop(_) => unreachable!("desktop calls are forwarded"),
            };
            return Ok(match report {
                Ok(report) => result(crate::virtual_arxml_watch_json(&report)),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_arxml_select" || name == "cansim_arxml_clear" {
            let (session_token, expected_revision, selection_revision, prepared) = if name
                == "cansim_arxml_select"
            {
                let input: ArxmlSelect = params(Some(raw))?;
                // Potentially costly parsing occurs before the owner mutex;
                // the lease and exact revisions are checked again at install.
                let prepared = match cansim_application::prepare_virtual_arxml(&input.document) {
                    Ok(value) => value,
                    Err(error) => return Ok(execution_error(error)),
                };
                (
                    input.session_token,
                    input.expected_revision,
                    input.expected_selection_revision,
                    Some(prepared),
                )
            } else {
                let input: ArxmlClear = params(Some(raw))?;
                (
                    input.session_token,
                    input.expected_revision,
                    input.expected_selection_revision,
                    None,
                )
            };
            let token = self.token(&session_token)?;
            let revision = self
                .revision(Some(expected_revision))?
                .expect("supplied revision");
            let selection = selection_revision.parse::<u64>().map_err(
                |_| "expected_selection_revision must be a canonical decimal u64 string",
            )?;
            if selection.to_string() != selection_revision {
                return Err(
                    "expected_selection_revision must be a canonical decimal u64 string".into(),
                );
            }
            let info = match (&mut self.backend, prepared) {
                (Backend::Standalone(owner), Some(definition)) => {
                    owner.install_arxml(token, revision, selection, definition)
                }
                (Backend::Standalone(owner), None) => owner.clear_arxml(token, revision, selection),
                (Backend::Shared { owner, lease }, Some(definition)) => owner
                    .access(lease, |guard| {
                        guard.install_arxml(token, revision, selection, definition)
                    }),
                (Backend::Shared { owner, lease }, None) => {
                    owner.access(lease, |guard| guard.clear_arxml(token, revision, selection))
                }
                (Backend::Desktop(_), _) => unreachable!("desktop calls are forwarded"),
            };
            return Ok(match info {
                Ok(info) => result(projection::arxml_selection(&info)),
                Err(error) => execution_error(error),
            });
        }
        if name.starts_with("cansim_recording") || name == "cansim_job_inspect" {
            return self.recording_tool(name, raw);
        }
        if name == "cansim_capabilities" {
            params::<Empty>(Some(raw))?;
            let (instance, revision, snapshot) = self.view()?;
            let shared = self.is_shared();
            let mut capabilities = json!({"api_version":1,"mode":"virtual","read_only":!self.allow_control,
                "instance_id":instance,"revision":revision.to_string(),"has_workspace":snapshot.is_some(),
                "session_ownership":if shared {"shared_desktop"} else {"standalone"},
                "workspace_versions":[1,2,3],"profile":"motor-target-v1","same_engine_as":if shared {"desktop Bench; exact shared application owner"} else {"desktop Bench MotorWorkspaceSession; independent owner"},
                "tools":allowed_tools.iter().map(|t| t["name"].clone()).collect::<Vec<_>>(),
                "limits":{"message_bytes":65536,"messages_per_connection":4096,"document_bytes":16384,"project_document_bytes":49152,"servo_bench_document_bytes":cansim_workspace_local::MAX_SERVO_WORKBENCH_BYTES,"motor_project_document_bytes":49152,"arxml_document_bytes":32768,"raw_rows":64,"operation_receipts":64,"virtual_duration_ms":60000,"input_actions":256,"advance_ms":[1,1000]},
                "unavailable": if shared { vec!["physical control","serial access","filesystem tools","runtime Python","recording save/reopen","real-time pacing","asynchronous tasks"] } else { vec!["physical control","serial access","filesystem tools","runtime Python","recording save/reopen","GUI session attachment","real-time pacing","asynchronous tasks"] },
                "privacy":if shared {"Explicitly enabled authenticated loopback bridge to the desktop; MCP remains stdio. Client may send results to its model provider. No server upload."} else {"Only stdio to the launching client. That client may send results to its provider. No server network listener or upload."},
                "cancellation":if shared {"Serialized bounded synchronous calls; cancellation cannot preempt or roll back completed work. EOF leaves the desktop run intact. Inspect after lost replies; never automatically retry mutations. Unique request IDs are required."} else {"Serialized bounded synchronous calls; cancellation does not preempt or roll back completed work. EOF drops this in-memory session. No automatic retries; request IDs must be unique within connection."}
            });
            if self.recording_jobs() {
                capabilities["recording_jobs"] = json!(true);
                capabilities["limits"]["recordings"] = json!(8);
                capabilities["limits"]["catalog_candidates"] = json!(128);
                capabilities["limits"]["job_results"] = json!(16);
                capabilities["limits"]["reader_inspections"] = json!(4);
                capabilities["limits"]["recording_page_facts"] = json!(256);
                capabilities["unavailable"] = json!([
                    "physical control",
                    "serial access",
                    "filesystem tools",
                    "runtime Python",
                    "real-time pacing",
                    "MCP tasks"
                ]);
                capabilities["cancellation"] = json!(
                    "One application job/no queue; Busy refuses all competing mutations including Stop. Admission is not completion. Inspect retained jobs after lost replies. Revocation prevents new admissions but admitted work may finish. EOF does not cancel, Stop or Save. No automatic retry or OS-write preemption."
                );
            }
            if self.has_capture() {
                capabilities["mode"] = json!("virtual_and_physical_capture");
                capabilities["read_only"] =
                    json!(!self.allow_control && !self.allow_physical_capture);
                capabilities["physical_capture_control"] = json!(self.allow_physical_capture);
                capabilities["capture_grant"] = json!(
                    "Inspect cansim_capture_status: tool availability is not an enabled workspace grant."
                );
                capabilities["unavailable"] = json!([
                    "application transmission",
                    "reset/flash",
                    "AI self-approval",
                    "arbitrary filesystem paths",
                    "runtime Python"
                ]);
                capabilities["limits"]["capture_page_records"] = json!(32);
                capabilities["limits"]["capture_lifetime_ms"] = json!([1, 30000]);
                capabilities["limits"]["recorded_capture_lifetime_ms"] = json!([1, 30000]);
                capabilities["limits"]["capture_recording_bytes"] = json!([4096, 4294967296u64]);
            }
            return Ok(result(capabilities));
        }
        if name == "cansim_virtual_project_validate" {
            let input: Document = params(Some(raw))?;
            return Ok(
                match cansim_workspace_local::parse_virtual_project_json(input.document.as_bytes())
                {
                    Ok(project) => {
                        let spec = project.spec();
                        result(
                            json!({"api_version":1,"valid":true,"executable":false,"mode":"virtual","project_id":spec.project_id,"revision":spec.revision.to_string(),"name":spec.name,"version":spec.version,"network_count":spec.networks.len(),"participant_count":spec.participants.len(),"connection_count":spec.connections.len(),"evidence":"Topology validation only; ECU behavior, session execution, LIN and physical bindings are not implemented by this operation."}),
                        )
                    }
                    Err(error) => execution_error(error),
                },
            );
        }
        if name == "cansim_virtual_motor_project_validate" {
            let input: Document = params(Some(raw))?;
            return Ok(
                match cansim_workspace_local::parse_virtual_motor_project_json(
                    input.document.as_bytes(),
                ) {
                    Ok(project) => {
                        let spec = project.project().spec();
                        result(
                            json!({"api_version":1,"valid":true,"executable":"isolated_virtual_motor_fixture","profile":"motor-target-v1","project_id":spec.project_id,"revision":spec.revision.to_string(),"network_count":spec.networks.len(),"participant_count":spec.participants.len(),"connection_count":spec.connections.len(),"binding_count":project.bindings().len(),"evidence":"Validated inert project only; no run, recording, physical bus, CAN FD behavior or LIN."}),
                        )
                    }
                    Err(error) => execution_error(error),
                },
            );
        }
        if name == "cansim_arxml_matrix_inspect" {
            let input: Document = params(Some(raw))?;
            return Ok(
                match cansim_application::inspect_arxml_matrix(&input.document) {
                    Ok(matrix) => result(projection::arxml_matrix(&matrix)),
                    Err(error) => execution_error(error),
                },
            );
        }
        if name == "cansim_servo_bench_prepare" {
            let input: ServoBenchDraft = params(Some(raw))?;
            let prepared = cansim_workspace_local::prepare_servo_workbench_json(input.document.as_bytes(), input.workspace_document.as_deref().map(str::as_bytes)).and_then(|bench| {
                let document = String::from_utf8(cansim_workspace_local::serialize_servo_workbench_json(&bench)?).map_err(|e|e.to_string())?;
                let virtual_document = if bench.spec().version == 4 { None } else { Some(cansim_workspace_local::servo_workbench_virtual_json(&bench)?) };
                Ok(json!({"api_version":1,"ownership":"inert_draft","document":document,"virtual_document":virtual_document,"execution_profile":if bench.spec().version == 4 {"configured_virtual_nodes"} else {"legacy_motor_or_configured_nodes"},"physical_control":"not_available_via_mcp","provider_validation":"deferred_to_native_adapter"}))
            });
            return Ok(match prepared {
                Ok(value) => result(value),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_servo_panel_create" {
            let input: ServoPanelDraft = params(Some(raw))?;
            let draft = cansim_application::ServoPanelDraft {
                panel_title: input.panel_title,
                low_label: input.low_label,
                low_target_ticks: input.low_target_ticks,
                high_label: input.high_label,
                high_target_ticks: input.high_target_ticks,
            };
            let document = cansim_application::build_servo_panel(&draft)
                .and_then(|definition| {
                    cansim_workspace_local::serialize_motor_panel_workspace_json(&definition)
                })
                .and_then(|bytes| String::from_utf8(bytes).map_err(|error| error.to_string()));
            return Ok(match document {
                Ok(document) => result(
                    json!({"api_version":1,"ownership":"inert_draft","profile":"motor-target-v1","document":document}),
                ),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_configured_measurement_run" {
            let input: ConfiguredMeasurement = params(Some(raw))?;
            let report =
                cansim_workspace_local::parse_servo_workbench_json(input.document.as_bytes())
                    .and_then(|bench| {
                        cansim_workspace_local::run_configured_operations(&bench, &input.operations)
                    })
                    .map(|report| {
                        cansim_workspace_local::configured_measurement_json(
                            &report,
                            &cansim_workspace_local::configured_document_sha256(
                                input.document.as_bytes(),
                            ),
                        )
                    });
            return Ok(match report {
                Ok(report) => {
                    let response = result(report);
                    // The bridge serializes this object again. Reserve ample envelope and escaping space.
                    if response.to_string().len() > 120_000 {
                        execution_error("configured measurement result exceeds 120000-byte limit; reduce operations or traffic".into())
                    } else {
                        response
                    }
                }
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_servo_bench_network_check" {
            let input: Document = params(Some(raw))?;
            return Ok(match crate::check_servo_bench_network(&input.document) {
                Ok(report) => result(report),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_virtual_project_probe" {
            let input: Document = params(Some(raw))?;
            let report =
                cansim_workspace_local::parse_virtual_project_json(input.document.as_bytes())
                    .and_then(|project| cansim_application::VirtualProjectProbe::start(&project))
                    .and_then(cansim_application::VirtualProjectProbe::run);
            return Ok(match report {
                Ok(report) => result(json!({
                    "api_version":1,"ownership":"isolated_probe","project_id":report.project_id,
                    "project_revision":report.project_revision.to_string(),"clock":"session_virtual_nanoseconds",
                    "observations":projection::probe_observations(&report.observations),
                    "deliveries":projection::probe_deliveries(&report.deliveries),
                    "empty_networks":report.empty_networks,"evidence":"Fixed virtual probe facts, not ECU behavior, a shared run, replay, wire arbitration or hardware capture."
                })),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_virtual_two_motor_demo" {
            let input: TwoMotorDemo = params(Some(raw))?;
            let report =
                cansim_application::bundled_two_motor_project(input.target_a, input.target_b)
                    .and_then(cansim_application::VirtualMotorProjectRun::run);
            return Ok(match report {
                Ok(report) => result(crate::virtual_motor_project_report_json(&report)),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_virtual_motor_project_run" {
            let input: Document = params(Some(raw))?;
            let report =
                cansim_workspace_local::parse_virtual_motor_project_json(input.document.as_bytes())
                    .and_then(|project| project.start())
                    .and_then(cansim_application::VirtualMotorProjectRun::run);
            return Ok(match report {
                Ok(report) => result(crate::virtual_motor_project_report_json(&report)),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_virtual_lin_demo" {
            let _: Empty = params(Some(raw))?;
            return Ok(match cansim_application::virtual_lin_demo() {
                Ok(report) => result(crate::virtual_lin_demo_json(&report)),
                Err(error) => execution_error(error),
            });
        }
        if matches!(name, "cansim_scenario_validate" | "cansim_scenario_run") {
            let input: Document = params(Some(raw))?;
            let response = if name == "cansim_scenario_run" {
                cansim_workspace_local::run_scenario_json(&input.document)
            } else {
                cansim_workspace_local::validate_scenario_json(&input.document)
            };
            return Ok(match response {
                Ok(v) => result(v),
                Err(e) => execution_error(e),
            });
        }
        if name == "cansim_local_ticket_compare" {
            let input: LocalTicketBatch = params(Some(raw))?;
            let cases: Vec<_> = input.cases.iter().map(String::as_str).collect();
            return Ok(
                match cansim_application::compare_local_ticket_named(
                    &input.baseline,
                    &input.candidate,
                    &cases,
                ) {
                    Ok(report) => result(crate::local_ticket_batch_json(&report)),
                    Err(error) => execution_error(error),
                },
            );
        }
        if name == "cansim_local_ticket_run" {
            let input: LocalTicket = params(Some(raw))?;
            return Ok(
                match cansim_application::run_local_ticket_named(&input.model, &input.case) {
                    Ok(report) => result(crate::local_ticket_report_json(&report)),
                    Err(error) => execution_error(error),
                },
            );
        }
        if name == "cansim_virtual_fd_arxml_demo" {
            let _: Empty = params(Some(raw))?;
            return Ok(match cansim_application::virtual_fd_arxml_demo() {
                Ok(report) => result(crate::virtual_fd_arxml_report_json(&report)),
                Err(error) => execution_error(error),
            });
        }
        if name == "cansim_virtual_can_lin_demo" {
            let _: Empty = params(Some(raw))?;
            return Ok(match cansim_application::virtual_can_lin_demo() {
                Ok(report) => result(crate::virtual_can_lin_report_json(&report)),
                Err(error) => execution_error(error),
            });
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
            "cansim_virtual_input" => {
                let input: Input = params(Some(raw))?;
                if input.input_id.is_empty() || input.input_id.len() > 64 || input.value > 1000 {
                    return Err("input_id or value is outside input limits".into());
                }
                (
                    input.session_token,
                    self.revision(input.expected_revision)?,
                    VirtualAutomationOperation::Input {
                        input_id: input.input_id,
                        value: input.value,
                    },
                )
            }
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

impl McpServer {
    pub(crate) fn has_capture(&self) -> bool {
        match &self.backend {
            Backend::Desktop(c) => c.info().capture_available,
            _ => self.capture.is_some(),
        }
    }
    pub(crate) fn tool_catalogue(&self) -> Vec<Value> {
        let mut list = catalogue(self.allow_control, self.is_shared(), self.recording_jobs());
        if self.has_configured() {
            let decimal = json!({"type":"string","maxLength":20,"pattern":"^[0-9]+$"});
            let scope = json!({"type":"object","additionalProperties":false,"properties":{"instance":{"type":"string","maxLength":128},"revision":decimal},"required":["instance","revision"]});
            list.push(tool("cansim_configured_inspect", "Inspect the same configured virtual run used by the desktop. Passive; scope plus current session or null. Latest 128 observations/decisions with retained/omitted counts; use page for earlier observations. Does not start, advance or grant access.",json!({}),&[],true));
            list.push(tool("cansim_configured_page", "Read an immutable append-only observation range from the exact current configured run. No time advance. Offset is a zero-based observation index, not journal sequence. Stopped/replaced handles refuse; limit 1..128.",json!({"session_id":{"type":"string"},"offset":{"type":"integer","minimum":0},"limit":{"type":"integer","minimum":1,"maximum":128}}),&["session_id","offset","limit"],true));
            list.push(tool("cansim_configured_archive_list", "Admit background discovery of at most 128 host-directory configured recordings (scan cap 4096). Candidates are unverified until Open. Poll returned job ID; inspect latest job after a lost reply. No client paths or engine mutation.",json!({}),&[],true));
            list.push(tool("cansim_configured_archive_open", "Admit background verification/reopen of a host-directory stopped configured recording ID. Poll job; returns frozen definition, original evidence and historical disposition, never a new simulation. Damaged/pending artifacts refuse. Result projection retains latest 128 observations/decisions; use archive_page with this Open job ID for earlier rows.",json!({"recording_id":{"type":"string","pattern":"^[0-9a-f]{64}$"}}),&["recording_id"],true));
            list.push(tool("cansim_configured_archive_page", "Read original historical observations, decisions or bound signal samples from an exact completed Open job. No file reread or engine access. Zero-based offset, limit 1..128; original sequence/time retained. Expired job receipts refuse: explicitly reopen the recording ID.",json!({"job_id":{"type":"string"},"field":{"enum":["observations","decisions","signal_samples"]},"offset":{"type":"integer","minimum":0},"limit":{"type":"integer","minimum":1,"maximum":128}}),&["job_id","field","offset","limit"],true));
            list.push(tool("cansim_configured_archive_query", "Filter original observations from an exact completed Open job. Read-only; no replay, disk reread or live source access. Exact source/standard CAN ID, preserving Classic/FD metadata, inclusive virtual nanoseconds as u64 decimal strings. Offset counts matches, limit 1..128. Original sequence/time returned as strings; empty means no match in this retained snapshot only. Expired jobs require explicit reopen.",json!({"job_id":{"type":"string"},"filter":{"type":"object","properties":{"source":{"type":"string","minLength":1,"maxLength":64},"can_id":{"type":"integer","minimum":0,"maximum":2047},"from_ns":{"type":"string","pattern":"^[0-9]{1,20}$"},"to_ns":{"type":"string","pattern":"^[0-9]{1,20}$"}},"additionalProperties":false},"offset":{"type":"integer","minimum":0},"limit":{"type":"integer","minimum":1,"maximum":128}}),&["job_id","filter","offset","limit"],true));
            list.push(tool("cansim_configured_archive_job", "Passively inspect an exact recording job: running/complete/failed, result/error. At most 16 receipts; latest is also in configured inspect. Admission is not completion. No retries, cancellation, deletion or source mutation.",json!({"job_id":{"type":"string"}}),&["job_id"],true));
            if self.allow_control {
                list.push(tool("cansim_configured_archive_save", "Admit a background create-new save of the exact stopped configured run and frozen document, using inspected scope/session_id. Poll job. Never overwrites; writer failure preserves source report. Not continuous/crash-time recording. Admitted jobs may finish after access is disabled.",json!({"scope":scope,"session_id":{"type":"string"}}),&["scope","session_id"],false));
                list.push(tool("cansim_configured_start", "Start the desktop's configured virtual run from inline bench JSON and exact inspected scope. Rejects an occupied owner. No Python/files/hardware. No portable signal binding is installed by this operation. Failed or lost replies require inspect, never automatic retry.",json!({"scope":scope,"document":{"type":"string","maxLength":32768}}),&["scope","document"],false));
                list.push(tool("cansim_configured_operate", "Send a configured on-demand node or advance explicit virtual time on the exact shared run/revision. Admitted errors consume revision and may retain a partial prefix; inspect after error/lost reply. Does not change the project or grant hardware authority.",json!({"scope":scope,"session_id":{"type":"string"},"operation":{"oneOf":[{"type":"object","properties":{"kind":{"const":"send"},"nodeId":{"type":"string"}},"required":["kind","nodeId"],"additionalProperties":false},{"type":"object","properties":{"kind":{"const":"advance"},"deltaMs":{"type":"integer","minimum":0,"maximum":1000}},"required":["kind","deltaMs"],"additionalProperties":false}]}}),&["scope","session_id","operation"],false));
                list.push(tool("cansim_configured_stop", "Stop and release the exact shared configured virtual run at inspected revision. Returns its final bounded observations; not a recording save. Does not stop another run or any hardware.",json!({"scope":scope,"session_id":{"type":"string"}}),&["scope","session_id"],false));
            }
            for entry in list.iter_mut().filter(|e| {
                matches!(
                    e["name"].as_str(),
                    Some("cansim_configured_archive_list" | "cansim_configured_archive_open")
                )
            }) {
                entry["annotations"]["idempotentHint"] = json!(false);
            }
        }
        if !self.has_capture() {
            return list;
        }
        let decimal = json!({"type":"string","maxLength":20,"pattern":"^[0-9]+$"});
        let scope = json!({"type":"object","additionalProperties":false,"properties":{"instance":decimal,"revision":decimal,"grant_epoch":decimal},"required":["instance","revision","grant_epoch"]});
        let attempt = json!({"scope":scope,"attempt":decimal});
        list.push(tool("cansim_capture_status","Inspect the exact shared capture workspace, reviewed target, grant, retained attempt, source fault, Stop confirmation independent recording counters/failure/finalization, live first_record offset and archive job. No source opening or permission change.",json!({}),&[],true));
        list.push(tool("cansim_capture_page","Read at most32 original/classified records from the retained attempt. Recorded mode retains a rolling window; null starts at first_record. Stale cursors explicitly refuse; inspect status and deliberately restart paging if accepting that gap. Full admitted CAN/FD identity is separate from raw bytes, diagnostic and unadmitted data. Host/device software clocks are not wire time. No port open.",json!({"scope":scope,"attempt":decimal,"cursor":{"type":["object","null"],"properties":{"session":decimal,"next":{"type":"integer","minimum":0}},"required":["session","next"],"additionalProperties":false},"limit":{"type":"integer","minimum":1,"maximum":32}}),&["scope","attempt","limit"],true));
        list.push(tool("cansim_capture_recordings","Start background discovery of up to 128 unverified incremental C5 recordings in the host recording directory (4096 entries scanned). Returns job_id; poll recording_job. Available without physical-control permission; never opens a device. One storage query at a time; inspect recording_job in capture_status after lost reply. No client path.",json!({}),&[],true));
        list.push(tool("cansim_capture_recording_page","Start background verification and read at most32 original records from a listed recording_id at zero-based start. Poll job; result reports verified prefix, recovery and terminal summary separately. Damaged/incomplete recordings never prove Stop. No source access or arbitrary path; earlier live-evicted rows may be available here.",json!({"recording_id":{"type":"string","pattern":"^[0-9a-f]{64}$"},"start":{"type":"integer","minimum":0},"limit":{"type":"integer","minimum":1,"maximum":32}}),&["recording_id","start","limit"],true));
        list.push(tool("cansim_capture_recording_job","Inspect a background C5 file query by job_id; running/complete/failed, result/error. Latest is also in capture_status. Last 16 jobs retained. No source mutation, retry or cancellation.",json!({"job_id":{"type":"string"}}),&["job_id"],true));
        if self.allow_physical_capture {
            let target = json!({"type":"object","additionalProperties":false,"properties":{"network":{"type":"string","maxLength":64},"provider":{"type":"string","maxLength":64},"endpoint":{"type":"string","maxLength":256},"channel":{"type":"integer","minimum":0,"maximum":255},"nominal_bitrate_bps":{"type":"integer","minimum":1},"data_bitrate_bps":{"type":["integer","null"],"minimum":1}},"required":["network","provider","endpoint","channel","nominal_bitrate_bps"]});
            list.push(tool("cansim_capture_start","Request one finite physical receive attempt only under an existing operator grant. Exact scope/target/next ordinal required. Single-use grant is consumed before scheduling; failure is not refunded. Maximum lifetime is a hard resource bound, not automatic confirmed Stop. No application TX/reset/retry. Inspect after uncertain reply.",json!({"scope":scope,"target":target,"attempt":decimal,"lifetime_ms":{"type":"integer","minimum":1,"maximum":30000}}),&["scope","target","attempt","lifetime_ms"],false));
            list.push(tool("cansim_capture_start_recorded","Start physical reception with a rolling live history and incremental recording in the host directory. Same exact target, operator grant and next attempt as finite Start. Duration must fit the provider limit returned by capture status (currently 30 seconds for C5). Storage creation precedes port opening; inspect status for completion/failure. Recording budget/backpressure/failure closes recording, not reception. Request Stop before lifetime expiry; no automatic reconnect, application TX or reset. No client path.",json!({"scope":scope,"target":target,"attempt":decimal,"lifetime_ms":{"type":"integer","minimum":1,"maximum":86400000},"max_bytes":{"type":"integer","minimum":4096,"maximum":4294967296u64}}),&["scope","target","attempt","lifetime_ms","max_bytes"],false));
            for (name, description) in [
                (
                    "cansim_capture_stop",
                    "Request Stop for the exact retained attempt under its still-live grant. Request acceptance is not Stop confirmation; inspect status. Revocation/fault refuses. No retry, reset or actuator-stop claim.",
                ),
                (
                    "cansim_capture_export",
                    "Start one archive job for the collected receipt in the host-owned recording directory. No client path or overwrite. Source origin is host supplied. Poll capture status; complete storage never restores source health.",
                ),
                (
                    "cansim_capture_release",
                    "Explicitly release the exact collected in-memory receipt. Pending source/export/recording finalization refuses. Saved files and fault latch remain; this does not enable the next capture.",
                ),
            ] {
                list.push(tool(
                    name,
                    description,
                    attempt.clone(),
                    &["scope", "attempt"],
                    false,
                ));
            }
        }
        for entry in &mut list {
            if matches!(
                entry["name"].as_str(),
                Some("cansim_capture_recordings" | "cansim_capture_recording_page")
            ) {
                entry["annotations"]["idempotentHint"] = json!(false);
            }
            if entry["name"].as_str().is_some_and(|n| {
                n.starts_with("cansim_capture_") && n != "cansim_capture_workspace_inspect"
            }) {
                entry["annotations"]["openWorldHint"] = json!(true);
            }
        }
        list
    }
}
