//! Incremental wire3 records with independent source and storage completion.
use crate::session_v3_archive::{record_in, record_out};
use cansim_physical::gateway_capabilities_v3::GatewayCapabilitiesV3;
use cansim_physical::session_v3_recording::*;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const MAGIC: &[u8; 8] = b"CSRXV3S1";
const HEADER: usize = 42;
const MAX_ENTRY: usize = 1024;
const RESERVE: u64 = 512;
const MIN_BUDGET: u64 = 4096;
const MAX_BUDGET: u64 = 4 * 1024 * 1024 * 1024;
const MAX_PAGE: usize = 256;
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid RX-v3 stream")
}
fn crc(previous: u32, bytes: &[u8]) -> u32 {
    let mut b = previous.to_le_bytes().to_vec();
    b.extend_from_slice(bytes);
    crate::crc32c(&b)
}
fn digest(previous: u32, index: u64, bytes: &[u8]) -> u32 {
    let mut b = index.to_le_bytes().to_vec();
    b.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    b.extend_from_slice(bytes);
    crc(previous, &b)
}
fn marker(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".pending");
    PathBuf::from(s)
}
fn marker_matches(path: &Path, header: &[u8]) -> io::Result<bool> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.file_type().is_file() || metadata.len() != HEADER as u64 {
        return Ok(false);
    }
    let mut bytes = Vec::with_capacity(HEADER + 1);
    File::open(path)?
        .take((HEADER + 1) as u64)
        .read_to_end(&mut bytes)?;
    Ok(bytes == header)
}
fn private(path: &Path) -> io::Result<File> {
    let mut o = OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(path)
}
fn header(run: [u8; 16], source: RxSessionV3ArchiveSource, budget: u64) -> io::Result<Vec<u8>> {
    if run == [0; 16] || source.adapter == 0 || !(MIN_BUDGET..=MAX_BUDGET).contains(&budget) {
        return Err(invalid());
    }
    let mut b = MAGIC.to_vec();
    b.extend_from_slice(&run);
    b.push(match source.origin {
        RxSessionV3ArchiveOrigin::SyntheticCFixture => 0,
        RxSessionV3ArchiveOrigin::LiveEsp32Gateway => 1,
    });
    b.extend_from_slice(&source.adapter.to_le_bytes());
    b.push(source.channel);
    b.extend_from_slice(&budget.to_le_bytes());
    let c = crc(0, &b);
    b.extend_from_slice(&c.to_le_bytes());
    Ok(b)
}
fn summary_out(s: &RxSessionV3Summary) -> io::Result<Vec<u8>> {
    if s.stop_confirmed != (s.state == RxSessionV3State::Stopped && s.first_fault.is_none())
        || (s.state == RxSessionV3State::Failed) != s.first_fault.is_some()
    {
        return Err(invalid());
    }
    let fault = s.first_fault.as_deref().unwrap_or("").as_bytes();
    if fault.len() > 256 {
        return Err(invalid());
    }
    let mut b = vec![
        match s.state {
            RxSessionV3State::Settling => 0,
            RxSessionV3State::Discovering => 1,
            RxSessionV3State::AwaitingReady => 2,
            RxSessionV3State::Capturing => 3,
            RxSessionV3State::Stopping => 4,
            RxSessionV3State::Stopped => 5,
            RxSessionV3State::Failed => 6,
        },
        u8::from(s.stop_confirmed),
    ];
    b.extend_from_slice(&s.selected_profile.encode().map_err(|_| invalid())?);
    b.extend_from_slice(&s.frames.to_le_bytes());
    b.push(u8::from(s.first_fault.is_some()));
    b.extend_from_slice(&(fault.len() as u16).to_le_bytes());
    b.extend_from_slice(fault);
    Ok(b)
}
fn summary_in(b: &[u8]) -> io::Result<RxSessionV3Summary> {
    if b.len() < 22 {
        return Err(invalid());
    }
    let state = match b[0] {
        0 => RxSessionV3State::Settling,
        1 => RxSessionV3State::Discovering,
        2 => RxSessionV3State::AwaitingReady,
        3 => RxSessionV3State::Capturing,
        4 => RxSessionV3State::Stopping,
        5 => RxSessionV3State::Stopped,
        6 => RxSessionV3State::Failed,
        _ => return Err(invalid()),
    };
    let stop_confirmed = match b[1] {
        0 => false,
        1 => true,
        _ => return Err(invalid()),
    };
    let selected_profile = GatewayCapabilitiesV3::decode(&b[2..11]).map_err(|_| invalid())?;
    let frames = u64::from_le_bytes(b[11..19].try_into().unwrap());
    let has = match b[19] {
        0 => false,
        1 => true,
        _ => return Err(invalid()),
    };
    let n = u16::from_le_bytes(b[20..22].try_into().unwrap()) as usize;
    if b.len() != 22 + n || (!has && n != 0) {
        return Err(invalid());
    }
    let first_fault = if has {
        Some(
            std::str::from_utf8(&b[22..])
                .map_err(|_| invalid())?
                .to_owned(),
        )
    } else {
        None
    };
    let s = RxSessionV3Summary {
        state,
        selected_profile,
        stop_confirmed,
        frames,
        first_fault,
    };
    if summary_out(&s)? != b {
        return Err(invalid());
    }
    Ok(s)
}
fn entry(kind: u8, index: u64, body: &[u8], previous: u32) -> io::Result<Vec<u8>> {
    if body.len() > MAX_ENTRY {
        return Err(invalid());
    }
    let mut b = ((9 + body.len()) as u32).to_le_bytes().to_vec();
    b.push(kind);
    b.extend_from_slice(&index.to_le_bytes());
    b.extend_from_slice(body);
    let c = crc(previous, &b);
    b.extend_from_slice(&c.to_le_bytes());
    Ok(b)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RxSessionV3StreamAppendOutcome {
    Persisted { record_index: u64 },
    LimitReached,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RxSessionV3StreamRecovery {
    Finalized,
    Incomplete,
    Damaged,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RxSessionV3StreamPage {
    pub run_id: [u8; 16],
    pub source: RxSessionV3ArchiveSource,
    pub start_record: u64,
    pub records: Vec<RxSessionV3Record>,
    pub verified_records: u64,
    pub next_record: Option<u64>,
    pub recovery: RxSessionV3StreamRecovery,
    pub summary: Option<RxSessionV3Summary>,
}
#[derive(Debug)]
pub struct RxSessionV3StreamProducer {
    header: Vec<u8>,
    count: u64,
    digest: u32,
}
#[derive(Debug)]
pub struct RxSessionV3StreamCommitment {
    producer: RxSessionV3StreamProducer,
    summary: RxSessionV3Summary,
}
impl RxSessionV3StreamProducer {
    pub fn observe(&mut self, r: &RxSessionV3Record) -> io::Result<()> {
        let n = self.count.checked_add(1).ok_or_else(invalid)?;
        self.digest = digest(self.digest, self.count, &record_out(r)?);
        self.count = n;
        Ok(())
    }
    pub fn close(self, summary: RxSessionV3Summary) -> io::Result<RxSessionV3StreamCommitment> {
        summary_out(&summary)?;
        Ok(RxSessionV3StreamCommitment {
            producer: self,
            summary,
        })
    }
}
#[derive(Debug)]
pub struct RxSessionV3StreamWriter {
    path: PathBuf,
    file: File,
    header: Vec<u8>,
    budget: u64,
    bytes: u64,
    count: u64,
    chain: u32,
    digest: u32,
    failed: bool,
    closed: bool,
}
impl RxSessionV3StreamWriter {
    pub fn create(
        path: impl AsRef<Path>,
        run_id: [u8; 16],
        source: RxSessionV3ArchiveSource,
        budget: u64,
    ) -> io::Result<Self> {
        let h = header(run_id, source, budget)?;
        let path = path.as_ref().to_owned();
        // Claim the data path first: a duplicate must never place a marker
        // beside an already finalized artifact.
        let mut file = private(&path)?;
        let mut pending = private(&marker(&path))?;
        pending.write_all(&h)?;
        pending.sync_all()?;
        file.write_all(&h)?;
        file.sync_all()?;
        let chain = u32::from_le_bytes(h[HEADER - 4..].try_into().unwrap());
        Ok(Self {
            path,
            file,
            header: h,
            budget,
            bytes: HEADER as u64,
            count: 0,
            chain,
            digest: chain,
            failed: false,
            closed: false,
        })
    }
    pub fn producer(&self) -> io::Result<RxSessionV3StreamProducer> {
        if self.failed || self.closed || self.count != 0 {
            return Err(invalid());
        }
        Ok(RxSessionV3StreamProducer {
            header: self.header.clone(),
            count: 0,
            digest: self.digest,
        })
    }
    pub fn acknowledged_records(&self) -> u64 {
        self.count
    }
    pub fn stored_bytes(&self) -> u64 {
        self.bytes
    }
    pub fn append(&mut self, r: &RxSessionV3Record) -> io::Result<RxSessionV3StreamAppendOutcome> {
        if self.failed || self.closed {
            return Err(io::Error::other("stream is sealed incomplete or closed"));
        }
        let result = (|| {
            let next = self.count.checked_add(1).ok_or_else(invalid)?;
            let body = record_out(r)?;
            let frame = entry(0, self.count, &body, self.chain)?;
            if self
                .bytes
                .checked_add(frame.len() as u64)
                .and_then(|n| n.checked_add(RESERVE))
                .is_none_or(|n| n > self.budget)
            {
                self.failed = true;
                return Ok(RxSessionV3StreamAppendOutcome::LimitReached);
            }
            self.file.write_all(&frame)?;
            self.file.flush()?;
            self.bytes += frame.len() as u64;
            self.chain = u32::from_le_bytes(frame[frame.len() - 4..].try_into().unwrap());
            self.digest = digest(self.digest, self.count, &body);
            let index = self.count;
            self.count = next;
            Ok(RxSessionV3StreamAppendOutcome::Persisted {
                record_index: index,
            })
        })();
        if result.is_err() {
            self.failed = true
        }
        result
    }
    pub fn finish(&mut self, terminal: RxSessionV3StreamCommitment) -> io::Result<()> {
        if self.failed || self.closed {
            return Err(io::Error::other("stream is sealed incomplete or closed"));
        }
        let result = (|| {
            if terminal.producer.header != self.header
                || terminal.producer.count != self.count
                || terminal.producer.digest != self.digest
            {
                return Err(invalid());
            }
            self.file.sync_all()?;
            let scan = scan(&self.path, 0, 1)?;
            if scan.page.recovery != RxSessionV3StreamRecovery::Incomplete
                || scan.page.verified_records != self.count
                || scan.digest != self.digest
                || scan.bytes != self.bytes
                || !marker_matches(&marker(&self.path), &self.header)?
            {
                return Err(invalid());
            }
            let mut body = self.digest.to_le_bytes().to_vec();
            body.extend_from_slice(&summary_out(&terminal.summary)?);
            let frame = entry(1, self.count, &body, self.chain)?;
            if self.bytes + frame.len() as u64 > self.budget {
                return Err(invalid());
            }
            self.file.write_all(&frame)?;
            self.file.flush()?;
            self.file.sync_all()?;
            fs::remove_file(marker(&self.path))?;
            self.closed = true;
            Ok(())
        })();
        if result.is_err() {
            self.failed = true
        }
        result
    }
}
struct Scan {
    page: RxSessionV3StreamPage,
    digest: u32,
    bytes: u64,
}
fn scan(path: &Path, start: u64, limit: usize) -> io::Result<Scan> {
    if limit == 0 || limit > MAX_PAGE {
        return Err(invalid());
    }
    let meta = fs::symlink_metadata(path)?;
    if !meta.file_type().is_file() {
        return Err(invalid());
    }
    let mut f = File::open(path)?;
    let mut h = [0u8; HEADER];
    f.read_exact(&mut h)?;
    if &h[..8] != MAGIC {
        return Err(invalid());
    }
    let run: [u8; 16] = h[8..24].try_into().unwrap();
    let origin = match h[24] {
        0 => RxSessionV3ArchiveOrigin::SyntheticCFixture,
        1 => RxSessionV3ArchiveOrigin::LiveEsp32Gateway,
        _ => return Err(invalid()),
    };
    let source = RxSessionV3ArchiveSource {
        origin,
        adapter: u32::from_le_bytes(h[25..29].try_into().unwrap()),
        channel: h[29],
    };
    let budget = u64::from_le_bytes(h[30..38].try_into().unwrap());
    if header(run, source, budget)? != h {
        return Err(invalid());
    }
    let marker_path = marker(path);
    let pending = match fs::symlink_metadata(&marker_path) {
        Ok(m) if m.file_type().is_file() => Some(marker_matches(&marker_path, &h)?),
        Ok(_) => Some(false),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let mut page = RxSessionV3StreamPage {
        run_id: run,
        source,
        start_record: start,
        records: Vec::new(),
        verified_records: 0,
        next_record: None,
        recovery: RxSessionV3StreamRecovery::Incomplete,
        summary: None,
    };
    let mut chain = u32::from_le_bytes(h[38..42].try_into().unwrap());
    let mut hash = chain;
    let mut bytes = HEADER as u64;
    let mut terminal = None;
    loop {
        let mut len = [0u8; 4];
        match f.read(&mut len) {
            Ok(0) => break,
            Ok(4) => (),
            Ok(_) => {
                page.recovery = RxSessionV3StreamRecovery::Damaged;
                break;
            }
            Err(e) => return Err(e),
        }
        let n = u32::from_le_bytes(len) as usize;
        if !(9..=MAX_ENTRY + 9).contains(&n) || bytes + (n + 8) as u64 > budget {
            page.recovery = RxSessionV3StreamRecovery::Damaged;
            break;
        }
        let mut rest = vec![0; n + 4];
        if let Err(e) = f.read_exact(&mut rest) {
            if e.kind() == io::ErrorKind::UnexpectedEof {
                page.recovery = RxSessionV3StreamRecovery::Damaged;
                break;
            } else {
                return Err(e);
            }
        }
        let mut checked = len.to_vec();
        checked.extend_from_slice(&rest[..n]);
        let next = crc(chain, &checked);
        if next != u32::from_le_bytes(rest[n..].try_into().unwrap())
            || u64::from_le_bytes(rest[1..9].try_into().unwrap()) != page.verified_records
            || terminal.is_some()
        {
            page.recovery = RxSessionV3StreamRecovery::Damaged;
            break;
        }
        let body = &rest[9..n];
        match rest[0] {
            0 => match record_in(body) {
                Ok(record) => {
                    if page.verified_records >= start && page.records.len() < limit {
                        page.records.push(record)
                    }
                    hash = digest(hash, page.verified_records, body);
                    page.verified_records += 1;
                }
                Err(_) => {
                    page.recovery = RxSessionV3StreamRecovery::Damaged;
                    break;
                }
            },
            1 => {
                if body.len() < 4 || u32::from_le_bytes(body[..4].try_into().unwrap()) != hash {
                    page.recovery = RxSessionV3StreamRecovery::Damaged;
                    break;
                }
                match summary_in(&body[4..]) {
                    Ok(s) => terminal = Some(s),
                    Err(_) => {
                        page.recovery = RxSessionV3StreamRecovery::Damaged;
                        break;
                    }
                }
            }
            _ => {
                page.recovery = RxSessionV3StreamRecovery::Damaged;
                break;
            }
        }
        chain = next;
        bytes += (n + 8) as u64;
    }
    if start > page.verified_records {
        return Err(invalid());
    }
    if page.recovery != RxSessionV3StreamRecovery::Damaged {
        if pending == Some(false) {
            page.recovery = RxSessionV3StreamRecovery::Damaged
        } else if pending.is_none() && terminal.is_some() {
            page.recovery = RxSessionV3StreamRecovery::Finalized;
            page.summary = terminal
        }
    }
    let end = start + page.records.len() as u64;
    if end < page.verified_records {
        page.next_record = Some(end)
    }
    Ok(Scan {
        page,
        digest: hash,
        bytes,
    })
}
/// Scan a bounded-memory verified prefix; incomplete/corrupt tails never imply Stop.
pub fn read_rx_v3_stream_page(
    path: impl AsRef<Path>,
    start: u64,
    limit: usize,
) -> io::Result<RxSessionV3StreamPage> {
    Ok(scan(path.as_ref(), start, limit)?.page)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_physical::HostReceiptTimeUs;
    #[test]
    fn failed_write_latches_incomplete_without_source_claim() {
        let root = std::env::temp_dir().join(format!(
            "cansim-v3-fail-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir(&root).unwrap();
        let path = root.join("run");
        let source = RxSessionV3ArchiveSource {
            origin: RxSessionV3ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        };
        let mut writer = RxSessionV3StreamWriter::create(&path, [1; 16], source, 4096).unwrap();
        let producer = writer.producer().unwrap();
        // Replace the owned writer with a read-only handle to force an I/O failure.
        writer.file = File::open(&path).unwrap();
        let record = RxSessionV3Record::Read {
            at: HostReceiptTimeUs::new(1),
            bytes: vec![1],
        };
        assert!(writer.append(&record).is_err());
        assert!(writer.append(&record).is_err());
        let summary = RxSessionV3Summary {
            state: RxSessionV3State::Stopped,
            selected_profile: GatewayCapabilitiesV3 {
                nominal_bitrate_bps: 500000,
                supports_classic_can: true,
                supports_can_fd: true,
                data_bitrate_bps: Some(2000000),
            },
            stop_confirmed: true,
            frames: 0,
            first_fault: None,
        };
        assert!(writer.finish(producer.close(summary).unwrap()).is_err());
        let page = read_rx_v3_stream_page(&path, 0, 1).unwrap();
        assert_eq!(page.recovery, RxSessionV3StreamRecovery::Incomplete);
        assert_eq!(page.summary, None);
        fs::remove_dir_all(root).unwrap();
    }
}
