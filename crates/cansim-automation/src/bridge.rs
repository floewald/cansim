//! Explicitly enabled, authenticated loopback transport. Not an HTTP/MCP server.
//! The stdio adapter is the only MCP surface; this private protocol forwards
//! tools to the desktop's exact virtual application owner.

use crate::{MAX_MESSAGE_BYTES, MAX_MESSAGES, McpServer};
use cansim_application::SharedVirtualWorkspace;
use serde::{Deserialize, Serialize};
use serde_json::{Value, value::RawValue};
use std::{
    collections::HashSet,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

const IO_TIMEOUT: Duration = Duration::from_millis(500);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_REPLY_BYTES: usize = 262_144;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeInfo {
    pub instance_id: String,
    pub allow_control: bool,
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
    Tool {
        name: String,
        arguments: Box<RawValue>,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum Reply {
    Ok { value: Value },
    Error { message: String },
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
    let deadline = Instant::now() + timeout;
    let mut bytes = Vec::new();
    let mut buffer = [0; 2048];
    loop {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or("desktop read deadline exceeded")?;
        stream
            .set_read_timeout(Some(remaining))
            .map_err(|_| "desktop read setup failed")?;
        let count = stream
            .read(&mut buffer)
            .map_err(|_| "desktop read failed or timed out")?;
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

/// Owns one temporary access grant. Dropping/revoking it does not Stop the run.
pub struct DesktopBridge {
    endpoint: String,
    token: String,
    owner: Arc<Mutex<SharedVirtualWorkspace>>,
    lease: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl DesktopBridge {
    pub fn start(
        owner: Arc<Mutex<SharedVirtualWorkspace>>,
        allow_control: bool,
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
        let info = BridgeInfo {
            instance_id: owner
                .lock()
                .map_err(|_| "virtual owner lock poisoned")?
                .instance_id()
                .into(),
            allow_control,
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
                            let _ = write_message(&mut stream, &reply, MAX_REPLY_BYTES, IO_TIMEOUT);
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
        let poisoned = match self.owner.lock() {
            Ok(_owner) => {
                self.lease.store(false, Ordering::Release);
                false
            }
            Err(_) => {
                self.lease.store(false, Ordering::Release);
                true
            }
        };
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
    owner: &Mutex<SharedVirtualWorkspace>,
    lease: &AtomicBool,
) -> Reply {
    let result = (|| {
        let bytes = read_message(stream, MAX_MESSAGE_BYTES, IO_TIMEOUT)?;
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
            Operation::Hello => {
                let _guard = owner.lock().map_err(|_| "virtual owner lock poisoned")?;
                if !lease.load(Ordering::Acquire) {
                    return Err("desktop access revoked".into());
                }
                serde_json::to_value(info)
                    .map_err(|_| "desktop metadata serialization failed".into())
            }
            Operation::Tool { name, arguments } => facade.call_tool(&name, &arguments),
        }
    })();
    match result {
        Ok(value) => Reply::Ok { value },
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
            },
        };
        client.info = serde_json::from_value(client.request(Operation::Hello)?)
            .map_err(|_| "invalid desktop handshake")?;
        Ok(client)
    }
    #[must_use]
    pub fn info(&self) -> &BridgeInfo {
        &self.info
    }
    pub fn call_tool(&mut self, name: &str, arguments: &RawValue) -> Result<Value, String> {
        self.request(Operation::Tool {
            name: name.into(),
            arguments: RawValue::from_string(arguments.get().into())
                .map_err(|_| "invalid tool JSON")?,
        })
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
        let bytes = read_message(&mut stream, MAX_REPLY_BYTES, CLIENT_TIMEOUT)?;
        match serde_json::from_slice(&bytes).map_err(|_| "invalid desktop reply")? {
            Reply::Ok { value } => Ok(value),
            Reply::Error { message } => Err(message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
        incomplete.write_all(b"{").unwrap();
        let reply: Reply = serde_json::from_slice(
            &read_message(&mut incomplete, MAX_REPLY_BYTES, CLIENT_TIMEOUT).unwrap(),
        )
        .unwrap();
        assert!(matches!(reply, Reply::Error { .. }));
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
            &owner,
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
