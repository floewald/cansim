//! Private finite RX archive/stream codec; never opens a source or restores authority.
//! See docs/plans/session-v2-rx-recording.md. V1 storage stays independent.
use cansim_physical::gateway_capture_admission_v2::{
    CaptureAdmissionFaultV2 as Fault, CaptureAdmissionKindV2 as Kind, CaptureAdmissionRecordV2,
};
use cansim_physical::gateway_evidence_payload_v2::EvidencePayloadV2;
use cansim_physical::gateway_packet_v2::{GatewayPacketV2, GatewayPacketV2Codec};
use cansim_physical::gateway_session_payload_v2::SessionPayloadV2;
use cansim_physical::gateway_tx_payload_v2::TxResultPayloadV2;
use cansim_physical::session_v2_recording::*;
use cansim_physical::{
    GatewayPacketDecodeError as DecodeError, GatewayProtocolVersion, HostReceiptTimeUs,
};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    path::Path,
};

const MAGIC: &[u8; 8] = b"CSRXV201";
const STREAM_MAGIC: &[u8; 8] = b"CSRXVS01";
#[path = "session_v2_stream.rs"]
mod stream;
pub use stream::RxSessionV2StreamWriter;
const HEADER: usize = 20;
const MAX_RECORDS: usize = 8192;
const MAX_ENTRY: usize = 4096;
const MAX_FILE: usize = 4 * 1024 * 1024;
fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid or unsupported RX-v2 archive",
    )
}
fn crc(previous: u32, bytes: &[u8]) -> u32 {
    let mut input = previous.to_le_bytes().to_vec();
    input.extend_from_slice(bytes);
    super::crc32c(&input)
}
fn u64_out(b: &mut Vec<u8>, n: u64) {
    b.extend_from_slice(&n.to_le_bytes());
}
fn bytes_out(b: &mut Vec<u8>, v: &[u8]) -> io::Result<()> {
    let n = u16::try_from(v.len()).map_err(|_| invalid())?;
    b.extend_from_slice(&n.to_le_bytes());
    b.extend_from_slice(v);
    Ok(())
}
fn text_out(b: &mut Vec<u8>, text: &str) -> io::Result<()> {
    if text.len() > 256 {
        return Err(invalid());
    }
    bytes_out(b, text.as_bytes())
}
struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }
    fn take(&mut self, n: usize) -> io::Result<&'a [u8]> {
        let end = self.at.checked_add(n).ok_or_else(invalid)?;
        let v = self.bytes.get(self.at..end).ok_or_else(invalid)?;
        self.at = end;
        Ok(v)
    }
    fn byte(&mut self) -> io::Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn bool(&mut self) -> io::Result<bool> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(invalid()),
        }
    }
    fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> io::Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn usize(&mut self) -> io::Result<usize> {
        usize::try_from(self.u64()?).map_err(|_| invalid())
    }
    fn blob(&mut self) -> io::Result<&'a [u8]> {
        let n = u16::from_le_bytes(self.take(2)?.try_into().unwrap());
        self.take(usize::from(n))
    }
    fn text(&mut self) -> io::Result<String> {
        let v = self.blob()?;
        if v.len() > 256 {
            return Err(invalid());
        }
        Ok(std::str::from_utf8(v).map_err(|_| invalid())?.to_owned())
    }
    fn time(&mut self) -> io::Result<HostReceiptTimeUs> {
        Ok(HostReceiptTimeUs::new(self.u64()?))
    }
    fn packet(&mut self) -> io::Result<GatewayPacketV2> {
        GatewayPacketV2Codec::decode_framed(self.blob()?).map_err(|_| invalid())
    }
    fn done(&self) -> io::Result<()> {
        if self.at == self.bytes.len() {
            Ok(())
        } else {
            Err(invalid())
        }
    }
}
fn fault_out(b: &mut Vec<u8>, fault: Option<Fault>) {
    let (tag, pair) = match fault {
        None => (0, None),
        Some(Fault::InvalidPayload) => (1, None),
        Some(Fault::EnvelopeFault) => (2, None),
        Some(Fault::MismatchedReady) => (3, None),
        Some(Fault::ForeignScope) => (4, None),
        Some(Fault::UnexpectedPacket) => (5, None),
        Some(Fault::StartRefused) => (6, None),
        Some(Fault::SequenceGap { expected, observed }) => (7, Some((expected, observed))),
        Some(Fault::SequenceOrder { expected, observed }) => (8, Some((expected, observed))),
        Some(Fault::CounterExhausted) => (9, None),
        Some(Fault::DeviceClock) => (10, None),
        Some(Fault::SourceLoss) => (11, None),
        Some(Fault::SourceFault) => (12, None),
        Some(Fault::ProfileChanged) => (13, None),
        Some(Fault::StopBoundary) => (14, None),
        Some(Fault::TxBoundary) => (15, None),
        Some(Fault::ControllerUnknown) => (16, None),
    };
    b.push(tag);
    if let Some((a, c)) = pair {
        u64_out(b, a);
        u64_out(b, c);
    }
}
fn fault_in(c: &mut Cursor<'_>) -> io::Result<Option<Fault>> {
    Ok(Some(match c.byte()? {
        0 => return Ok(None),
        1 => Fault::InvalidPayload,
        2 => Fault::EnvelopeFault,
        3 => Fault::MismatchedReady,
        4 => Fault::ForeignScope,
        5 => Fault::UnexpectedPacket,
        6 => Fault::StartRefused,
        7 => Fault::SequenceGap {
            expected: c.u64()?,
            observed: c.u64()?,
        },
        8 => Fault::SequenceOrder {
            expected: c.u64()?,
            observed: c.u64()?,
        },
        9 => Fault::CounterExhausted,
        10 => Fault::DeviceClock,
        11 => Fault::SourceLoss,
        12 => Fault::SourceFault,
        13 => Fault::ProfileChanged,
        14 => Fault::StopBoundary,
        15 => Fault::TxBoundary,
        16 => Fault::ControllerUnknown,
        _ => return Err(invalid()),
    }))
}
fn error_out(b: &mut Vec<u8>, error: DecodeError) {
    match error {
        DecodeError::EmptyPacket => b.push(0),
        DecodeError::MissingDelimiter => b.push(1),
        DecodeError::CobsMalformed => b.push(2),
        DecodeError::DecodedPacketTooLarge { actual, max } => {
            b.push(3);
            u64_out(b, actual as u64);
            u64_out(b, max as u64);
        }
        DecodeError::EncodedPacketTooLarge { max } => {
            b.push(4);
            u64_out(b, max as u64);
        }
        DecodeError::PacketTooShort { actual, min } => {
            b.push(5);
            u64_out(b, actual as u64);
            u64_out(b, min as u64);
        }
        DecodeError::CrcMismatch { expected, actual } => {
            b.push(6);
            b.extend_from_slice(&expected.to_le_bytes());
            b.extend_from_slice(&actual.to_le_bytes());
        }
        DecodeError::UnsupportedVersion { actual } => {
            b.extend_from_slice(&[7, actual.major(), actual.minor()])
        }
        DecodeError::UnknownPacketType { value } => b.extend_from_slice(&[8, value]),
        DecodeError::UnsupportedFlags { flags } => b.extend_from_slice(&[9, flags]),
        DecodeError::LengthMismatch { declared, actual } => {
            b.push(10);
            u64_out(b, declared as u64);
            u64_out(b, actual as u64);
        }
    }
}
fn error_in(c: &mut Cursor<'_>) -> io::Result<DecodeError> {
    Ok(match c.byte()? {
        0 => DecodeError::EmptyPacket,
        1 => DecodeError::MissingDelimiter,
        2 => DecodeError::CobsMalformed,
        3 => DecodeError::DecodedPacketTooLarge {
            actual: c.usize()?,
            max: c.usize()?,
        },
        4 => DecodeError::EncodedPacketTooLarge { max: c.usize()? },
        5 => DecodeError::PacketTooShort {
            actual: c.usize()?,
            min: c.usize()?,
        },
        6 => DecodeError::CrcMismatch {
            expected: c.u32()?,
            actual: c.u32()?,
        },
        7 => DecodeError::UnsupportedVersion {
            actual: GatewayProtocolVersion::new(c.byte()?, c.byte()?),
        },
        8 => DecodeError::UnknownPacketType { value: c.byte()? },
        9 => DecodeError::UnsupportedFlags { flags: c.byte()? },
        10 => DecodeError::LengthMismatch {
            declared: c.usize()?,
            actual: c.usize()?,
        },
        _ => return Err(invalid()),
    })
}
fn record_out(record: &RxSessionV2Record) -> io::Result<Vec<u8>> {
    let mut b = Vec::new();
    match record {
        RxSessionV2Record::Write {
            at,
            finished_at,
            bytes,
            outcome,
        } => {
            b.push(0);
            u64_out(&mut b, at.value());
            b.push(u8::from(finished_at.is_some()));
            if let Some(t) = finished_at {
                u64_out(&mut b, t.value());
            }
            bytes_out(&mut b, bytes)?;
            match outcome {
                RxSessionV2WriteOutcome::Pending => b.push(0),
                RxSessionV2WriteOutcome::LocallyAccepted => b.push(1),
                RxSessionV2WriteOutcome::Uncertain(s) => {
                    b.push(2);
                    text_out(&mut b, s)?;
                }
            }
        }
        RxSessionV2Record::Read { at, bytes } => {
            b.push(1);
            u64_out(&mut b, at.value());
            bytes_out(&mut b, bytes)?;
        }
        RxSessionV2Record::Unadmitted { at, packet } => {
            b.push(2);
            u64_out(&mut b, at.value());
            bytes_out(&mut b, &GatewayPacketV2Codec::encode(packet))?;
        }
        RxSessionV2Record::Framing {
            at,
            error,
            bootstrap,
        } => {
            b.push(3);
            u64_out(&mut b, at.value());
            b.push(u8::from(*bootstrap));
            error_out(&mut b, *error);
        }
        RxSessionV2Record::Admission(r) => {
            b.push(4);
            u64_out(&mut b, r.received_at.value());
            bytes_out(&mut b, &GatewayPacketV2Codec::encode(&r.packet))?;
            match &r.classification {
                Kind::Bootstrap { concern } => {
                    b.push(0);
                    fault_out(&mut b, *concern);
                }
                Kind::Ready { duplicate, .. } => b.extend_from_slice(&[1, u8::from(*duplicate)]),
                Kind::Control(_) => b.push(2),
                Kind::Evidence { concern, .. } => {
                    b.push(3);
                    fault_out(&mut b, *concern);
                }
                Kind::TxEvidence { concern, .. } => {
                    b.push(4);
                    fault_out(&mut b, *concern);
                }
                Kind::Stopped {
                    next_sequence,
                    clean,
                } => {
                    b.push(5);
                    u64_out(&mut b, *next_sequence);
                    b.push(u8::from(*clean));
                }
                Kind::Fault(f) => {
                    b.push(6);
                    fault_out(&mut b, Some(*f));
                }
            }
        }
    }
    // Derived payload fields must match the preserved packet. Reuse the real
    // codecs rather than maintaining a second CAN/session body grammar here.
    if b.len() > MAX_ENTRY || record_in(&b)? != *record {
        return Err(invalid());
    }
    Ok(b)
}
fn record_in(bytes: &[u8]) -> io::Result<RxSessionV2Record> {
    let mut c = Cursor::new(bytes);
    let tag = c.byte()?;
    let at = c.time()?;
    let record = match tag {
        0 => {
            let finished_at = if c.bool()? { Some(c.time()?) } else { None };
            let bytes = c.blob()?.to_vec();
            let outcome = match c.byte()? {
                0 => RxSessionV2WriteOutcome::Pending,
                1 => RxSessionV2WriteOutcome::LocallyAccepted,
                2 => RxSessionV2WriteOutcome::Uncertain(c.text()?),
                _ => return Err(invalid()),
            };
            RxSessionV2Record::Write {
                at,
                finished_at,
                bytes,
                outcome,
            }
        }
        1 => RxSessionV2Record::Read {
            at,
            bytes: c.blob()?.to_vec(),
        },
        2 => RxSessionV2Record::Unadmitted {
            at,
            packet: c.packet()?,
        },
        3 => {
            let bootstrap = c.bool()?;
            RxSessionV2Record::Framing {
                at,
                error: error_in(&mut c)?,
                bootstrap,
            }
        }
        4 => {
            let packet = c.packet()?;
            let classification = match c.byte()? {
                // Malformed payloads can be retained as Bootstrap/Fault. Do not
                // require payload decoding just to restore a historical refusal.
                0 => Kind::Bootstrap {
                    concern: fault_in(&mut c)?,
                },
                1 => {
                    let duplicate = c.bool()?;
                    let SessionPayloadV2::Ready(value) =
                        SessionPayloadV2::decode(&packet).map_err(|_| invalid())?
                    else {
                        return Err(invalid());
                    };
                    Kind::Ready { value, duplicate }
                }
                2 => Kind::Control(SessionPayloadV2::decode(&packet).map_err(|_| invalid())?),
                3 => Kind::Evidence {
                    value: EvidencePayloadV2::decode(&packet).map_err(|_| invalid())?,
                    concern: fault_in(&mut c)?,
                },
                4 => Kind::TxEvidence {
                    value: TxResultPayloadV2::decode(&packet).map_err(|_| invalid())?,
                    concern: fault_in(&mut c)?,
                },
                5 => Kind::Stopped {
                    next_sequence: c.u64()?,
                    clean: c.bool()?,
                },
                6 => Kind::Fault(fault_in(&mut c)?.ok_or_else(invalid)?),
                _ => return Err(invalid()),
            };
            RxSessionV2Record::Admission(CaptureAdmissionRecordV2 {
                packet,
                received_at: at,
                classification,
            })
        }
        _ => return Err(invalid()),
    };
    c.done()?;
    Ok(record)
}
fn summary_out(s: &RxSessionV2Summary) -> io::Result<Vec<u8>> {
    let mut b = vec![
        match s.state {
            RxSessionV2State::Discovering => 0,
            RxSessionV2State::AwaitingReady => 1,
            RxSessionV2State::Capturing => 2,
            RxSessionV2State::Stopping => 3,
            RxSessionV2State::Stopped => 4,
            RxSessionV2State::Failed => 5,
        },
        u8::from(s.stop_confirmed),
    ];
    u64_out(&mut b, s.frames);
    b.push(u8::from(s.first_fault.is_some()));
    if let Some(s) = &s.first_fault {
        text_out(&mut b, s)?;
    }
    u64_out(&mut b, s.omitted_records as u64);
    u64_out(&mut b, s.omitted_bytes as u64);
    Ok(b)
}
fn summary_in(bytes: &[u8]) -> io::Result<RxSessionV2Summary> {
    let mut c = Cursor::new(bytes);
    let state = match c.byte()? {
        0 => RxSessionV2State::Discovering,
        1 => RxSessionV2State::AwaitingReady,
        2 => RxSessionV2State::Capturing,
        3 => RxSessionV2State::Stopping,
        4 => RxSessionV2State::Stopped,
        5 => RxSessionV2State::Failed,
        _ => return Err(invalid()),
    };
    let s = RxSessionV2Summary {
        state,
        stop_confirmed: c.bool()?,
        frames: c.u64()?,
        first_fault: if c.bool()? { Some(c.text()?) } else { None },
        omitted_records: c.usize()?,
        omitted_bytes: c.usize()?,
    };
    c.done()?;
    Ok(s)
}
fn append(
    b: &mut Vec<u8>,
    index: u32,
    terminal: bool,
    payload: &[u8],
    previous: &mut u32,
) -> io::Result<()> {
    let start = b.len();
    let n = 5 + payload.len();
    if n > MAX_ENTRY {
        return Err(invalid());
    }
    b.extend_from_slice(&(n as u32).to_le_bytes());
    b.extend_from_slice(&index.to_le_bytes());
    b.push(u8::from(terminal));
    b.extend_from_slice(payload);
    *previous = crc(*previous, &b[start..]);
    b.extend_from_slice(&previous.to_le_bytes());
    if b.len() > MAX_FILE {
        return Err(invalid());
    }
    Ok(())
}
fn header(source: RxSessionV2ArchiveSource, magic: &[u8; 8]) -> (Vec<u8>, u32) {
    let mut bytes = magic.to_vec();
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.push(match source.origin {
        RxSessionV2ArchiveOrigin::SyntheticCFixture => 0,
        RxSessionV2ArchiveOrigin::LiveEsp32Gateway => 1,
    });
    bytes.extend_from_slice(&source.adapter.to_le_bytes());
    bytes.push(source.channel);
    let chain = crc(0, &bytes);
    bytes.extend_from_slice(&chain.to_le_bytes());
    (bytes, chain)
}
/// Saves a closed finite owner receipt to a new private file. Success means
/// read-back and file sync succeeded, not live or universal crash durability.
pub fn save_rx_v2_archive(
    path: impl AsRef<Path>,
    source: RxSessionV2ArchiveSource,
    receipt: &RxSessionV2Receipt,
) -> io::Result<()> {
    if receipt.records.len() > MAX_RECORDS {
        return Err(invalid());
    }
    let (mut bytes, mut chain) = header(source, MAGIC);
    for (i, r) in receipt.records.iter().enumerate() {
        append(&mut bytes, i as u32, false, &record_out(r)?, &mut chain)?;
    }
    append(
        &mut bytes,
        receipt.records.len() as u32,
        true,
        &summary_out(&receipt.summary())?,
        &mut chain,
    )?;
    // Complete validation precedes create-new; an invalid receipt cannot leave
    // a misleading empty file or overwrite an existing recording.
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path.as_ref())?;
    file.write_all(&bytes)?;
    file.flush()?;
    let mut verify = Vec::new();
    File::open(path.as_ref())?
        .take((MAX_FILE + 1) as u64)
        .read_to_end(&mut verify)?;
    if verify != bytes {
        return Err(invalid());
    }
    file.sync_all()
}
/// Immutable, bounded prefix recovery. No serial owner, state reducer or live
/// authority is constructed from recorded Ready/Stopped values.
pub fn read_rx_v2_archive(path: impl AsRef<Path>) -> io::Result<RxSessionV2Archive> {
    let path = path.as_ref();
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take((MAX_FILE + 1) as u64).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_FILE
        || bytes.len() < HEADER
        || (&bytes[..8] != MAGIC && &bytes[..8] != STREAM_MAGIC)
    {
        return Err(invalid());
    }
    let pending = if &bytes[..8] == STREAM_MAGIC {
        match std::fs::symlink_metadata(stream::pending_path(path)) {
            Ok(_) => true,
            Err(e) if e.kind() == io::ErrorKind::NotFound => false,
            Err(e) => return Err(e),
        }
    } else {
        false
    };
    let mut c = Cursor::new(&bytes[8..HEADER]);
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
    if chain != crc(0, &bytes[..HEADER - 4]) {
        return Err(invalid());
    }
    let mut h = RxSessionV2Archive {
        source,
        records: Vec::new(),
        summary: None,
        recovery: RxSessionV2ArchiveRecovery::Incomplete,
    };
    let mut at = HEADER;
    while at < bytes.len() {
        let attempt = (|| -> io::Result<(usize, u32, bool, Vec<u8>)> {
            let mut c = Cursor::new(&bytes[at..]);
            let n = c.u32()? as usize;
            if !(5..=MAX_ENTRY).contains(&n) {
                return Err(invalid());
            }
            let body = c.take(n)?;
            let checksum = c.u32()?;
            if checksum != crc(chain, &bytes[at..at + 4 + n]) {
                return Err(invalid());
            }
            let mut body = Cursor::new(body);
            if body.u32()? as usize != h.records.len() {
                return Err(invalid());
            }
            let terminal = body.bool()?;
            Ok((
                at + 4 + n + 4,
                checksum,
                terminal,
                body.bytes[body.at..].to_vec(),
            ))
        })();
        let Ok((end, checksum, terminal, payload)) = attempt else {
            h.recovery = RxSessionV2ArchiveRecovery::Damaged;
            break;
        };
        if terminal {
            if end == bytes.len()
                && let Ok(summary) = summary_in(&payload)
            {
                if pending {
                    return Ok(h);
                }
                h.summary = Some(summary);
                h.recovery = RxSessionV2ArchiveRecovery::Finalized;
                return Ok(h);
            }
            h.recovery = RxSessionV2ArchiveRecovery::Damaged;
            break;
        }
        if h.records.len() == MAX_RECORDS {
            h.recovery = RxSessionV2ArchiveRecovery::Damaged;
            break;
        }
        let Ok(record) = record_in(&payload) else {
            h.recovery = RxSessionV2ArchiveRecovery::Damaged;
            break;
        };
        h.records.push(record);
        chain = checksum;
        at = end;
    }
    Ok(h)
}
