//! Incremental finite RX file sink. The owner and recorder lifecycle remain
//! independent; synchronous per-entry sync is a low-rate tracer, not a queue.
use super::*;
use std::io::{Seek, SeekFrom};
use std::path::PathBuf;

const TERMINAL_RESERVE: usize = 512;
pub(super) fn pending_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".pending");
    PathBuf::from(name)
}
fn create_private(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}
fn write_verified(file: &mut File, offset: usize, bytes: &[u8]) -> io::Result<()> {
    file.seek(SeekFrom::Start(offset as u64))?;
    file.write_all(bytes)?;
    file.flush()?;
    file.seek(SeekFrom::Start(offset as u64))?;
    let mut observed = vec![0; bytes.len()];
    file.read_exact(&mut observed)?;
    if observed != bytes {
        return Err(invalid());
    }
    file.sync_all()
}
#[derive(Debug)]
pub struct RxSessionV2StreamWriter {
    file: File,
    pending: PathBuf,
    header: Vec<u8>,
    chain: u32,
    initial_chain: u32,
    count: usize,
    offset: usize,
    failed: Option<String>,
    finished: bool,
    #[cfg(test)]
    inject: Option<Injection>,
}
impl RxSessionV2StreamWriter {
    /// Creates a new stream and its pending sidecar before a caller opens any
    /// source. Preflight failure may leave owned incomplete files, never cleanup
    /// that risks removing another artifact. Drop deliberately does not seal.
    pub fn create(path: impl AsRef<Path>, source: RxSessionV2ArchiveSource) -> io::Result<Self> {
        let path = path.as_ref();
        // Create the artifact first: refusing an existing file must not create
        // a pending marker that would poison a previously finalized recording.
        let mut file = create_private(path)?;
        let pending = pending_path(path);
        let mut marker = create_private(&pending)?;
        let (header, chain) = header(source, STREAM_MAGIC);
        write_verified(&mut marker, 0, &header)?;
        write_verified(&mut file, 0, &header)?;
        Ok(Self {
            file,
            pending,
            header,
            chain,
            initial_chain: chain,
            count: 0,
            offset: HEADER,
            failed: None,
            finished: false,
            #[cfg(test)]
            inject: None,
        })
    }
    #[must_use]
    pub const fn acknowledged_records(&self) -> usize {
        self.count
    }
    #[must_use]
    pub fn first_failure(&self) -> Option<&str> {
        self.failed.as_deref()
    }
    fn available(&self) -> io::Result<()> {
        if self.finished || self.failed.is_some() {
            Err(io::Error::other("RX-v2 recording is closed or failed"))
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
    fn write_entry(&mut self, bytes: &[u8]) -> io::Result<()> {
        #[cfg(test)]
        if self.inject == Some(Injection::PartialWrite) {
            self.file.seek(SeekFrom::Start(self.offset as u64))?;
            self.file.write_all(&bytes[..bytes.len() / 2])?;
            return Err(io::Error::other("injected partial write"));
        }
        write_verified(&mut self.file, self.offset, bytes)?;
        #[cfg(test)]
        if self.inject == Some(Injection::Sync) {
            // Full bytes can be visible even though an acknowledgement fails.
            // The pending marker must still prevent clean recovery at finish.
            return Err(io::Error::other("injected sync uncertainty"));
        }
        Ok(())
    }
    /// Acknowledges only after read-back/file sync. Any refusal or uncertain
    /// write latches failure, so no retry can replay an already-written entry.
    pub fn append(&mut self, record: &RxSessionV2Record) -> io::Result<()> {
        self.available()?;
        let result = (|| {
            if self.count == MAX_RECORDS {
                return Err(invalid());
            }
            let mut entry = Vec::new();
            let mut chain = self.chain;
            append(
                &mut entry,
                self.count as u32,
                false,
                &record_out(record)?,
                &mut chain,
            )?;
            if self.offset + entry.len() + TERMINAL_RESERVE > MAX_FILE {
                return Err(invalid());
            }
            self.write_entry(&entry)?;
            self.offset += entry.len();
            self.chain = chain;
            self.count += 1;
            Ok(())
        })();
        self.latch(result)
    }
    /// Seals only a byte-identical prefix and its closed source receipt. This
    /// does not issue capture Stop or invent one when the receipt is unfinished.
    pub fn finish(&mut self, receipt: &RxSessionV2Receipt) -> io::Result<()> {
        self.available()?;
        let result = (|| {
            if receipt.records.len() != self.count {
                return Err(invalid());
            }
            let mut observed = vec![0; HEADER];
            self.file.seek(SeekFrom::Start(0))?;
            self.file.read_exact(&mut observed)?;
            if observed != self.header {
                return Err(invalid());
            }
            let mut chain = self.initial_chain;
            let mut offset = HEADER;
            for (i, record) in receipt.records.iter().enumerate() {
                let mut entry = Vec::new();
                append(
                    &mut entry,
                    i as u32,
                    false,
                    &record_out(record)?,
                    &mut chain,
                )?;
                let mut observed = vec![0; entry.len()];
                self.file.read_exact(&mut observed)?;
                if observed != entry {
                    return Err(invalid());
                }
                offset += entry.len();
            }
            if chain != self.chain
                || offset != self.offset
                || self.file.metadata()?.len() != offset as u64
            {
                return Err(invalid());
            }
            let mut marker = Vec::new();
            File::open(&self.pending)?
                .take((HEADER + 1) as u64)
                .read_to_end(&mut marker)?;
            if marker != self.header {
                return Err(invalid());
            }
            let mut terminal = Vec::new();
            append(
                &mut terminal,
                self.count as u32,
                true,
                &summary_out(&receipt.summary())?,
                &mut chain,
            )?;
            if terminal.len() > TERMINAL_RESERVE || self.offset + terminal.len() > MAX_FILE {
                return Err(invalid());
            }
            self.write_entry(&terminal)?;
            #[cfg(test)]
            if self.inject == Some(Injection::Seal) {
                return Err(io::Error::other("injected seal failure"));
            }
            // Unlink is the LAST fallible action. A subsequent failing sync or
            // verification must never leave clean-looking bytes after Err.
            // Directory-entry/power-loss durability is deliberately not claimed.
            std::fs::remove_file(&self.pending)?;
            self.finished = true;
            Ok(())
        })();
        self.latch(result)
    }
}
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Injection {
    PartialWrite,
    Sync,
    Seal,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    fn path() -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "cansim-v2-fault-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        p.join("stream")
    }
    fn receipt() -> RxSessionV2Receipt {
        RxSessionV2Receipt {
            state: RxSessionV2State::Failed,
            stop_confirmed: false,
            frames: 0,
            records: vec![RxSessionV2Record::Read {
                at: HostReceiptTimeUs::new(1),
                bytes: vec![1, 2, 3, 0],
            }],
            first_fault: Some("source error".into()),
            omitted_records: 1,
            omitted_bytes: 10,
        }
    }
    fn source() -> RxSessionV2ArchiveSource {
        RxSessionV2ArchiveSource {
            origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
            adapter: 1,
            channel: 0,
        }
    }
    #[test]
    fn uncertain_append_or_finish_never_retries_or_looks_finalized() {
        for stage in [Injection::PartialWrite, Injection::Sync, Injection::Seal] {
            for finish in [false, true] {
                if stage == Injection::Seal && !finish {
                    continue;
                }
                let p = path();
                let r = receipt();
                let mut w = RxSessionV2StreamWriter::create(&p, source()).unwrap();
                if finish {
                    w.append(&r.records[0]).unwrap();
                }
                w.inject = Some(stage);
                assert!(
                    if finish {
                        w.finish(&r)
                    } else {
                        w.append(&r.records[0])
                    }
                    .is_err()
                );
                let failure = w.first_failure().unwrap().to_owned();
                let bytes = std::fs::read(&p).unwrap();
                w.inject = None;
                assert!(w.append(&r.records[0]).is_err());
                assert!(w.finish(&r).is_err());
                assert_eq!(w.first_failure(), Some(failure.as_str()));
                assert_eq!(std::fs::read(&p).unwrap(), bytes);
                assert_eq!(w.acknowledged_records(), usize::from(finish));
                drop(w);
                let h = read_rx_v2_archive(p).unwrap();
                assert_ne!(h.recovery, RxSessionV2ArchiveRecovery::Finalized);
                assert!(h.summary.is_none());
            }
        }
    }
    #[test]
    fn marker_create_or_missing_marker_refuses_without_removing_foreign_evidence() {
        let p = path();
        let marker = pending_path(&p);
        std::fs::write(&marker, b"user marker").unwrap();
        assert!(RxSessionV2StreamWriter::create(&p, source()).is_err());
        assert_eq!(std::fs::read(marker).unwrap(), b"user marker");
        let p = path();
        let r = receipt();
        let mut w = RxSessionV2StreamWriter::create(&p, source()).unwrap();
        w.append(&r.records[0]).unwrap();
        std::fs::remove_file(pending_path(&p)).unwrap();
        assert!(w.finish(&r).is_err());
        assert!(read_rx_v2_archive(p).unwrap().summary.is_none());
    }

    #[test]
    fn capacity_and_terminal_reserve_refuse_before_any_entry_write() {
        for full_count in [false, true] {
            let p = path();
            let mut w = RxSessionV2StreamWriter::create(&p, source()).unwrap();
            if full_count {
                w.count = MAX_RECORDS;
            } else {
                w.offset = MAX_FILE - TERMINAL_RESERVE;
            }
            let before = std::fs::read(&p).unwrap();
            assert!(w.append(&receipt().records[0]).is_err());
            assert_eq!(std::fs::read(&p).unwrap(), before);
            assert!(w.first_failure().is_some());
        }
    }
}
