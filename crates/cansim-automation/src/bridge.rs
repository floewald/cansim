//! Explicitly enabled, authenticated loopback transport. Not an HTTP/MCP server.
//! The stdio adapter is the only MCP surface; this private protocol forwards
//! tools to the desktop's exact virtual application owner.

use crate::{DesktopOwner, MAX_MESSAGE_BYTES, MAX_MESSAGES, McpServer};
use serde::{Deserialize, Serialize};
use serde_json::{Value, value::RawValue};
use std::{
    collections::HashSet,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

const IO_TIMEOUT: Duration = Duration::from_millis(500);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_REPLY_BYTES: usize = 262_144;

fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeInfo {
    pub instance_id: String,
    pub allow_control: bool,
    #[serde(default)]
    pub recording_jobs: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub capture_available: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub configured_available: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub allow_physical_capture: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: u32,
    token: String,
    request_id: String,
    operation: Operation,
}

#[derive(Serialize, Deserialize)]
// Externally tagged variants keep RawValue on serde_json's direct parser;
// internally tagged enums buffer values and cannot preserve duplicate fields.
#[serde(deny_unknown_fields)]
enum Operation {
    Hello,
    HelloCompact,
    Tool {
        name: String,
        arguments: Box<RawValue>,
    },
    ToolCompact {
        name: String,
        arguments: Box<RawValue>,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum Reply {
    Ok { value: Value },
    OkCompact { value: Value },
    Error { message: String },
}

fn compact_success(value: Value) -> Reply {
    if let Some(content) = value.get("structuredContent") {
        let expected = serde_json::json!({"content":[{"type":"text","text":content.to_string()}],"structuredContent":content,"isError":false});
        if value == expected {
            return Reply::OkCompact {
                value: content.clone(),
            };
        }
    }
    Reply::Ok { value }
}

fn expand_reply(reply: Reply) -> Result<Value, String> {
    match reply {
        Reply::Ok { value } => Ok(value),
        Reply::OkCompact { value } => Ok(
            serde_json::json!({"content":[{"type":"text","text":value.to_string()}],"structuredContent":value,"isError":false}),
        ),
        Reply::Error { message } => Err(message),
    }
}

fn random_secret() -> Result<String, String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| "OS random source unavailable")?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn authenticated(actual: &str, expected: &str) -> bool {
    actual.len() == 64
        && actual
            .bytes()
            .zip(expected.bytes())
            .fold(0, |sum, (a, b)| sum | (a ^ b))
            == 0
}

fn endpoint(value: &str) -> Result<SocketAddr, String> {
    let address: SocketAddr = value.parse().map_err(|_| "invalid desktop endpoint")?;
    if !matches!(address, SocketAddr::V4(v4) if *v4.ip() == Ipv4Addr::LOCALHOST && v4.port() != 0) {
        return Err("desktop endpoint must be127.0.0.1 with a nonzero port".into());
    }
    Ok(address)
}

// Absolute deadlines prevent a slow peer from extending per-read/write timeouts.
fn read_message(
    stream: &mut TcpStream,
    limit: usize,
    timeout: Duration,
) -> Result<Vec<u8>, String> {
    let started = Instant::now();
    let deadline = started + timeout;
    let mut bytes = Vec::new();
    let mut buffer = [0; 2048];
    loop {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or("desktop read deadline exceeded")?;
        stream
            .set_read_timeout(Some(remaining))
            .map_err(|error| format!("desktop read setup failed [kind={:?} os={:?} elapsed_us={} remaining_ns={} received_bytes={}]", error.kind(), error.raw_os_error(), started.elapsed().as_micros(), remaining.as_nanos(), bytes.len()))?;
        let count = stream
            .read(&mut buffer)
            .map_err(|error| format!("desktop read failed or timed out [kind={:?} os={:?} elapsed_us={} remaining_ns={} received_bytes={}]", error.kind(), error.raw_os_error(), started.elapsed().as_micros(), remaining.as_nanos(), bytes.len()))?;
        if count == 0 {
            return Err("desktop message incomplete".into());
        }
        if bytes.len() + count > limit {
            return Err("desktop message size limit exceeded".into());
        }
        bytes.extend_from_slice(&buffer[..count]);
        if let Some(end) = bytes.iter().position(|&b| b == b'\n') {
            if end + 1 != bytes.len() {
                return Err("one desktop request per connection required".into());
            }
            return Ok(bytes);
        }
    }
}

fn write_message(
    stream: &mut TcpStream,
    value: &impl Serialize,
    limit: usize,
    timeout: Duration,
) -> Result<(), String> {
    let mut bytes = serde_json::to_vec(value).map_err(|_| "desktop reply serialization failed")?;
    bytes.push(b'\n');
    if bytes.len() > limit {
        return Err("desktop message size limit exceeded".into());
    }
    let deadline = Instant::now() + timeout;
    let mut offset = 0;
    while offset < bytes.len() {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or("desktop write deadline exceeded")?;
        stream
            .set_write_timeout(Some(remaining))
            .map_err(|_| "desktop write setup failed")?;
        let count = stream
            .write(&bytes[offset..])
            .map_err(|_| "desktop write failed or timed out")?;
        if count == 0 {
            return Err("desktop connection closed".into());
        }
        offset += count;
    }
    Ok(())
}

fn write_reply(stream: &mut TcpStream, reply: &Reply) {
    let sent = write_message(stream, reply, MAX_REPLY_BYTES, IO_TIMEOUT);
    if sent
        .as_ref()
        .is_err_and(|error| error == "desktop message size limit exceeded")
    {
        // The size check occurs before any bytes are written. A failed mutation
        // result is uncertain, so explicitly direct the client to inspect state.
        let error = Reply::Error { message: "desktop response exceeds size limit; operation may have completed, inspect state instead of retrying".into() };
        let _ = write_message(stream, &error, MAX_REPLY_BYTES, IO_TIMEOUT);
    }
}

/// Owns one temporary access grant. Dropping/revoking it does not Stop the run.
pub struct DesktopBridge {
    endpoint: String,
    token: String,
    owner: DesktopOwner,
    lease: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    capture: Option<crate::CaptureApi>,
    configured: Option<crate::ConfiguredOwner>,
}

impl DesktopBridge {
    pub fn start(owner: impl Into<DesktopOwner>, allow_control: bool) -> Result<Self, String> {
        Self::start_inner(owner.into(), allow_control, None, None)
    }
    pub fn start_with_configured(
        owner: impl Into<DesktopOwner>,
        allow_control: bool,
        configured: crate::ConfiguredOwner,
    ) -> Result<Self, String> {
        Self::start_inner(owner.into(), allow_control, None, Some(configured))
    }
    pub fn start_with_capture(
        owner: impl Into<DesktopOwner>,
        allow_control: bool,
        capture: crate::CaptureApi,
        allow_physical_capture: bool,
    ) -> Result<Self, String> {
        Self::start_inner(
            owner.into(),
            allow_control,
            Some((capture.connection()?, allow_physical_capture)),
            None,
        )
    }
    fn start_inner(
        owner: DesktopOwner,
        allow_control: bool,
        physical: Option<(crate::CaptureApi, bool)>,
        configured: Option<crate::ConfiguredOwner>,
    ) -> Result<Self, String> {
        let token = random_secret()?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .map_err(|_| "cannot bind desktop loopback bridge")?;
        listener
            .set_nonblocking(true)
            .map_err(|_| "cannot configure desktop bridge")?;
        let endpoint = listener
            .local_addr()
            .map_err(|_| "cannot inspect desktop bridge")?
            .to_string();
        let lease = Arc::new(AtomicBool::new(true));
        let mut facade = McpServer::shared(owner.clone(), lease.clone(), allow_control)?;
        let (capture, allow_physical_capture) =
            physical.map_or((None, false), |(api, allowed)| (Some(api), allowed));
        facade.capture = capture.clone();
        facade.configured = configured.clone();
        facade.allow_physical_capture = allow_physical_capture;
        let info = BridgeInfo {
            capture_available: capture.is_some(),
            configured_available: configured.is_some(),
            allow_physical_capture,
            instance_id: owner.access(&lease, |guard| Ok(guard.instance_id().to_owned()))?,
            allow_control,
            recording_jobs: owner.recording_jobs(),
        };
        let worker_token = token.clone();
        let worker_lease = lease.clone();
        let worker_owner = owner.clone();
        let worker = std::thread::Builder::new()
            .name("cansim-virtual-bridge".into())
            .spawn(move || {
                let mut seen = HashSet::new();
                while worker_lease.load(Ordering::Acquire) {
                    match listener.accept() {
                        Ok((mut stream, _)) => {
                            let reply = process(
                                &mut stream,
                                &worker_token,
                                &mut seen,
                                &mut facade,
                                &info,
                                &worker_owner,
                                &worker_lease,
                            );
                            // A lost response is uncertain, never a reason to replay.
                            write_reply(&mut stream, &reply);
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(5))
                        }
                        Err(_) => break,
                    }
                }
            })
            .map_err(|_| "cannot start desktop bridge")?;
        Ok(Self {
            endpoint,
            token,
            owner,
            lease,
            worker: Some(worker),
            capture,
            configured,
        })
    }

    #[must_use]
    pub fn endpoint(&self) -> String {
        self.endpoint.clone()
    }
    #[must_use]
    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn close(&mut self) -> Result<(), String> {
        // Same lock as every shared tool. Requests waiting behind this barrier
        // must recheck lease after obtaining the lock. No network I/O under it.
        // Synchronize revocation with configured admissions too. No locks are
        // nested: either owner may finish an already admitted call before close.
        let configured_poisoned = self.configured.as_ref().is_some_and(|owner| {
            owner
                .lock()
                .map(|_guard| self.lease.store(false, Ordering::Release))
                .is_err()
        });
        let physical_poisoned = self.capture.as_ref().is_some_and(|c| c.revoke().is_err());
        let poisoned =
            self.owner.revoke(&self.lease).is_err() || physical_poisoned || configured_poisoned;
        let failed = self
            .worker
            .take()
            .is_some_and(|worker| worker.join().is_err());
        if poisoned || failed {
            Err("desktop bridge closed with an internal owner/worker failure".into())
        } else {
            Ok(())
        }
    }
}

impl Drop for DesktopBridge {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

fn process(
    stream: &mut TcpStream,
    token: &str,
    seen: &mut HashSet<String>,
    facade: &mut McpServer,
    info: &BridgeInfo,
    owner: &DesktopOwner,
    lease: &AtomicBool,
) -> Reply {
    let result = (|| {
        // On macOS an accepted socket inherits the listener's nonblocking
        // mode. Normalize it before applying the bounded read/write deadlines;
        // otherwise a request that has not arrived yet fails immediately.
        stream
            .set_nonblocking(false)
            .map_err(|_| "desktop request: cannot configure socket")?;
        let bytes = read_message(stream, MAX_MESSAGE_BYTES, IO_TIMEOUT)
            .map_err(|error| format!("desktop request: {error}"))?;
        let request: Request =
            serde_json::from_slice(&bytes).map_err(|_| "invalid desktop request")?;
        if !authenticated(&request.token, token) {
            return Err("desktop access denied".into());
        }
        if request.request_id.is_empty() || request.request_id.len() > 128 || request.version != 1 {
            return Err("invalid desktop request metadata".into());
        }
        if seen.len() >= MAX_MESSAGES {
            return Err(
                "desktop request budget exhausted; explicitly disable/re-enable access".into(),
            );
        }
        if !seen.insert(request.request_id) {
            return Err("desktop request id reused; inspect instead of retrying".into());
        }
        match request.operation {
            Operation::Hello => owner
                .access(lease, |_| {
                    serde_json::to_value(info)
                        .map_err(|_| "desktop metadata serialization failed".into())
                })
                .map(|value| (value, false)),
            Operation::HelloCompact => owner.access(lease, |_| {
                Ok((serde_json::json!({"compact_reply": true}), false))
            }),
            Operation::Tool { name, arguments } => facade
                .call_tool(&name, &arguments)
                .map(|value| (value, false)),
            Operation::ToolCompact { name, arguments } => facade
                .call_tool(&name, &arguments)
                .map(|value| (value, true)),
        }
    })();
    match result {
        Ok((value, true)) => compact_success(value),
        Ok((value, false)) => Reply::Ok { value },
        Err(message) => Reply::Error { message },
    }
}

/// One-shot requests, no background task and no automatic reconnect/retry of a
/// request. A failed mutation reply requires passive recovery by the caller.
pub struct DesktopClient {
    endpoint: SocketAddr,
    token: String,
    nonce: String,
    next: u64,
    info: BridgeInfo,
    compact_reply: bool,
}

impl DesktopClient {
    pub fn connect(address: &str, token: &str) -> Result<Self, String> {
        let endpoint = endpoint(address)?;
        if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("invalid desktop credential".into());
        }
        let mut client = Self {
            endpoint,
            token: token.into(),
            nonce: random_secret()?,
            next: 0,
            info: BridgeInfo {
                instance_id: String::new(),
                allow_control: false,
                recording_jobs: false,
                capture_available: false,
                configured_available: false,
                allow_physical_capture: false,
            },
            compact_reply: false,
        };
        client.info = serde_json::from_value(client.request(Operation::Hello)?)
            .map_err(|_| "invalid desktop handshake")?;
        // A read-only probe is safe to decline on older strict protocol-v1
        // servers. Never retry a tool or mutation after a failed response.
        client.compact_reply = match client.request(Operation::HelloCompact) {
            Ok(value) if value == serde_json::json!({"compact_reply":true}) => true,
            Err(error) if error == "invalid desktop request" => false,
            Ok(_) => return Err("invalid desktop compact capability response".into()),
            Err(error) => return Err(error),
        };
        Ok(client)
    }
    #[must_use]
    pub fn info(&self) -> &BridgeInfo {
        &self.info
    }
    pub fn call_tool(&mut self, name: &str, arguments: &RawValue) -> Result<Value, String> {
        let name = name.into();
        let arguments =
            RawValue::from_string(arguments.get().into()).map_err(|_| "invalid tool JSON")?;
        let operation = if self.compact_reply {
            Operation::ToolCompact { name, arguments }
        } else {
            Operation::Tool { name, arguments }
        };
        self.request(operation)
    }
    fn request(&mut self, operation: Operation) -> Result<Value, String> {
        self.next = self
            .next
            .checked_add(1)
            .ok_or("desktop client request identity exhausted")?;
        let request = Request {
            version: 1,
            token: self.token.clone(),
            request_id: format!("{}:{}", self.nonce, self.next),
            operation,
        };
        let mut stream = TcpStream::connect_timeout(&self.endpoint, CLIENT_TIMEOUT)
            .map_err(|_| "desktop unavailable; no standalone fallback")?;
        write_message(&mut stream, &request, MAX_MESSAGE_BYTES, CLIENT_TIMEOUT)?;
        let bytes = read_message(&mut stream, MAX_REPLY_BYTES, CLIENT_TIMEOUT)
            .map_err(|error| format!("desktop response: {error}"))?;
        expand_reply(serde_json::from_slice(&bytes).map_err(|_| "invalid desktop reply")?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_application::SharedVirtualWorkspace;
    use serde_json::json;
    use std::sync::Mutex;

    #[test]
    fn negotiated_compact_success_reconstructs_exact_mcp_result_and_preserves_errors() {
        let data = json!({"text":"quote: \" and slash: \\","integer":"18446744073709551615"});
        let original = json!({"content":[{"type":"text","text":data.to_string()}],"structuredContent":data,"isError":false});
        let compact = compact_success(original.clone());
        assert!(matches!(compact, Reply::OkCompact { .. }));
        assert_eq!(expand_reply(compact).unwrap(), original);
        let error = json!({"content":[{"type":"text","text":"specific error"}],"isError":true});
        assert!(matches!(compact_success(error.clone()), Reply::Ok { .. }));
        assert_eq!(expand_reply(compact_success(error.clone())).unwrap(), error);
        let altered = json!({"content":[{"type":"text","text":"different fallback"}],"structuredContent":data,"isError":false});
        assert!(matches!(compact_success(altered.clone()), Reply::Ok { .. }));
        assert_eq!(
            expand_reply(compact_success(altered.clone())).unwrap(),
            altered
        );
    }

    // These mirror the strict v1 types shipped before compact negotiation.
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct OldInfo {
        instance_id: String,
        allow_control: bool,
        recording_jobs: bool,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct OldRequest {
        version: u32,
        token: String,
        request_id: String,
        operation: OldOperation,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    enum OldOperation {
        Hello,
        Tool {
            name: String,
            arguments: Box<RawValue>,
        },
    }

    #[test]
    fn old_strict_client_can_handshake_and_call_new_server() {
        let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
        let mut bridge = DesktopBridge::start(owner, false).unwrap();
        let hello = Request {
            version: 1,
            token: bridge.token().into(),
            request_id: "old-hello".into(),
            operation: Operation::Hello,
        };
        let Reply::Ok { value } = send(&bridge.endpoint(), &hello) else {
            panic!("old Hello failed")
        };
        let info: OldInfo = serde_json::from_value(value).unwrap();
        assert!(!info.instance_id.is_empty());
        assert!(!info.allow_control);
        assert!(!info.recording_jobs);
        let reply = send(
            &bridge.endpoint(),
            &tool_request(
                bridge.token(),
                "old-tool",
                "cansim_session_inspect",
                json!({}),
            ),
        );
        assert!(matches!(reply, Reply::Ok { .. }));
        bridge.close().unwrap();
    }

    #[test]
    fn new_client_negotiates_with_strict_legacy_server_and_uses_legacy_tool() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let token = "a".repeat(64);
        let worker_token = token.clone();
        let worker = std::thread::spawn(move || {
            for expected in 0..3 {
                let (mut socket, _) = listener.accept().unwrap();
                let bytes = read_message(&mut socket, MAX_MESSAGE_BYTES, CLIENT_TIMEOUT).unwrap();
                let request = serde_json::from_slice::<OldRequest>(&bytes);
                let reply = match (expected, request) {
                    (0, Ok(r)) => {
                        assert_eq!(r.version, 1);
                        assert_eq!(r.token, worker_token);
                        assert!(!r.request_id.is_empty());
                        assert!(matches!(r.operation, OldOperation::Hello));
                        Reply::Ok {
                            value: json!({"instance_id":"old","allow_control":false,"recording_jobs":false}),
                        }
                    }
                    (1, Err(_)) => Reply::Error {
                        message: "invalid desktop request".into(),
                    },
                    (2, Ok(r)) => {
                        let OldOperation::Tool { name, arguments } = r.operation else {
                            panic!("expected legacy tool")
                        };
                        assert_eq!(name, "cansim_session_inspect");
                        assert_eq!(arguments.get(), "{}");
                        Reply::Ok {
                            value: json!({"isError":false,"content":[],"structuredContent":{"old":true}}),
                        }
                    }
                    _ => panic!("unexpected legacy request"),
                };
                write_message(&mut socket, &reply, MAX_REPLY_BYTES, CLIENT_TIMEOUT).unwrap();
            }
        });
        let mut client = DesktopClient::connect(&address, &token).unwrap();
        let reply = client
            .call_tool(
                "cansim_session_inspect",
                &RawValue::from_string("{}".into()).unwrap(),
            )
            .unwrap();
        assert_eq!(reply["structuredContent"]["old"], true);
        worker.join().unwrap();
    }

    #[test]
    fn oversized_legacy_reply_returns_small_uncertainty_error() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        let oversized = Reply::Ok {
            value: json!({"text":"x".repeat(MAX_REPLY_BYTES)}),
        };
        write_reply(&mut server, &oversized);
        let reply: Reply = serde_json::from_slice(
            &read_message(&mut client, MAX_REPLY_BYTES, CLIENT_TIMEOUT).unwrap(),
        )
        .unwrap();
        let Reply::Error { message } = reply else {
            panic!("expected size error")
        };
        assert!(message.contains("operation may have completed"));
        assert!(message.contains("inspect state instead of retrying"));
    }

    fn tool_request(token: &str, id: &str, name: &str, arguments: Value) -> Request {
        Request {
            version: 1,
            token: token.into(),
            request_id: id.into(),
            operation: Operation::Tool {
                name: name.into(),
                arguments: RawValue::from_string(arguments.to_string()).unwrap(),
            },
        }
    }

    fn send(address: &str, request: &Request) -> Reply {
        let mut socket = TcpStream::connect(address).unwrap();
        write_message(&mut socket, request, MAX_MESSAGE_BYTES, CLIENT_TIMEOUT).unwrap();
        serde_json::from_slice(&read_message(&mut socket, MAX_REPLY_BYTES, CLIENT_TIMEOUT).unwrap())
            .unwrap()
    }

    #[test]
    fn accepted_connection_waits_for_delayed_valid_request_within_deadline() {
        check_delayed_request(false);
        check_delayed_request(true);
    }

    fn check_delayed_request(revoke_before_send: bool) {
        let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
        let lease = Arc::new(AtomicBool::new(true));
        let shared_owner: DesktopOwner = owner.clone().into();
        let worker_owner = shared_owner.clone();
        let worker_lease = lease.clone();
        let mut facade = McpServer::shared(owner.clone(), lease.clone(), false).unwrap();
        let token = "a".repeat(64);
        let info = BridgeInfo {
            instance_id: owner.lock().unwrap().instance_id().into(),
            allow_control: false,
            recording_jobs: false,
            capture_available: false,
            configured_available: false,
            allow_physical_capture: false,
        };
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        let (mut server, _) = loop {
            match listener.accept() {
                Ok(connection) => break connection,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "loopback accept timed out");
                    std::thread::park_timeout(Duration::from_millis(1));
                }
                Err(error) => panic!("loopback accept failed: {error}"),
            }
        };
        // Linux normally returns blocking accepted sockets; make the macOS
        // inherited state explicit so the regression exercises it everywhere.
        server.set_nonblocking(true).unwrap();
        let (started_tx, started_rx) = std::sync::mpsc::channel();
        let (reply_tx, reply_rx) = std::sync::mpsc::channel();
        let server_token = token.clone();
        let worker = std::thread::spawn(move || {
            let mut seen = HashSet::new();
            started_tx.send(()).unwrap();
            let reply = process(
                &mut server,
                &server_token,
                &mut seen,
                &mut facade,
                &info,
                &worker_owner,
                &worker_lease,
            );
            write_message(&mut server, &reply, MAX_REPLY_BYTES, IO_TIMEOUT).unwrap();
            reply_tx.send(reply).unwrap();
        });
        started_rx.recv().unwrap();
        let early = reply_rx.recv_timeout(Duration::from_millis(50));
        let arrived_too_early = early.is_ok();
        if early.is_err() {
            if revoke_before_send {
                shared_owner.revoke(&lease).unwrap();
            }
            let request = Request {
                version: 1,
                token,
                request_id: "delayed-hello".into(),
                operation: Operation::Hello,
            };
            write_message(&mut client, &request, MAX_MESSAGE_BYTES, CLIENT_TIMEOUT).unwrap();
        }
        let reply = match early {
            Ok(reply) => reply,
            Err(_) => reply_rx.recv_timeout(Duration::from_secs(2)).unwrap(),
        };
        worker.join().unwrap();
        let wire_reply: Option<Reply> = if arrived_too_early {
            None
        } else {
            Some(
                serde_json::from_slice(
                    &read_message(&mut client, MAX_REPLY_BYTES, CLIENT_TIMEOUT).unwrap(),
                )
                .unwrap(),
            )
        };
        assert!(
            !arrived_too_early,
            "an idle request must wait for bytes or deadline"
        );
        if revoke_before_send {
            assert!(matches!(reply, Reply::Error { message } if message.contains("disabled")));
            assert!(
                matches!(wire_reply, Some(Reply::Error { message }) if message.contains("disabled"))
            );
        } else {
            assert!(
                matches!(reply, Reply::Ok { .. }),
                "a valid request within the deadline must succeed"
            );
            assert!(matches!(wire_reply, Some(Reply::Ok { .. })));
        }
        assert_eq!(owner.lock().unwrap().revision(), 0);
    }

    #[test]
    fn replay_failed_request_http_and_old_credentials_never_mutate() {
        let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
        let mut bridge = DesktopBridge::start(owner.clone(), true).unwrap();
        let old_token = bridge.token().to_owned();
        let request = tool_request(
            &old_token,
            "one",
            "cansim_virtual_start",
            json!({"session_token":"foreign:1","expected_revision":"0"}),
        );
        assert!(matches!(
            send(&bridge.endpoint(), &request),
            Reply::Ok { .. }
        )); // admitted tool refusal
        assert!(
            matches!(send(&bridge.endpoint(), &request), Reply::Error { message } if message.contains("reused"))
        );
        let mut http = TcpStream::connect(bridge.endpoint()).unwrap();
        http.write_all(b"POST / HTTP/1.1\r\n").unwrap();
        let reply: Reply = serde_json::from_slice(
            &read_message(&mut http, MAX_REPLY_BYTES, CLIENT_TIMEOUT).unwrap(),
        )
        .unwrap();
        assert!(matches!(reply, Reply::Error { .. }));
        let mut incomplete = TcpStream::connect(bridge.endpoint()).unwrap();
        incomplete.write_all(b"{\"token\":\"do-not-report").unwrap();
        let partial_started = Instant::now();
        let reply: Reply = serde_json::from_slice(
            &read_message(&mut incomplete, MAX_REPLY_BYTES, CLIENT_TIMEOUT).unwrap(),
        )
        .unwrap();
        let Reply::Error { message } = reply else {
            panic!("partial request must be refused");
        };
        assert!(
            message.contains("kind="),
            "OS error category must remain diagnosable"
        );
        assert!(message.contains("elapsed_us="));
        assert!(message.contains("remaining_ns="));
        assert!(
            !message.contains("do-not-report"),
            "diagnostics must not expose request contents"
        );
        assert!(partial_started.elapsed() >= Duration::from_millis(250));
        assert!(partial_started.elapsed() < Duration::from_secs(2));
        bridge.close().unwrap();
        let mut second = DesktopBridge::start(owner.clone(), true).unwrap();
        assert_ne!(old_token, second.token());
        assert!(DesktopClient::connect(&second.endpoint(), &old_token).is_err());
        assert_eq!(owner.lock().unwrap().revision(), 0);
        second.close().unwrap();
    }

    #[test]
    fn request_budget_and_duplicate_fields_refuse_without_owner_change() {
        let owner = Arc::new(Mutex::new(SharedVirtualWorkspace::default()));
        let lease = Arc::new(AtomicBool::new(true));
        let mut facade = McpServer::shared(owner.clone(), lease.clone(), true).unwrap();
        let token = "a".repeat(64);
        let info = BridgeInfo {
            instance_id: owner.lock().unwrap().instance_id().into(),
            allow_control: true,
            recording_jobs: false,
            capture_available: false,
            configured_available: false,
            allow_physical_capture: false,
        };
        let mut seen: HashSet<String> = (0..MAX_MESSAGES).map(|i| i.to_string()).collect();
        // Feed through the actual socket framing/dispatch path, not a second
        // request parser, while bounding the acceptance history deterministically.
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        write_message(
            &mut client,
            &tool_request(&token, "overflow", "cansim_session_inspect", json!({})),
            MAX_MESSAGE_BYTES,
            CLIENT_TIMEOUT,
        )
        .unwrap();
        let reply = process(
            &mut server,
            &token,
            &mut seen,
            &mut facade,
            &info,
            &owner.clone().into(),
            &lease,
        );
        assert!(matches!(reply, Reply::Error { message } if message.contains("budget")));
        assert_eq!(seen.len(), MAX_MESSAGES);
        assert_eq!(owner.lock().unwrap().revision(), 0);
        assert!(serde_json::from_str::<Request>(&format!(r#"{{"version":1,"token":"{token}","token":"{token}","request_id":"dup","operation":{{"kind":"Hello"}}}}"#)).is_err());
    }

    #[test]
    fn endpoint_is_not_a_general_network_connector() {
        for invalid in [
            "localhost:1234",
            "127.0.0.2:1234",
            "0.0.0.0:1234",
            "192.168.0.1:1234",
            "[::1]:1234",
            "127.0.0.1:0",
        ] {
            assert!(endpoint(invalid).is_err(), "{invalid}");
        }
        assert!(endpoint("127.0.0.1:1234").is_ok());
    }
}

#[cfg(test)]
#[path = "capture_bridge_tests.rs"]
mod capture_tests;
