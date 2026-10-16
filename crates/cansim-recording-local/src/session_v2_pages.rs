//! One integrity parser for full finite receipts and bounded offline pages.
use super::*;
use std::io::BufReader;

/// Sequential full-prefix verification with at most 256 selected records.
/// Time is O(file); this is not the future long-recording disk index. Inspect
/// stable files: no atomic snapshot against concurrent filesystem mutation.
pub fn read_rx_v2_archive_page(
    path: impl AsRef<Path>,
    start_record: usize,
    limit: usize,
) -> io::Result<RxSessionV2ArchivePage> {
    if !(1..=256).contains(&limit) {
        return Err(invalid());
    }
    scan(path.as_ref(), start_record, limit)
}

pub(super) fn scan(path: &Path, start: usize, limit: usize) -> io::Result<RxSessionV2ArchivePage> {
    let file = File::open(path)?;
    let length = file.metadata()?.len();
    // Reject oversize before scanning, even if the first entry is damaged.
    if !(HEADER as u64..=MAX_FILE as u64).contains(&length) {
        return Err(invalid());
    }
    // A sidecar only affects stream completion; archive files retain their
    // original semantics. Looking it up cannot delete or repair anything.
    let pending = || match std::fs::symlink_metadata(stream::pending_path(path)) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    };
    scan_reader(
        &mut BufReader::new(file),
        length as usize,
        pending,
        start,
        limit,
    )
}

fn scan_reader(
    reader: &mut impl Read,
    length: usize,
    pending: impl FnOnce() -> io::Result<bool>,
    start: usize,
    limit: usize,
) -> io::Result<RxSessionV2ArchivePage> {
    if !(HEADER..=MAX_FILE).contains(&length) {
        return Err(invalid());
    }
    let mut header = [0; HEADER];
    reader.read_exact(&mut header)?;
    let magic = &header[..8];
    if magic != MAGIC && magic != STREAM_MAGIC {
        return Err(invalid());
    }
    let mut c = Cursor::new(&header[8..]);
    if c.take(2)? != 1u16.to_le_bytes() {
        return Err(invalid());
    }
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
    let mut chain = c.u32()?;
    if chain != crc(0, &header[..HEADER - 4]) {
        return Err(invalid());
    }
    let pending = magic == STREAM_MAGIC && pending()?;
    let mut page = RxSessionV2ArchivePage {
        source,
        start_record: start,
        records: Vec::new(),
        verified_records: 0,
        next_record: None,
        summary: None,
        recovery: RxSessionV2ArchiveRecovery::Incomplete,
    };
    let mut at = HEADER;
    while at < length {
        let result = read_entry(reader, length - at, chain, page.verified_records);
        let (size, checksum, entry) = match result {
            Ok(entry) => entry,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof
                ) =>
            {
                page.recovery = RxSessionV2ArchiveRecovery::Damaged;
                break;
            }
            Err(e) => return Err(e),
        };
        at += size;
        match entry {
            Entry::Terminal(summary) => {
                if at != length {
                    page.recovery = RxSessionV2ArchiveRecovery::Damaged;
                } else if magic != STREAM_MAGIC || !pending {
                    page.summary = Some(summary);
                    page.recovery = RxSessionV2ArchiveRecovery::Finalized;
                }
                break;
            }
            Entry::Record(record) => {
                if page.verified_records == MAX_RECORDS {
                    page.recovery = RxSessionV2ArchiveRecovery::Damaged;
                    break;
                }
                if page.verified_records >= start && page.records.len() < limit {
                    page.records.push(record);
                }
                page.verified_records += 1;
                chain = checksum;
            }
        }
    }
    page.next_record = start
        .checked_add(page.records.len())
        .filter(|n| *n < page.verified_records);
    Ok(page)
}

enum Entry {
    Record(RxSessionV2Record),
    Terminal(RxSessionV2Summary),
}

fn read_entry(
    reader: &mut impl Read,
    remaining: usize,
    chain: u32,
    index: usize,
) -> io::Result<(usize, u32, Entry)> {
    if remaining < 4 {
        return Err(invalid());
    }
    let mut size = [0; 4];
    reader.read_exact(&mut size)?;
    let n = u32::from_le_bytes(size) as usize;
    if !(5..=MAX_ENTRY).contains(&n) || n + 8 > remaining {
        return Err(invalid());
    }
    // Never allocate from an unchecked file length. Even unselected entries
    // must decode: valid CRC alone does not establish supported typed evidence.
    let mut bytes = vec![0; n + 8];
    bytes[..4].copy_from_slice(&size);
    reader.read_exact(&mut bytes[4..])?;
    let checksum = u32::from_le_bytes(bytes[n + 4..].try_into().unwrap());
    if checksum != crc(chain, &bytes[..n + 4]) {
        return Err(invalid());
    }
    let mut body = Cursor::new(&bytes[4..n + 4]);
    if body.u32()? as usize != index {
        return Err(invalid());
    }
    let terminal = body.bool()?;
    let payload = &body.bytes[body.at..];
    let entry = if terminal {
        Entry::Terminal(summary_in(payload)?)
    } else {
        Entry::Record(record_in(payload)?)
    };
    Ok((n + 8, checksum, entry))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parser_reads_bounded_entries_and_keeps_only_selected_records() {
        struct BoundedRead {
            inner: io::Cursor<Vec<u8>>,
            largest: usize,
        }
        impl Read for BoundedRead {
            fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
                assert!(bytes.len() <= MAX_ENTRY + 4, "whole-file read requested");
                self.largest = self.largest.max(bytes.len());
                self.inner.read(bytes)
            }
        }
        let (mut bytes, mut chain) = header(
            RxSessionV2ArchiveSource {
                origin: RxSessionV2ArchiveOrigin::SyntheticCFixture,
                adapter: 1,
                channel: 0,
            },
            MAGIC,
        );
        for i in 0..MAX_RECORDS {
            let record = RxSessionV2Record::Read {
                at: HostReceiptTimeUs::new(i as u64),
                bytes: vec![7; 256],
            };
            append(
                &mut bytes,
                i as u32,
                false,
                &record_out(&record).unwrap(),
                &mut chain,
            )
            .unwrap();
        }
        let length = bytes.len();
        let mut reader = BoundedRead {
            inner: io::Cursor::new(bytes),
            largest: 0,
        };
        let page = scan_reader(&mut reader, length, || Ok(false), MAX_RECORDS - 2, 1).unwrap();
        assert_eq!(page.verified_records, MAX_RECORDS);
        assert_eq!(page.records.len(), 1);
        assert!(page.records.capacity() <= 4);
        assert_eq!(page.next_record, Some(MAX_RECORDS - 1));
        assert_eq!(reader.inner.position(), length as u64);
        assert!(reader.largest < 512);
    }
}
