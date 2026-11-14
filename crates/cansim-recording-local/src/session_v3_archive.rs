//! Private bounded post-close wire3 receipt archive. No live I/O or authority.
use cansim_physical::gateway_capabilities_v3::GatewayCapabilitiesV3;
use cansim_physical::gateway_capture_admission_v3::{
    CaptureAdmissionFaultV3 as Fault, CaptureAdmissionKindV3 as Kind, CaptureAdmissionRecordV3,
};
use cansim_physical::gateway_evidence_payload_v3::EvidencePayloadV3;
use cansim_physical::gateway_packet_v3::{GatewayPacketV3, GatewayPacketV3Codec};
use cansim_physical::gateway_session_payload_v3::SessionPayloadV3;
use cansim_physical::session_v3_recording::*;
use cansim_physical::{
    GatewayPacketDecodeError as DecodeError, GatewayProtocolVersion, HostReceiptTimeUs,
};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    path::Path,
};
const MAGIC: &[u8; 8] = b"CSRXV301";
const MAX_RECORDS: usize = 8192;
const MAX_ENTRY: usize = 1024;
const MAX_FILE: usize = 4 * 1024 * 1024;
fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid or unsupported RX-v3 archive",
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
    fn packet(&mut self) -> io::Result<GatewayPacketV3> {
        GatewayPacketV3Codec::decode_framed(self.blob()?).map_err(|_| invalid())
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
pub(crate) fn record_out(record: &RxSessionV3Record) -> io::Result<Vec<u8>> {
    let mut b = Vec::new();
    match record {
        RxSessionV3Record::Write {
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
                RxSessionV3WriteOutcome::Pending => b.push(0),
                RxSessionV3WriteOutcome::LocallyAccepted => b.push(1),
                RxSessionV3WriteOutcome::Uncertain(s) => {
                    b.push(2);
                    text_out(&mut b, s)?;
                }
            }
        }
        RxSessionV3Record::ReadError { at, detail } => {
            b.push(5);
            u64_out(&mut b, at.value());
            text_out(&mut b, detail)?;
        }
        RxSessionV3Record::Read { at, bytes } => {
            b.push(1);
            u64_out(&mut b, at.value());
            bytes_out(&mut b, bytes)?;
        }
        RxSessionV3Record::Unadmitted { at, packet } => {
            b.push(2);
            u64_out(&mut b, at.value());
            bytes_out(&mut b, &GatewayPacketV3Codec::encode(packet))?;
        }
        RxSessionV3Record::Framing {
            at,
            error,
            bootstrap,
        } => {
            b.push(3);
            u64_out(&mut b, at.value());
            b.push(u8::from(*bootstrap));
            error_out(&mut b, *error);
        }
        RxSessionV3Record::Admission(r) => {
            b.push(4);
            u64_out(&mut b, r.received_at.value());
            bytes_out(&mut b, &GatewayPacketV3Codec::encode(&r.packet))?;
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
pub(crate) fn record_in(bytes: &[u8]) -> io::Result<RxSessionV3Record> {
    let mut c = Cursor::new(bytes);
    let tag = c.byte()?;
    let at = c.time()?;
    let record = match tag {
        0 => {
            let finished_at = if c.bool()? { Some(c.time()?) } else { None };
            let bytes = c.blob()?.to_vec();
            let outcome = match c.byte()? {
                0 => RxSessionV3WriteOutcome::Pending,
                1 => RxSessionV3WriteOutcome::LocallyAccepted,
                2 => RxSessionV3WriteOutcome::Uncertain(c.text()?),
                _ => return Err(invalid()),
            };
            RxSessionV3Record::Write {
                at,
                finished_at,
                bytes,
                outcome,
            }
        }
        5 => RxSessionV3Record::ReadError {
            at,
            detail: c.text()?,
        },
        1 => RxSessionV3Record::Read {
            at,
            bytes: c.blob()?.to_vec(),
        },
        2 => RxSessionV3Record::Unadmitted {
            at,
            packet: c.packet()?,
        },
        3 => {
            let bootstrap = c.bool()?;
            RxSessionV3Record::Framing {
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
                    let SessionPayloadV3::Ready(value) =
                        SessionPayloadV3::decode(&packet).map_err(|_| invalid())?
                    else {
                        return Err(invalid());
                    };
                    Kind::Ready { value, duplicate }
                }
                2 => Kind::Control(SessionPayloadV3::decode(&packet).map_err(|_| invalid())?),
                3 => Kind::Evidence {
                    value: EvidencePayloadV3::decode(&packet).map_err(|_| invalid())?,
                    concern: fault_in(&mut c)?,
                },
                5 => {
                    let next_sequence = c.u64()?;
                    let clean = c.bool()?;
                    if !matches!(SessionPayloadV3::decode(&packet), Ok(SessionPayloadV3::Stopped{next_sequence:n,..}) if n==next_sequence)
                    {
                        return Err(invalid());
                    }
                    Kind::Stopped {
                        next_sequence,
                        clean,
                    }
                }
                6 => Kind::Fault(fault_in(&mut c)?.ok_or_else(invalid)?),
                _ => return Err(invalid()),
            };
            RxSessionV3Record::Admission(CaptureAdmissionRecordV3 {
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
fn summary_out(r: &RxSessionV3Receipt) -> io::Result<Vec<u8>> {
    if r.stop_confirmed != (r.state == RxSessionV3State::Stopped && r.first_fault.is_none())
        || (r.state == RxSessionV3State::Failed) != r.first_fault.is_some()
    {
        return Err(invalid());
    }
    let mut b = vec![
        match r.state {
            RxSessionV3State::Settling => 0,
            RxSessionV3State::Discovering => 1,
            RxSessionV3State::AwaitingReady => 2,
            RxSessionV3State::Capturing => 3,
            RxSessionV3State::Stopping => 4,
            RxSessionV3State::Stopped => 5,
            RxSessionV3State::Failed => 6,
        },
        u8::from(r.stop_confirmed),
    ];
    b.extend_from_slice(&r.selected_profile.encode().map_err(|_| invalid())?);
    u64_out(&mut b, r.frames);
    b.push(u8::from(r.first_fault.is_some()));
    if let Some(f) = &r.first_fault {
        text_out(&mut b, f)?;
    }
    Ok(b)
}
fn summary_in(bytes: &[u8], records: Vec<RxSessionV3Record>) -> io::Result<RxSessionV3Receipt> {
    let mut c = Cursor::new(bytes);
    let state = match c.byte()? {
        0 => RxSessionV3State::Settling,
        1 => RxSessionV3State::Discovering,
        2 => RxSessionV3State::AwaitingReady,
        3 => RxSessionV3State::Capturing,
        4 => RxSessionV3State::Stopping,
        5 => RxSessionV3State::Stopped,
        6 => RxSessionV3State::Failed,
        _ => return Err(invalid()),
    };
    let stop_confirmed = c.bool()?;
    let selected_profile = GatewayCapabilitiesV3::decode(c.take(9)?).map_err(|_| invalid())?;
    let frames = c.u64()?;
    let first_fault = if c.bool()? { Some(c.text()?) } else { None };
    c.done()?;
    let r = RxSessionV3Receipt {
        state,
        selected_profile,
        stop_confirmed,
        frames,
        records,
        first_fault,
    };
    if summary_out(&r)? != bytes {
        return Err(invalid());
    }
    Ok(r)
}
fn append(
    out: &mut Vec<u8>,
    index: u32,
    terminal: bool,
    body: &[u8],
    chain: &mut u32,
) -> io::Result<()> {
    if body.len() > MAX_ENTRY {
        return Err(invalid());
    }
    let mut entry = index.to_le_bytes().to_vec();
    entry.push(u8::from(terminal));
    entry.extend_from_slice(body);
    let n = entry.len() as u32;
    let mut checked = n.to_le_bytes().to_vec();
    checked.extend_from_slice(&entry);
    *chain = crc(*chain, &checked);
    out.extend_from_slice(&checked);
    out.extend_from_slice(&chain.to_le_bytes());
    if out.len() > MAX_FILE {
        return Err(invalid());
    }
    Ok(())
}
/// Post-close finite export, never a live recorder. Refuses existing paths.
/// Sync/read-back success does not establish universal crash durability.
pub fn save_rx_v3_archive(
    path: impl AsRef<Path>,
    source: RxSessionV3ArchiveSource,
    receipt: &RxSessionV3Receipt,
) -> io::Result<()> {
    if receipt.records.len() > MAX_RECORDS {
        return Err(invalid());
    }
    let mut bytes = MAGIC.to_vec();
    bytes.push(match source.origin {
        RxSessionV3ArchiveOrigin::SyntheticCFixture => 0,
        RxSessionV3ArchiveOrigin::LiveEsp32Gateway => 1,
    });
    bytes.extend_from_slice(&source.adapter.to_le_bytes());
    bytes.push(source.channel);
    let mut chain = crc(0, &bytes);
    bytes.extend_from_slice(&chain.to_le_bytes());
    for (i, r) in receipt.records.iter().enumerate() {
        append(&mut bytes, i as u32, false, &record_out(r)?, &mut chain)?;
    }
    append(
        &mut bytes,
        receipt.records.len() as u32,
        true,
        &summary_out(receipt)?,
        &mut chain,
    )?;
    // Validate the complete value before touching the destination. Neither a
    // malformed caller value nor a legacy file can become a successful receipt.
    if decode(&bytes)?.receipt != *receipt {
        return Err(invalid());
    }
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
    file.sync_all()?;
    let mut verify = Vec::new();
    File::open(path)?
        .take((MAX_FILE + 1) as u64)
        .read_to_end(&mut verify)?;
    if verify != bytes {
        return Err(invalid());
    }
    Ok(())
}
fn decode(bytes: &[u8]) -> io::Result<RxSessionV3Archive> {
    if bytes.len() > MAX_FILE {
        return Err(invalid());
    }
    let mut c = Cursor::new(bytes);
    if c.take(8)? != MAGIC {
        return Err(invalid());
    }
    let origin = match c.byte()? {
        0 => RxSessionV3ArchiveOrigin::SyntheticCFixture,
        1 => RxSessionV3ArchiveOrigin::LiveEsp32Gateway,
        _ => return Err(invalid()),
    };
    let source = RxSessionV3ArchiveSource {
        origin,
        adapter: c.u32()?,
        channel: c.byte()?,
    };
    let mut chain = crc(0, &bytes[..c.at]);
    if chain != c.u32()? {
        return Err(invalid());
    }
    let mut records = vec![];
    loop {
        let start = c.at;
        let n = c.u32()? as usize;
        if !(5..=MAX_ENTRY + 5).contains(&n) {
            return Err(invalid());
        }
        let mut entry = Cursor::new(c.take(n)?);
        let next = crc(chain, &bytes[start..c.at]);
        if next != c.u32()? {
            return Err(invalid());
        }
        chain = next;
        if entry.u32()? as usize != records.len() {
            return Err(invalid());
        }
        let terminal = entry.bool()?;
        let body = entry.take(n - 5)?;
        if terminal {
            let receipt = summary_in(body, records)?;
            c.done()?;
            return Ok(RxSessionV3Archive { source, receipt });
        }
        if records.len() == MAX_RECORDS {
            return Err(invalid());
        }
        records.push(record_in(body)?);
    }
}
/// Strict whole-artifact inspection. Incomplete/damaged files are errors;
/// prefix salvage, pages and growing storage are separate pending capabilities.
pub fn read_rx_v3_archive(path: impl AsRef<Path>) -> io::Result<RxSessionV3Archive> {
    let mut bytes = vec![];
    File::open(path)?
        .take((MAX_FILE + 1) as u64)
        .read_to_end(&mut bytes)?;
    decode(&bytes)
}
