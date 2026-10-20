//! Growing, integrity-checked RX-v2 prefix storage. No complete-run footer or
//! live owner is supplied here: even closed segments remain an incomplete run.
use super::*;
use cansim_physical::recording_size::{
    RecordingAppendDecision, RecordingByteUsage, RecordingSizePolicy, RecordingSizeStopReason,
    TraceByteOverhead, TraceLimitBehavior,
};
use std::{
    fs,
    io::{Seek, SeekFrom},
    path::PathBuf,
};

const PREFIX_MAGIC: &[u8; 8] = b"CSRXSG01";
const PREFIX_HEADER: usize = 71;
const FRAME_OVERHEAD: usize = 17;
const CLOSE_BYTES: u64 = FRAME_OVERHEAD as u64;
const PENDING: &str = "run.pending";
const OVERHEAD: TraceByteOverhead = TraceByteOverhead {
    opening_bytes: PREFIX_HEADER as u64,
    closing_reserve_bytes: CLOSE_BYTES,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentedAppendOutcome {
    Persisted { record_index: u64 },
    LimitReached(RecordingSizeStopReason),
}

/// Finalized is deliberately unrepresentable until producer-bound terminal
/// commitments are implemented. A segment footer is never a source receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentedPrefixRecovery {
    Incomplete,
    Damaged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentedPrefixPage {
    pub run_id: [u8; 16],
    pub source: RxSessionV2ArchiveSource,
    /// Historical record offset, not a CAN-frame number or live cursor.
    pub start_record: u64,
    pub records: Vec<RxSessionV2Record>,
    /// Whole contiguous prefix, not just this page. No source-loss inference.
    pub verified_records: u64,
    /// Verified structure/entries including run.pending; excludes damaged tail.
    pub verified_bytes: u64,
    pub next_record: Option<u64>,
    pub recovery: SegmentedPrefixRecovery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Header {
    run: [u8; 16],
    source: RxSessionV2ArchiveSource,
    policy: RecordingSizePolicy,
    segment: u64,
    first: u64,
    previous: u32,
}
impl Header {
    fn encode(self) -> Vec<u8> {
        let mut b = PREFIX_MAGIC.to_vec();
        b.extend_from_slice(&self.run);
        b.push(match self.source.origin {
            RxSessionV2ArchiveOrigin::SyntheticCFixture => 0,
            RxSessionV2ArchiveOrigin::LiveEsp32Gateway => 1,
        });
        b.extend_from_slice(&self.source.adapter.to_le_bytes());
        b.push(self.source.channel);
        u64_out(&mut b, self.policy.max_trace_bytes());
        u64_out(&mut b, self.policy.max_run_bytes());
        b.push(match self.policy.trace_limit_behavior() {
            TraceLimitBehavior::StopRecording => 0,
            TraceLimitBehavior::ContinueLinkedTrace => 1,
        });
        u64_out(&mut b, self.segment);
        u64_out(&mut b, self.first);
        b.extend_from_slice(&self.previous.to_le_bytes());
        let checksum = crc(0, &b);
        b.extend_from_slice(&checksum.to_le_bytes());
        debug_assert_eq!(b.len(), PREFIX_HEADER);
        b
    }
    fn decode(b: &[u8]) -> io::Result<Self> {
        if b.len() != PREFIX_HEADER {
            return Err(invalid());
        }
        let mut c = Cursor::new(b);
        if c.take(8)? != PREFIX_MAGIC {
            return Err(invalid());
        }
        let run = c.take(16)?.try_into().unwrap();
        let origin = match c.byte()? {
            0 => RxSessionV2ArchiveOrigin::SyntheticCFixture,
            1 => RxSessionV2ArchiveOrigin::LiveEsp32Gateway,
            _ => return Err(invalid()),
        };
        let source = RxSessionV2ArchiveSource {
            origin,
            adapter: c.u32()?,
            channel: c.byte()?,
        };
        let trace = c.u64()?;
        let total = c.u64()?;
        let behavior = match c.byte()? {
            0 => TraceLimitBehavior::StopRecording,
            1 => TraceLimitBehavior::ContinueLinkedTrace,
            _ => return Err(invalid()),
        };
        let h = Self {
            run,
            source,
            policy: RecordingSizePolicy::new(trace, total, behavior).map_err(|_| invalid())?,
            segment: c.u64()?,
            first: c.u64()?,
            previous: c.u32()?,
        };
        if run == [0; 16] || source.adapter == 0 || c.u32()? != crc(0, &b[..PREFIX_HEADER - 4]) {
            return Err(invalid());
        }
        c.done()?;
        Ok(h)
    }
    fn chain(self) -> u32 {
        crc(0, &self.encode()[..PREFIX_HEADER - 4])
    }
}
fn name(index: u64) -> String {
    format!("segment-{index:020}.csrg")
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
fn regular(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.file_type().is_file() {
        Ok(())
    } else {
        Err(invalid())
    }
}
fn write_verified(file: &mut File, offset: u64, bytes: &[u8]) -> io::Result<()> {
    file.seek(SeekFrom::Start(offset))?;
    file.write_all(bytes)?;
    file.flush()?;
    file.seek(SeekFrom::Start(offset))?;
    let mut observed = vec![0; bytes.len()];
    file.read_exact(&mut observed)?;
    if observed != bytes {
        return Err(invalid());
    }
    file.sync_all()
}
fn frame(kind: u8, index: u64, payload: &[u8], previous: u32) -> Vec<u8> {
    let mut b = Vec::with_capacity(payload.len() + FRAME_OVERHEAD);
    b.extend_from_slice(&((9 + payload.len()) as u32).to_le_bytes());
    b.push(kind);
    u64_out(&mut b, index);
    b.extend_from_slice(payload);
    let checksum = crc(previous, &b);
    b.extend_from_slice(&checksum.to_le_bytes());
    b
}
fn frame_chain(b: &[u8]) -> u32 {
    u32::from_le_bytes(b[b.len() - 4..].try_into().unwrap())
}
fn validate_start(h: Header) -> io::Result<RecordingByteUsage> {
    h.policy.start_usage(OVERHEAD).map_err(|_| invalid())?;
    // The master header is a separate file charged only to the first trace.
    // Reserve one minimum encoded Read record plus closure before creating dirs.
    let usage = RecordingByteUsage {
        trace_bytes: (PREFIX_HEADER * 2) as u64,
        run_bytes: (PREFIX_HEADER * 2) as u64,
    };
    if h.run == [0; 16]
        || h.source.adapter == 0
        || h.policy
            .assess_append(usage, (11 + FRAME_OVERHEAD) as u64, OVERHEAD)
            .map_err(|_| invalid())?
            != RecordingAppendDecision::AppendHere
    {
        return Err(invalid());
    }
    Ok(usage)
}

#[derive(Debug)]
pub struct RxSessionV2SegmentedWriter {
    directory: PathBuf,
    header: Header,
    file: File,
    offset: u64,
    usage: RecordingByteUsage,
    count: u64,
    chain: u32,
    failed: Option<String>,
    limit: Option<RecordingSizeStopReason>,
    closed: bool,
    #[cfg(test)]
    inject: Option<Injection>,
}
impl RxSessionV2SegmentedWriter {
    /// Caller owns the selected new directory/run identity. No parent creation,
    /// overwrite, source open, implicit cleanup or production size default.
    pub fn create(
        directory: impl AsRef<Path>,
        run_id: [u8; 16],
        source: RxSessionV2ArchiveSource,
        policy: RecordingSizePolicy,
    ) -> io::Result<Self> {
        let header = Header {
            run: run_id,
            source,
            policy,
            segment: 0,
            first: 0,
            previous: 0,
        };
        let usage = validate_start(header)?;
        let directory = directory.as_ref().to_owned();
        let mut dir = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            dir.mode(0o700);
        }
        dir.create(&directory)?;
        let bytes = header.encode();
        write_verified(&mut private_file(&directory.join(PENDING))?, 0, &bytes)?;
        let mut file = private_file(&directory.join(name(0)))?;
        write_verified(&mut file, 0, &bytes)?;
        Ok(Self {
            directory,
            header,
            file,
            offset: PREFIX_HEADER as u64,
            usage,
            count: 0,
            chain: header.chain(),
            failed: None,
            limit: None,
            closed: false,
            #[cfg(test)]
            inject: None,
        })
    }
    #[must_use]
    pub const fn acknowledged_records(&self) -> u64 {
        self.count
    }
    #[must_use]
    pub const fn segment_index(&self) -> u64 {
        self.header.segment
    }
    /// Successfully written/read-back/synced artifact bytes. After an uncertain
    /// write, observable file bytes may exceed this settled accounting value.
    #[must_use]
    pub const fn stored_bytes(&self) -> u64 {
        self.usage.run_bytes
    }
    #[must_use]
    pub fn first_failure(&self) -> Option<&str> {
        self.failed.as_deref()
    }
    #[must_use]
    pub const fn limit_reason(&self) -> Option<RecordingSizeStopReason> {
        self.limit
    }
    fn available(&self) -> io::Result<()> {
        if self.failed.is_some() || self.closed {
            Err(io::Error::other("segmented prefix is failed or closed"))
        } else {
            Ok(())
        }
    }
    fn latch<T>(&mut self, result: io::Result<T>) -> io::Result<T> {
        if let Err(e) = &result {
            self.failed
                .get_or_insert_with(|| e.to_string().chars().take(128).collect());
        }
        result
    }
    fn write_frame(&mut self, bytes: &[u8]) -> io::Result<()> {
        #[cfg(test)]
        if self.inject == Some(Injection::PartialWrite) {
            self.file.seek(SeekFrom::Start(self.offset))?;
            self.file.write_all(&bytes[..bytes.len() / 2])?;
            return Err(io::Error::other("injected partial prefix write"));
        }
        write_verified(&mut self.file, self.offset, bytes)?;
        #[cfg(test)]
        if self.inject == Some(Injection::Sync) {
            return Err(io::Error::other("injected prefix sync uncertainty"));
        }
        self.offset += bytes.len() as u64;
        self.usage.trace_bytes += bytes.len() as u64;
        self.usage.run_bytes += bytes.len() as u64;
        self.chain = frame_chain(bytes);
        Ok(())
    }
    fn close_segment(&mut self) -> io::Result<()> {
        self.write_frame(&frame(1, self.count, &[], self.chain))
    }
    fn rotate(&mut self) -> io::Result<()> {
        let next = self.header.segment.checked_add(1).ok_or_else(invalid)?;
        self.close_segment()?;
        #[cfg(test)]
        if self.inject == Some(Injection::NextHeader) {
            return Err(io::Error::other("injected next-header failure"));
        }
        let header = Header {
            segment: next,
            first: self.count,
            previous: self.chain,
            ..self.header
        };
        let mut file = private_file(&self.directory.join(name(next)))?;
        write_verified(&mut file, 0, &header.encode())?;
        self.file = file;
        self.header = header;
        self.offset = PREFIX_HEADER as u64;
        self.usage.trace_bytes = PREFIX_HEADER as u64;
        self.usage.run_bytes += PREFIX_HEADER as u64;
        self.chain = header.chain();
        Ok(())
    }
    /// Persist one record only after read-back/sync. Size exhaustion closes
    /// record admission, not the source. An I/O/validation error latches forever.
    pub fn append(&mut self, record: &RxSessionV2Record) -> io::Result<SegmentedAppendOutcome> {
        self.available()?;
        if self.limit.is_some() {
            return Err(io::Error::other("prefix recording size limit reached"));
        }
        let result = (|| {
            let next_count = self.count.checked_add(1).ok_or_else(invalid)?;
            let payload = record_out(record)?;
            let bytes = frame(0, self.count, &payload, self.chain);
            match self
                .header
                .policy
                .assess_append(self.usage, bytes.len() as u64, OVERHEAD)
                .map_err(|_| invalid())?
            {
                RecordingAppendDecision::Stop(reason) => {
                    self.limit = Some(reason);
                    return Ok(SegmentedAppendOutcome::LimitReached(reason));
                }
                RecordingAppendDecision::ContinueLinkedTrace => self.rotate()?,
                RecordingAppendDecision::AppendHere => (),
            }
            // Rotation changes the checksum predecessor, not record identity.
            let bytes = frame(0, self.count, &payload, self.chain);
            self.write_frame(&bytes)?;
            let record_index = self.count;
            self.count = next_count;
            Ok(SegmentedAppendOutcome::Persisted { record_index })
        })();
        self.latch(result)
    }
    /// Structural prefix closure only. Keep run.pending; there is no producer
    /// terminal receipt here, hence neither Finalized nor confirmed source Stop.
    pub fn close_prefix(&mut self) -> io::Result<()> {
        self.available()?;
        let result = self.close_segment();
        self.latch(result)?;
        self.closed = true;
        Ok(())
    }
}

/// Sequential verification with memory bounded by one frame plus the requested
/// page. Never follows a later valid segment across a gap/corruption. Scan cost
/// grows with the run; this is not a time index or concurrent snapshot promise.
pub fn read_rx_v2_segmented_page(
    directory: impl AsRef<Path>,
    from_record: u64,
    limit: usize,
) -> io::Result<SegmentedPrefixPage> {
    if !(1..=256).contains(&limit) {
        return Err(invalid());
    }
    let directory = directory.as_ref();
    if !fs::symlink_metadata(directory)?.file_type().is_dir() {
        return Err(invalid());
    }
    regular(&directory.join(PENDING))?;
    let mut marker = Vec::new();
    File::open(directory.join(PENDING))?
        .take((PREFIX_HEADER + 1) as u64)
        .read_to_end(&mut marker)?;
    let root = Header::decode(&marker)?;
    validate_start(root)?;
    if root.segment != 0 || root.first != 0 || root.previous != 0 {
        return Err(invalid());
    }
    // Count/maximum scalars detect gaps without retaining/sorting a file list.
    let mut files = 0u64;
    let mut highest = None;
    let mut damaged = false;
    for item in fs::read_dir(directory)? {
        let item = item?;
        let file_name = item.file_name();
        if file_name == PENDING {
            continue;
        }
        let index = file_name
            .to_str()
            .and_then(|s| s.strip_prefix("segment-"))
            .and_then(|s| s.strip_suffix(".csrg"))
            .and_then(|s| s.parse::<u64>().ok());
        if let Some(index) = index.filter(|i| file_name == name(*i).as_str()) {
            files = files.checked_add(1).ok_or_else(invalid)?;
            highest = Some(highest.map_or(index, |old: u64| old.max(index)));
        } else {
            damaged = true;
        }
    }
    if highest.is_some_and(|h| h.checked_add(1) != Some(files)) {
        damaged = true;
    }
    let mut out = SegmentedPrefixPage {
        run_id: root.run,
        source: root.source,
        start_record: from_record,
        records: Vec::with_capacity(limit),
        verified_records: 0,
        verified_bytes: PREFIX_HEADER as u64,
        next_record: None,
        recovery: SegmentedPrefixRecovery::Incomplete,
    };
    let mut previous = 0;
    for index in 0..files {
        // A linked header is invalid under a stop-at-limit snapshot, even if
        // its integrity fields were recomputed consistently.
        if index != 0 && root.policy.trace_limit_behavior() == TraceLimitBehavior::StopRecording {
            damaged = true;
            break;
        }
        let path = directory.join(name(index));
        if regular(&path).is_err() {
            damaged = true;
            break;
        }
        let mut file = File::open(&path)?;
        let length = file.metadata()?.len();
        let expected = Header {
            segment: index,
            first: out.verified_records,
            previous,
            ..root
        };
        let mut b = [0; PREFIX_HEADER];
        if file.read_exact(&mut b).is_err() || Header::decode(&b).ok() != Some(expected) {
            damaged = true;
            break;
        }
        let mut chain = expected.chain();
        let mut offset = PREFIX_HEADER as u64;
        let mut trace_bytes =
            PREFIX_HEADER as u64 + if index == 0 { PREFIX_HEADER as u64 } else { 0 };
        if u128::from(trace_bytes) + u128::from(CLOSE_BYTES)
            > u128::from(root.policy.max_trace_bytes())
            || u128::from(out.verified_bytes) + PREFIX_HEADER as u128 + u128::from(CLOSE_BYTES)
                > u128::from(root.policy.max_run_bytes())
        {
            damaged = true;
            break;
        }
        out.verified_bytes += PREFIX_HEADER as u64;
        let mut footer = false;
        while offset < length {
            let mut n = [0; 4];
            if file.read_exact(&mut n).is_err() {
                damaged = true;
                break;
            }
            let n = u32::from_le_bytes(n) as usize;
            if !(9..=9 + MAX_ENTRY).contains(&n) {
                damaged = true;
                break;
            }
            let size = (n + 8) as u64;
            if size > length - offset
                || u128::from(trace_bytes) + u128::from(size)
                    > u128::from(root.policy.max_trace_bytes())
                || u128::from(out.verified_bytes) + u128::from(size)
                    > u128::from(root.policy.max_run_bytes())
            {
                damaged = true;
                break;
            }
            let mut body = vec![0; n + 4];
            if file.read_exact(&mut body).is_err() {
                damaged = true;
                break;
            }
            let mut encoded = (n as u32).to_le_bytes().to_vec();
            encoded.extend_from_slice(&body[..n]);
            let checksum = u32::from_le_bytes(body[n..].try_into().unwrap());
            let record_index = u64::from_le_bytes(body[1..9].try_into().unwrap());
            if checksum != crc(chain, &encoded) || record_index != out.verified_records {
                damaged = true;
                break;
            }
            match body[0] {
                0 => {
                    if u128::from(trace_bytes) + u128::from(size) + u128::from(CLOSE_BYTES)
                        > u128::from(root.policy.max_trace_bytes())
                        || u128::from(out.verified_bytes)
                            + u128::from(size)
                            + u128::from(CLOSE_BYTES)
                            > u128::from(root.policy.max_run_bytes())
                    {
                        damaged = true;
                        break;
                    }
                    let decoded = record_in(&body[9..n]);
                    let Ok(record) = decoded else {
                        damaged = true;
                        break;
                    };
                    if record_out(&record).ok().as_deref() != Some(&body[9..n]) {
                        damaged = true;
                        break;
                    }
                    if out.verified_records >= from_record && out.records.len() < limit {
                        out.records.push(record);
                    }
                    let Some(next) = out.verified_records.checked_add(1) else {
                        damaged = true;
                        break;
                    };
                    out.verified_records = next;
                }
                1 if n == 9 => {
                    footer = true;
                }
                _ => {
                    damaged = true;
                    break;
                }
            }
            offset += size;
            trace_bytes += size;
            out.verified_bytes += size;
            chain = checksum;
            if footer {
                if offset != length {
                    damaged = true;
                }
                break;
            }
        }
        previous = chain;
        if offset != length || (index + 1 < files && !footer) {
            damaged = true;
            break;
        }
    }
    if damaged {
        out.recovery = SegmentedPrefixRecovery::Damaged;
    }
    let end = from_record
        .checked_add(out.records.len() as u64)
        .ok_or_else(invalid)?;
    if end < out.verified_records {
        out.next_record = Some(end);
    }
    Ok(out)
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Injection {
    PartialWrite,
    Sync,
    NextHeader,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            for _ in 0..128 {
                let p = std::env::temp_dir().join(format!(
                    "cansim-prefix-fault-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&p) {
                    Ok(()) => return Self(p),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("{e}"),
                }
            }
            panic!("test directory capacity exhausted");
        }
        fn run(&self) -> PathBuf {
            self.0.join("run")
        }
        fn writer(&self, budget: u64) -> RxSessionV2SegmentedWriter {
            RxSessionV2SegmentedWriter::create(
                self.run(),
                [1; 16],
                RxSessionV2ArchiveSource {
                    origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
                    adapter: 1,
                    channel: 0,
                },
                RecordingSizePolicy::new(256, budget, TraceLimitBehavior::ContinueLinkedTrace)
                    .unwrap(),
            )
            .unwrap()
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    fn record(n: u64) -> RxSessionV2Record {
        RxSessionV2Record::Read {
            at: HostReceiptTimeUs::new(n),
            bytes: n.to_le_bytes().to_vec(),
        }
    }

    #[test]
    fn prefix_reader_checks_header_bytes_against_cumulative_budget() {
        let f = Fixture::new();
        let mut w = f.writer(200);
        w.append(&record(0)).unwrap();
        w.close_prefix().unwrap();
        let stored = w.stored_bytes();
        let header = Header {
            segment: 1,
            first: 1,
            previous: w.chain,
            ..w.header
        };
        // A valid linked header cannot bypass the run limit just because it
        // contains no records. Such bytes cannot be emitted by the writer.
        fs::write(f.run().join(name(1)), header.encode()).unwrap();
        let page = read_rx_v2_segmented_page(f.run(), 0, 1).unwrap();
        assert_eq!(page.recovery, SegmentedPrefixRecovery::Damaged);
        assert_eq!(page.verified_bytes, stored);
        assert_eq!(page.verified_records, 1);
    }

    #[test]
    fn stop_policy_cannot_import_a_linked_tail_even_with_valid_checksums() {
        let f = Fixture::new();
        let mut w = RxSessionV2SegmentedWriter::create(
            f.run(),
            [1; 16],
            RxSessionV2ArchiveSource {
                origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
                adapter: 1,
                channel: 0,
            },
            RecordingSizePolicy::new(256, 10000, TraceLimitBehavior::StopRecording).unwrap(),
        )
        .unwrap();
        w.append(&record(0)).unwrap();
        w.close_prefix().unwrap();
        let stored = w.stored_bytes();
        let header = Header {
            segment: 1,
            first: 1,
            previous: w.chain,
            ..w.header
        };
        fs::write(f.run().join(name(1)), header.encode()).unwrap();
        let page = read_rx_v2_segmented_page(f.run(), 0, 2).unwrap();
        assert_eq!(page.recovery, SegmentedPrefixRecovery::Damaged);
        assert_eq!(page.verified_bytes, stored);
    }

    #[test]
    fn counter_exhaustion_refuses_before_writing() {
        let f = Fixture::new();
        let mut w = f.writer(10000);
        let original = fs::read(f.run().join(name(0))).unwrap();
        w.count = u64::MAX;
        assert!(w.append(&record(0)).is_err());
        assert!(w.first_failure().is_some());
        assert_eq!(fs::read(f.run().join(name(0))).unwrap(), original);
    }

    #[test]
    fn prefix_reader_preserves_the_same_closure_reserve_as_the_writer() {
        let f = Fixture::new();
        let mut w = f.writer(10000);
        for n in 0..2 {
            w.append(&record(n)).unwrap();
        }
        let extra = frame(0, 2, &record_out(&record(2)).unwrap(), w.chain);
        // Fits physical bytes, but not the reserved closure; reject as damage.
        write_verified(&mut w.file, w.offset, &extra).unwrap();
        let page = read_rx_v2_segmented_page(f.run(), 0, 3).unwrap();
        assert_eq!(page.recovery, SegmentedPrefixRecovery::Damaged);
        assert_eq!(page.records, vec![record(0), record(1)]);
    }

    #[test]
    fn prefix_write_uncertainty_latches_without_a_retry_or_completion() {
        for injection in [Injection::PartialWrite, Injection::Sync] {
            let f = Fixture::new();
            let mut w = f.writer(10000);
            w.inject = Some(injection);
            assert!(w.append(&record(0)).is_err());
            assert_eq!(w.acknowledged_records(), 0);
            let first = w.first_failure().unwrap().to_owned();
            let bytes = fs::read(f.run().join(name(0))).unwrap();
            w.inject = None;
            assert!(w.append(&record(0)).is_err());
            assert!(w.close_prefix().is_err());
            assert_eq!(w.first_failure(), Some(first.as_str()));
            assert_eq!(fs::read(f.run().join(name(0))).unwrap(), bytes);
            assert!(f.run().join(PENDING).exists());
            let page = read_rx_v2_segmented_page(f.run(), 0, 1).unwrap();
            // Visible fully written bytes can exceed the acknowledged count.
            assert_eq!(
                page.verified_records,
                u64::from(injection == Injection::Sync)
            );
        }
    }

    #[test]
    fn interrupted_rotation_and_partial_closure_keep_prefix_truth() {
        let f = Fixture::new();
        let mut w = f.writer(10000);
        for n in 0..2 {
            w.append(&record(n)).unwrap();
        }
        w.inject = Some(Injection::NextHeader);
        assert!(w.append(&record(2)).is_err());
        assert_eq!(w.acknowledged_records(), 2);
        let page = read_rx_v2_segmented_page(f.run(), 0, 3).unwrap();
        assert_eq!(page.records, vec![record(0), record(1)]);
        assert_eq!(page.recovery, SegmentedPrefixRecovery::Incomplete);

        let other = Fixture::new();
        let mut w = other.writer(10000);
        w.append(&record(0)).unwrap();
        w.inject = Some(Injection::PartialWrite);
        assert!(w.close_prefix().is_err());
        let page = read_rx_v2_segmented_page(other.run(), 0, 1).unwrap();
        assert_eq!(page.records, vec![record(0)]);
        assert_eq!(page.recovery, SegmentedPrefixRecovery::Damaged);
    }
}
