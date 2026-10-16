//! Private finite companion, never a writer of CAN commands. Existing nested
//! record codecs preserve packet/classification equality and avoid wire copies.
use crate::session_v2_archive::{record_in, record_out};
use cansim_physical::gateway_capture_admission_v2::CaptureAdmissionKindV2;
use cansim_physical::gateway_packet_v2::GatewayPacketV2Codec;
use cansim_physical::gateway_session_payload_v2::CaptureIdentityV2;
use cansim_physical::gateway_tx_payload_v2::{TxControlV2, TxRequestPayloadV2, TxScopeV2};
use cansim_physical::guarded_audit_v1::*;
use cansim_physical::session_v2_recording::*;
use cansim_physical::{GatewayRequestId, HostReceiptTimeUs};
use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

const MAGIC: &[u8; 8] = b"CSGAV001";
const HEADER: usize = 74;
const MAX_BODY: usize = 512;
const MAX_ENTRIES: usize = 1024;
const MAX_INTENTS: usize = 128;
const MAX_FILE: usize = 1024 * 1024;
const FOOTER_RESERVE: usize = 32;
static NEXT_WRITER: AtomicU64 = AtomicU64::new(1);
fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid or unsupported guarded audit v1",
    )
}
fn pending(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(".pending");
    s.into()
}
fn marker_present(path: &Path) -> io::Result<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}
fn verify_marker(path: &Path, expected: &[u8]) -> io::Result<()> {
    let metadata = std::fs::symlink_metadata(path)?;
    if !metadata.is_file() || metadata.len() != expected.len() as u64 {
        return Err(invalid());
    }
    let mut file = File::open(path)?;
    let mut bytes = [0; HEADER];
    file.read_exact(&mut bytes)?;
    if bytes != expected {
        return Err(invalid());
    }
    Ok(())
}
fn private_file(path: &Path) -> io::Result<File> {
    let mut o = OpenOptions::new();
    o.read(true).write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(path)
}
fn write_verified(f: &mut File, offset: u64, bytes: &[u8]) -> io::Result<()> {
    f.seek(SeekFrom::Start(offset))?;
    f.write_all(bytes)?;
    f.flush()?;
    f.seek(SeekFrom::Start(offset))?;
    let mut observed = vec![0; bytes.len()];
    f.read_exact(&mut observed)?;
    if observed != bytes {
        return Err(invalid());
    }
    f.sync_all()
}
fn chain(previous: u32, bytes: &[u8]) -> u32 {
    let mut b = previous.to_le_bytes().to_vec();
    b.extend_from_slice(bytes);
    crate::crc32c(&b)
}
fn context_bytes(c: GuardedAuditContextV1) -> io::Result<Vec<u8>> {
    if c.run_id == [0; 16] {
        return Err(invalid());
    }
    TxRequestPayloadV2 {
        scope: c.scope,
        control: TxControlV2::Arm,
    }
    .to_packet(GatewayRequestId::new(1))
    .map_err(|_| invalid())?;
    let mut b = MAGIC.to_vec();
    b.push(match c.source.origin {
        RxSessionV2ArchiveOrigin::SyntheticCFixture => 0,
        RxSessionV2ArchiveOrigin::LiveEsp32Gateway => 1,
    });
    b.extend_from_slice(&c.source.adapter.to_le_bytes());
    b.push(c.source.channel);
    b.extend_from_slice(&c.run_id);
    b.extend_from_slice(&c.scope.identity.boot.to_le_bytes());
    b.extend_from_slice(&c.scope.identity.capture_epoch.to_le_bytes());
    b.extend_from_slice(&c.scope.identity.nonce);
    b.extend_from_slice(&c.scope.configuration.to_le_bytes());
    b.extend_from_slice(&crate::crc32c(&b).to_le_bytes());
    Ok(b)
}
struct Cursor<'a>(&'a [u8]);
impl<'a> Cursor<'a> {
    fn take<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let v = self.0.get(..N).ok_or_else(invalid)?.try_into().unwrap();
        self.0 = &self.0[N..];
        Ok(v)
    }
    fn byte(&mut self) -> io::Result<u8> {
        Ok(self.take::<1>()?[0])
    }
    fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.take()?))
    }
    fn time(&mut self) -> io::Result<HostReceiptTimeUs> {
        Ok(HostReceiptTimeUs::new(u64::from_le_bytes(self.take()?)))
    }
    fn blob(&mut self) -> io::Result<&'a [u8]> {
        let n = usize::from(u16::from_le_bytes(self.take()?));
        let b = self.0.get(..n).ok_or_else(invalid)?;
        self.0 = &self.0[n..];
        Ok(b)
    }
    fn reference(&mut self) -> io::Result<Option<u32>> {
        match self.byte()? {
            0 => Ok(None),
            1 => Ok(Some(self.u32()?)),
            _ => Err(invalid()),
        }
    }
    fn done(self) -> io::Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(invalid())
        }
    }
}
fn blob(b: &mut Vec<u8>, v: &[u8]) -> io::Result<()> {
    b.extend_from_slice(&u16::try_from(v.len()).map_err(|_| invalid())?.to_le_bytes());
    b.extend_from_slice(v);
    Ok(())
}
fn reference(b: &mut Vec<u8>, r: Option<u32>) {
    b.push(u8::from(r.is_some()));
    if let Some(r) = r {
        b.extend_from_slice(&r.to_le_bytes());
    }
}
fn encode_entry(e: &GuardedAuditEntryV1) -> io::Result<Vec<u8>> {
    let mut b = Vec::new();
    match e {
        GuardedAuditEntryV1::Intent { write } => {
            b.push(0);
            blob(&mut b, &record_out(write)?)?;
        }
        GuardedAuditEntryV1::Dispatch { intent, write } => {
            b.push(1);
            b.extend_from_slice(&intent.to_le_bytes());
            blob(&mut b, &record_out(write)?)?;
        }
        GuardedAuditEntryV1::GatewayEvidence { intent, record } => {
            b.push(2);
            reference(&mut b, *intent);
            blob(
                &mut b,
                &record_out(&RxSessionV2Record::Admission(record.clone()))?,
            )?;
        }
        GuardedAuditEntryV1::HostDecision {
            intent,
            at,
            reason,
            detail,
        } => {
            if detail.len() > 256 {
                return Err(invalid());
            }
            b.push(3);
            reference(&mut b, *intent);
            b.extend_from_slice(&at.value().to_le_bytes());
            b.push(*reason as u8);
            blob(&mut b, detail.as_bytes())?;
        }
    }
    if b.len() > MAX_BODY {
        return Err(invalid());
    }
    Ok(b)
}
fn decode_entry(b: &[u8]) -> io::Result<GuardedAuditEntryV1> {
    let mut c = Cursor(b);
    let e = match c.byte()? {
        0 => GuardedAuditEntryV1::Intent {
            write: record_in(c.blob()?)?,
        },
        1 => GuardedAuditEntryV1::Dispatch {
            intent: c.u32()?,
            write: record_in(c.blob()?)?,
        },
        2 => {
            let intent = c.reference()?;
            let RxSessionV2Record::Admission(record) = record_in(c.blob()?)? else {
                return Err(invalid());
            };
            GuardedAuditEntryV1::GatewayEvidence { intent, record }
        }
        3 => {
            let intent = c.reference()?;
            let at = c.time()?;
            let reason = match c.byte()? {
                0 => GuardedAuditReasonV1::Canceled,
                1 => GuardedAuditReasonV1::SourceFault,
                2 => GuardedAuditReasonV1::ScopeChanged,
                3 => GuardedAuditReasonV1::Expired,
                4 => GuardedAuditReasonV1::AuditUnavailable,
                5 => GuardedAuditReasonV1::ConnectionClosed,
                _ => return Err(invalid()),
            };
            let detail = std::str::from_utf8(c.blob()?)
                .map_err(|_| invalid())?
                .to_owned();
            GuardedAuditEntryV1::HostDecision {
                intent,
                at,
                reason,
                detail,
            }
        }
        _ => return Err(invalid()),
    };
    c.done()?;
    if encode_entry(&e)? != b {
        return Err(invalid());
    }
    Ok(e)
}
#[derive(Default)]
struct Links {
    intents: BTreeMap<u32, (RxSessionV2Record, bool)>,
    last_time: u64,
}
impl Links {
    fn check(
        &mut self,
        context: GuardedAuditContextV1,
        index: u32,
        e: &GuardedAuditEntryV1,
    ) -> io::Result<()> {
        let at = match e {
            GuardedAuditEntryV1::Intent { write } => {
                let RxSessionV2Record::Write {
                    at,
                    finished_at: None,
                    bytes,
                    outcome: RxSessionV2WriteOutcome::Pending,
                } = write
                else {
                    return Err(invalid());
                };
                let p = GatewayPacketV2Codec::decode_framed(bytes).map_err(|_| invalid())?;
                let req = TxRequestPayloadV2::decode(&p).map_err(|_| invalid())?;
                if req.scope != context.scope
                    || self.intents.len() == MAX_INTENTS
                    || self.intents.values().any(|(r, _)| match r {
                        RxSessionV2Record::Write { bytes, .. } => {
                            GatewayPacketV2Codec::decode_framed(bytes)
                                .unwrap()
                                .request_id()
                                == p.request_id()
                        }
                        _ => false,
                    })
                {
                    return Err(invalid());
                }
                self.intents.insert(index, (write.clone(), false));
                at.value()
            }
            GuardedAuditEntryV1::Dispatch { intent, write } => {
                let (original, dispatched) = self.intents.get_mut(intent).ok_or_else(invalid)?;
                let RxSessionV2Record::Write {
                    at,
                    finished_at: Some(end),
                    bytes,
                    outcome,
                } = write
                else {
                    return Err(invalid());
                };
                let RxSessionV2Record::Write {
                    at: start,
                    bytes: offered,
                    ..
                } = original
                else {
                    return Err(invalid());
                };
                if *dispatched
                    || at != start
                    || bytes != offered
                    || end < at
                    || matches!(outcome, RxSessionV2WriteOutcome::Pending)
                {
                    return Err(invalid());
                }
                *dispatched = true;
                end.value()
            }
            GuardedAuditEntryV1::GatewayEvidence { intent, record } => {
                // Nested encoding has already validated public classification
                // against the original packet. A link is context, not success.
                if let Some(i) = intent {
                    let (original, _) = self.intents.get(i).ok_or_else(invalid)?;
                    if let CaptureAdmissionKindV2::Evidence { value, .. } = &record.classification
                        && (value.metadata.identity != context.scope.identity
                            || value.metadata.configuration != context.scope.configuration)
                    {
                        return Err(invalid());
                    }
                    if let CaptureAdmissionKindV2::TxEvidence { value, .. } = record.classification
                    {
                        let RxSessionV2Record::Write { bytes, .. } = original else {
                            return Err(invalid());
                        };
                        if GatewayPacketV2Codec::decode_framed(bytes)
                            .unwrap()
                            .request_id()
                            != record.packet.request_id()
                            || value.metadata.identity != context.scope.identity
                            || value.metadata.configuration != context.scope.configuration
                        {
                            return Err(invalid());
                        }
                    }
                }
                record.received_at.value()
            }
            GuardedAuditEntryV1::HostDecision { intent, at, .. } => {
                if intent.is_some_and(|i| !self.intents.contains_key(&i)) {
                    return Err(invalid());
                }
                at.value()
            }
        };
        if at < self.last_time {
            return Err(invalid());
        }
        self.last_time = at;
        Ok(())
    }
}
fn frame(index: u32, previous: u32, body: &[u8]) -> (Vec<u8>, u32) {
    let mut b = (body.len() as u32).to_le_bytes().to_vec();
    b.extend_from_slice(&index.to_le_bytes());
    b.extend_from_slice(body);
    let crc = chain(previous, &b);
    b.extend_from_slice(&crc.to_le_bytes());
    (b, crc)
}

/// Historical local verified-append ACK. Opaque writer identity prevents equal
/// counters from different writers comparing equal. It is not TX permission;
/// the future application barrier must still revalidate current policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardedAuditWriterIdV1(u64);
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardedAuditAckV1 {
    writer: u64,
    run: [u8; 16],
    index: u32,
    // Exact canonical bounded body, not a probabilistic hash or a caller's
    // allocation. Readers cannot mint this in-process verified-append proof.
    body: Arc<[u8]>,
}
impl GuardedAuditAckV1 {
    pub const fn writer_id(&self) -> GuardedAuditWriterIdV1 {
        GuardedAuditWriterIdV1(self.writer)
    }
    pub const fn run_id(&self) -> [u8; 16] {
        self.run
    }
    pub const fn entry(&self) -> u32 {
        self.index
    }
    pub fn matches_entry(&self, entry: &GuardedAuditEntryV1) -> bool {
        encode_entry(entry).is_ok_and(|body| self.body.as_ref() == body)
    }
}
pub struct GuardedAuditWriterV1 {
    file: File,
    marker: PathBuf,
    context: GuardedAuditContextV1,
    header: Vec<u8>,
    links: Links,
    count: usize,
    offset: usize,
    chain: u32,
    writer: u64,
    first_failure: Option<String>,
    finished: bool,
    #[cfg(test)]
    inject: Option<Injection>,
}
impl GuardedAuditWriterV1 {
    pub const fn context(&self) -> GuardedAuditContextV1 {
        self.context
    }
    pub const fn writer_id(&self) -> GuardedAuditWriterIdV1 {
        GuardedAuditWriterIdV1(self.writer)
    }
    pub fn is_fresh(&self) -> bool {
        self.count == 0 && self.first_failure.is_none() && !self.finished
    }
    pub fn create(path: impl AsRef<Path>, context: GuardedAuditContextV1) -> io::Result<Self> {
        let header = context_bytes(context)?;
        let writer = NEXT_WRITER
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| invalid())?;
        let mut file = private_file(path.as_ref())?;
        let marker = pending(path.as_ref());
        let mut sidecar = private_file(&marker)?;
        write_verified(&mut sidecar, 0, &header)?;
        write_verified(&mut file, 0, &header)?;
        let chain = u32::from_le_bytes(header[HEADER - 4..].try_into().unwrap());
        Ok(Self {
            file,
            marker,
            context,
            header,
            links: Links::default(),
            count: 0,
            offset: HEADER,
            chain,
            writer,
            first_failure: None,
            finished: false,
            #[cfg(test)]
            inject: None,
        })
    }
    pub const fn acknowledged_entries(&self) -> usize {
        self.count
    }
    pub fn first_failure(&self) -> Option<&str> {
        self.first_failure.as_deref()
    }
    fn available(&self) -> io::Result<()> {
        if self.finished || self.first_failure.is_some() {
            Err(io::Error::other("audit closed or failed"))
        } else {
            Ok(())
        }
    }
    fn latch<T>(&mut self, r: io::Result<T>) -> io::Result<T> {
        if let Err(e) = &r {
            self.first_failure
                .get_or_insert_with(|| e.to_string().chars().take(128).collect());
        }
        r
    }
    fn write(&mut self, b: &[u8]) -> io::Result<()> {
        #[cfg(test)]
        if self.inject == Some(Injection::PartialWrite) {
            self.file.seek(SeekFrom::Start(self.offset as u64))?;
            self.file.write_all(&b[..b.len() / 2])?;
            return Err(io::Error::other("injected partial write"));
        }
        write_verified(&mut self.file, self.offset as u64, b)?;
        #[cfg(test)]
        if self.inject == Some(Injection::Sync) {
            return Err(io::Error::other("injected sync uncertainty"));
        }
        Ok(())
    }
    pub fn append(&mut self, e: &GuardedAuditEntryV1) -> io::Result<GuardedAuditAckV1> {
        self.available()?;
        let r = (|| {
            if self.count == MAX_ENTRIES {
                return Err(invalid());
            }
            let body = encode_entry(e)?;
            if self.offset + body.len() + 12 + FOOTER_RESERVE > MAX_FILE {
                return Err(invalid());
            }
            self.links.check(self.context, self.count as u32, e)?;
            let (bytes, next) = frame(self.count as u32, self.chain, &body);
            self.write(&bytes)?;
            let ack = GuardedAuditAckV1 {
                writer: self.writer,
                run: self.context.run_id,
                index: self.count as u32,
                body: body.into(),
            };
            self.chain = next;
            self.offset += bytes.len();
            self.count += 1;
            Ok(ack)
        })();
        self.latch(r)
    }
    pub fn finish(&mut self, close: GuardedAuditCloseV1) -> io::Result<()> {
        self.available()?;
        let r = (|| {
            // Refuse missing/replaced markers before publishing a footer.
            // Unlink failure must not create footer + absent-marker evidence.
            verify_marker(&self.marker, &self.header)?;
            // A partial foreign tail must not be normalized into our footer.
            // Verified-prefix recovery deliberately ignores an incomplete tail;
            // finishing requires a stronger, exact byte-length boundary.
            if self.file.metadata()?.len() != self.offset as u64 {
                return Err(invalid());
            }
            self.file.seek(SeekFrom::Start(0))?;
            let parsed = parse(&mut self.file)?;
            if parsed.context != self.context
                || context_bytes(parsed.context)? != self.header
                || parsed.entries.len() != self.count
                || parsed.chain != self.chain
                || parsed.offset != self.offset
                || parsed.closed.is_some()
                || parsed.damaged
                || close.at.value() < self.links.last_time
            {
                return Err(invalid());
            }
            let mut body = vec![255];
            body.extend_from_slice(&close.at.value().to_le_bytes());
            body.push(close.reason as u8);
            let (bytes, _) = frame(self.count as u32, self.chain, &body);
            self.write(&bytes)?;
            #[cfg(test)]
            if self.inject == Some(Injection::Seal) {
                return Err(io::Error::other("injected seal failure"));
            }
            // Final fallible action: a written footer with failed sync/unlink
            // must retain the sidecar and cannot reopen as a finalized audit.
            std::fs::remove_file(&self.marker)?;
            self.finished = true;
            Ok(())
        })();
        self.latch(r)
    }
}
struct Parsed {
    context: GuardedAuditContextV1,
    entries: Vec<GuardedAuditEntryV1>,
    closed: Option<GuardedAuditCloseV1>,
    chain: u32,
    offset: usize,
    damaged: bool,
}
fn complete_or_eof(file: &mut File, bytes: &mut [u8]) -> io::Result<bool> {
    match file.read_exact(bytes) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => Ok(false),
        Err(e) => Err(e),
    }
}
/// Pure shape validation before a caller queues/copies an entry. Link identity
/// and persistence are still checked by append, not granted by this function.
pub fn validate_guarded_audit_entry_v1(entry: &GuardedAuditEntryV1) -> io::Result<()> {
    encode_entry(entry).map(|_| ())
}
fn parse(file: &mut File) -> io::Result<Parsed> {
    let mut h = [0; HEADER];
    file.read_exact(&mut h)?;
    let mut c = Cursor(&h);
    if &c.take::<8>()? != MAGIC {
        return Err(invalid());
    }
    let origin = match c.byte()? {
        0 => RxSessionV2ArchiveOrigin::SyntheticCFixture,
        1 => RxSessionV2ArchiveOrigin::LiveEsp32Gateway,
        _ => return Err(invalid()),
    };
    let adapter = c.u32()?;
    let channel = c.byte()?;
    let run_id = c.take()?;
    let identity = CaptureIdentityV2 {
        boot: u64::from_le_bytes(c.take()?),
        capture_epoch: u64::from_le_bytes(c.take()?),
        nonce: c.take()?,
    };
    let configuration = u64::from_le_bytes(c.take()?);
    let initial = c.u32()?;
    c.done()?;
    let context = GuardedAuditContextV1 {
        run_id,
        source: RxSessionV2ArchiveSource {
            origin,
            adapter,
            channel,
        },
        scope: TxScopeV2 {
            identity,
            configuration,
        },
    };
    if context_bytes(context)? != h {
        return Err(invalid());
    }
    let mut out = Parsed {
        context,
        entries: Vec::new(),
        closed: None,
        chain: initial,
        offset: HEADER,
        damaged: false,
    };
    let mut links = Links::default();
    loop {
        let mut prefix = [0; 8];
        let n = file.read(&mut prefix[..1])?;
        if n == 0 {
            return Ok(out);
        }
        if !complete_or_eof(file, &mut prefix[1..])? {
            return Ok(out);
        }
        let len = u32::from_le_bytes(prefix[..4].try_into().unwrap()) as usize;
        let index = u32::from_le_bytes(prefix[4..].try_into().unwrap()) as usize;
        if !(1..=MAX_BODY).contains(&len)
            || index != out.entries.len()
            || out.offset + 12 + len > MAX_FILE
        {
            out.damaged = true;
            return Ok(out);
        }
        let mut body = vec![0; len];
        let mut crc = [0; 4];
        if !complete_or_eof(file, &mut body)? || !complete_or_eof(file, &mut crc)? {
            return Ok(out);
        }
        let mut input = prefix.to_vec();
        input.extend_from_slice(&body);
        if chain(out.chain, &input) != u32::from_le_bytes(crc) {
            out.damaged = true;
            return Ok(out);
        }
        if body[0] == 255 {
            let mut c = Cursor(&body[1..]);
            let close = (|| {
                let at = c.time()?;
                let reason = match c.byte()? {
                    0 => GuardedAuditClosureV1::SourceClosed,
                    1 => GuardedAuditClosureV1::AuditFault,
                    2 => GuardedAuditClosureV1::Abandoned,
                    _ => return Err(invalid()),
                };
                c.done()?;
                if at.value() < links.last_time {
                    return Err(invalid());
                }
                Ok(GuardedAuditCloseV1 { at, reason })
            })();
            let mut tail = [0; 1];
            if close.is_err() || file.read(&mut tail)? != 0 {
                out.damaged = true;
                return Ok(out);
            }
            out.closed = close.ok();
            return Ok(out);
        }
        if out.entries.len() == MAX_ENTRIES {
            out.damaged = true;
            return Ok(out);
        }
        let entry = decode_entry(&body).and_then(|e| {
            links.check(context, index as u32, &e)?;
            Ok(e)
        });
        let Ok(entry) = entry else {
            out.damaged = true;
            return Ok(out);
        };
        out.chain = u32::from_le_bytes(crc);
        out.offset += len + 12;
        out.entries.push(entry);
    }
}
/// Finite historical prefix only. Never constructs an append ACK or live handle.
pub fn read_guarded_audit_v1(path: impl AsRef<Path>) -> io::Result<GuardedAuditArchiveV1> {
    let path = path.as_ref();
    let mut file = File::open(path)?;
    if file.metadata()?.len() > MAX_FILE as u64 {
        return Err(invalid());
    }
    let p = parse(&mut file)?;
    let recovery = if p.damaged {
        GuardedAuditRecoveryV1::Damaged
    } else if p.closed.is_some() && !marker_present(&pending(path))? {
        GuardedAuditRecoveryV1::Finalized
    } else {
        GuardedAuditRecoveryV1::Incomplete
    };
    Ok(GuardedAuditArchiveV1 {
        context: p.context,
        entries: p.entries,
        closed: if recovery == GuardedAuditRecoveryV1::Finalized {
            p.closed
        } else {
            None
        },
        recovery,
    })
}
#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Injection {
    PartialWrite,
    Sync,
    Seal,
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (PathBuf, GuardedAuditContextV1) {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "cansim-audit-injected-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&dir).unwrap();
        (
            dir.join("audit.csga"),
            GuardedAuditContextV1 {
                run_id: [1; 16],
                source: RxSessionV2ArchiveSource {
                    origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
                    adapter: 1,
                    channel: 0,
                },
                scope: TxScopeV2 {
                    identity: CaptureIdentityV2 {
                        boot: 7,
                        capture_epoch: 1,
                        nonce: [0x11; 16],
                    },
                    configuration: 11,
                },
            },
        )
    }
    fn entry() -> GuardedAuditEntryV1 {
        GuardedAuditEntryV1::HostDecision {
            intent: None,
            at: HostReceiptTimeUs::new(1),
            reason: GuardedAuditReasonV1::SourceFault,
            detail: "retained original fault".into(),
        }
    }
    fn close() -> GuardedAuditCloseV1 {
        GuardedAuditCloseV1 {
            at: HostReceiptTimeUs::new(2),
            reason: GuardedAuditClosureV1::AuditFault,
        }
    }

    #[test]
    fn append_failures_do_not_acknowledge_fully_written_or_partial_entries() {
        for stage in 0..4 {
            let (p, ctx) = setup();
            let mut w = GuardedAuditWriterV1::create(&p, ctx).unwrap();
            match stage {
                0 => w.inject = Some(Injection::PartialWrite),
                1 => w.inject = Some(Injection::Sync),
                // Actual OS write/read-back failures, not fabricated successes.
                2 => w.file = OpenOptions::new().read(true).open(&p).unwrap(),
                _ => w.file = OpenOptions::new().write(true).open(&p).unwrap(),
            }
            assert!(w.append(&entry()).is_err());
            assert_eq!(w.acknowledged_entries(), 0);
            let failure = w.first_failure().unwrap().to_owned();
            w.inject = None;
            assert!(w.append(&entry()).is_err());
            assert!(w.finish(close()).is_err());
            assert_eq!(w.first_failure(), Some(failure.as_str()));
            let a = read_guarded_audit_v1(&p).unwrap();
            assert_eq!(a.recovery, GuardedAuditRecoveryV1::Incomplete);
            assert_eq!(
                a.entries.len(),
                usize::from(stage == 1 || stage == 3),
                "recovered history is not an ACK"
            );
        }
    }
    #[test]
    fn footer_partial_sync_and_seal_failures_cannot_finalize() {
        for stage in [Injection::PartialWrite, Injection::Sync, Injection::Seal] {
            let (p, ctx) = setup();
            let mut w = GuardedAuditWriterV1::create(&p, ctx).unwrap();
            w.append(&entry()).unwrap();
            w.inject = Some(stage);
            assert!(w.finish(close()).is_err());
            assert_eq!(w.acknowledged_entries(), 1);
            assert!(pending(&p).exists());
            let a = read_guarded_audit_v1(&p).unwrap();
            assert_eq!(a.entries, vec![entry()]);
            assert_eq!(a.recovery, GuardedAuditRecoveryV1::Incomplete);
            assert!(a.closed.is_none());
            w.inject = None;
            assert!(w.finish(close()).is_err());
        }
    }
    #[test]
    fn missing_or_foreign_marker_refuses_before_footer_and_preserves_foreign_data() {
        for missing in [false, true] {
            let (p, ctx) = setup();
            let mut w = GuardedAuditWriterV1::create(&p, ctx).unwrap();
            w.append(&entry()).unwrap();
            if missing {
                std::fs::remove_file(pending(&p)).unwrap();
            } else {
                std::fs::write(pending(&p), b"foreign marker").unwrap();
            }
            let before = std::fs::read(&p).unwrap();
            assert!(w.finish(close()).is_err());
            assert_eq!(std::fs::read(&p).unwrap(), before);
            assert_ne!(
                read_guarded_audit_v1(&p).unwrap().recovery,
                GuardedAuditRecoveryV1::Finalized
            );
            if !missing {
                assert_eq!(std::fs::read(pending(&p)).unwrap(), b"foreign marker");
            }
        }
    }
    #[cfg(unix)]
    #[test]
    fn dangling_pending_symlink_is_not_absence_after_failed_seal() {
        let (p, ctx) = setup();
        let mut w = GuardedAuditWriterV1::create(&p, ctx).unwrap();
        w.inject = Some(Injection::Seal);
        assert!(w.finish(close()).is_err());
        std::fs::remove_file(pending(&p)).unwrap();
        std::os::unix::fs::symlink(p.with_extension("missing"), pending(&p)).unwrap();
        assert_eq!(
            read_guarded_audit_v1(&p).unwrap().recovery,
            GuardedAuditRecoveryV1::Incomplete
        );
    }
    #[test]
    fn matching_run_and_index_from_different_writers_are_not_the_same_ack() {
        let (p, ctx) = setup();
        let (other, _) = setup();
        let mut a = GuardedAuditWriterV1::create(&p, ctx).unwrap();
        let mut b = GuardedAuditWriterV1::create(other, ctx).unwrap();
        let first = a.append(&entry()).unwrap();
        let second = b.append(&entry()).unwrap();
        assert_eq!(first.run_id(), second.run_id());
        assert_eq!(first.entry(), second.entry());
        assert_ne!(first, second, "worker/file identity is not a reset counter");
    }
    #[test]
    fn valid_crc_cannot_hide_foreign_reference_or_entry_order() {
        for (index, body) in [
            (
                0,
                encode_entry(&GuardedAuditEntryV1::HostDecision {
                    intent: Some(99),
                    at: HostReceiptTimeUs::new(1),
                    reason: GuardedAuditReasonV1::Expired,
                    detail: String::new(),
                })
                .unwrap(),
            ),
            (1, encode_entry(&entry()).unwrap()),
        ] {
            let (p, ctx) = setup();
            let mut w = GuardedAuditWriterV1::create(&p, ctx).unwrap();
            let (bytes, _) = frame(index, w.chain, &body);
            w.file.seek(SeekFrom::Start(HEADER as u64)).unwrap();
            w.file.write_all(&bytes).unwrap();
            let a = read_guarded_audit_v1(&p).unwrap();
            assert!(a.entries.is_empty());
            assert_eq!(a.recovery, GuardedAuditRecoveryV1::Damaged);
        }
    }
    #[test]
    fn finite_entry_limit_and_terminal_reserve_are_distinct() {
        let (p, ctx) = setup();
        let mut w = GuardedAuditWriterV1::create(&p, ctx).unwrap();
        for _ in 0..MAX_ENTRIES {
            w.append(&entry()).unwrap();
        }
        w.finish(close()).unwrap();
        assert_eq!(
            read_guarded_audit_v1(&p).unwrap().entries.len(),
            MAX_ENTRIES
        );
        let (p, ctx) = setup();
        let mut w = GuardedAuditWriterV1::create(&p, ctx).unwrap();
        w.count = MAX_ENTRIES;
        assert!(w.append(&entry()).is_err());
        assert!(w.first_failure().is_some());
    }
}
