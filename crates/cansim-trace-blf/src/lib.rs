//! One-container bounded BLF profile. Damage is refused, never scanned past.
use cansim_application::{
    BinaryCanTraceCodec, MAX_TRACE_FRAMES, MAX_TRACE_SOURCE_BYTES, ParsedCanTrace, TraceDirection,
    TraceLoss, TraceRecord, TraceSource,
};
use cansim_core::{
    CanFdFlags, CanFrame, CanFrameForm, CanIdentifier, ClassicDlc, ErrorStateIndicator,
};
pub struct BlfCodec;
const LIMIT: usize = 8192;
fn slice(b: &[u8], at: usize, n: usize) -> Result<&[u8], String> {
    b.get(at..at.checked_add(n).ok_or("offset overflow")?)
        .ok_or("truncated BLF".into())
}
fn u16_at(b: &[u8], at: usize) -> Result<u16, String> {
    Ok(u16::from_le_bytes(slice(b, at, 2)?.try_into().unwrap()))
}
fn u32_at(b: &[u8], at: usize) -> Result<u32, String> {
    Ok(u32::from_le_bytes(slice(b, at, 4)?.try_into().unwrap()))
}
fn u64_at(b: &[u8], at: usize) -> Result<u64, String> {
    Ok(u64::from_le_bytes(slice(b, at, 8)?.try_into().unwrap()))
}
fn zeros(b: &[u8]) -> Result<(), String> {
    if b.iter().any(|v| *v != 0) {
        Err("unsupported nonzero reserved/padding bytes".into())
    } else {
        Ok(())
    }
}
fn p16(b: &mut [u8], at: usize, n: u16) {
    b[at..at + 2].copy_from_slice(&n.to_le_bytes());
}
fn p32(b: &mut [u8], at: usize, n: u32) {
    b[at..at + 4].copy_from_slice(&n.to_le_bytes());
}
fn p64(b: &mut [u8], at: usize, n: u64) {
    b[at..at + 8].copy_from_slice(&n.to_le_bytes());
}
impl BinaryCanTraceCodec for BlfCodec {
    fn profile(&self) -> &'static str {
        "blf-one-container-can-v1"
    }
    fn read(&self, b: &[u8]) -> Result<ParsedCanTrace, String> {
        if b.len() > MAX_TRACE_SOURCE_BYTES {
            return Err("BLF input exceeds32768 bytes".into());
        }
        if slice(b, 0, 4)? != b"LOGG" || u32_at(b, 4)? != 144 || slice(b, 12, 4)? != [2, 6, 8, 1] {
            return Err("unsupported BLF file header/version".into());
        }
        if u64_at(b, 16)? != b.len() as u64 || u32_at(b, 36)? != 0 {
            return Err("BLF size/read-count mismatch".into());
        }
        zeros(slice(b, 72, 72)?)?;
        if slice(b, 144, 4)? != b"LOBJ"
            || u16_at(b, 148)? != 16
            || u16_at(b, 150)? != 1
            || u32_at(b, 156)? != 10
        {
            return Err("expected one v1 log container".into());
        }
        let size = u32_at(b, 152)? as usize;
        if size < 32 {
            return Err("container too small".into());
        }
        let end = 144usize
            .checked_add(size)
            .ok_or("container offset overflow")?;
        if end.checked_add(size % 4) != Some(b.len()) {
            return Err("trailing data, multiple containers or truncated container".into());
        }
        zeros(slice(b, end, size % 4)?)?;
        zeros(slice(b, 162, 6)?)?;
        zeros(slice(b, 172, 4)?)?;
        let expected = u32_at(b, 168)? as usize;
        if expected > LIMIT {
            return Err("declared decompressed size exceeds8192 bytes".into());
        }
        let payload = slice(b, 176, size - 32)?;
        let data = match u16_at(b, 160)? {
            0 => payload.to_vec(),
            2 => {
                let mut decoder = flate2::Decompress::new(true);
                // A fixed output slice bounds allocation and requires an actual end/checksum,
                // not merely EOF after some plausible decoded objects.
                let mut out = vec![0; LIMIT + 1];
                let status = decoder
                    .decompress(payload, &mut out, flate2::FlushDecompress::Finish)
                    .map_err(|e| format!("invalid compressed BLF: {e}"))?;
                if status != flate2::Status::StreamEnd
                    || decoder.total_out() > LIMIT as u64
                    || decoder.total_in() != payload.len() as u64
                {
                    return Err("incomplete, oversized or trailing compressed BLF data".into());
                }
                out.truncate(decoder.total_out() as usize);
                out
            }
            _ => return Err("unsupported compression method".into()),
        };
        if data.len() != expected || u64_at(b, 24)? != 176 + data.len() as u64 {
            return Err("declared/uncompressed size mismatch".into());
        }
        let mut losses = vec![
            TraceLoss {
                source: TraceSource::BinaryHeader { byte_offset: 8 },
                description: format!("Producer identity replaced: {:?}", slice(b, 8, 4)?),
            },
            TraceLoss {
                source: TraceSource::BinaryHeader { byte_offset: 40 },
                description: format!(
                    "Original start/stop SYSTEMTIME omitted (no wall-clock inference): {:?}",
                    slice(b, 40, 32)?
                ),
            },
        ];
        let mut records: Vec<TraceRecord> = Vec::new();
        let mut at = 0;
        while at < data.len() {
            if records.len() == MAX_TRACE_FRAMES {
                return Err("BLF exceeds64 frames".into());
            }
            if slice(&data, at, 4)? != b"LOBJ"
                || u16_at(&data, at + 4)? != 32
                || u16_at(&data, at + 6)? != 1
                || u32_at(&data, at + 20)? != 0
            {
                return Err("unsupported object header or reserved fields".into());
            }
            let kind = u32_at(&data, at + 12)?;
            let expected_size = match kind {
                1 => 48,
                100 => 116,
                _ => return Err(format!("unsupported BLF object type {kind}")),
            };
            if u32_at(&data, at + 8)? != expected_size {
                return Err("unsupported object length".into());
            }
            let object = slice(&data, at, expected_size as usize)?;
            let timestamp = u64_at(object, 24)?;
            let at_ns = match u32_at(object, 16)? {
                1 => timestamp.checked_mul(10_000).ok_or("timestamp overflow")?,
                2 => timestamp,
                _ => return Err("unsupported timestamp flags".into()),
            };
            if records.last().is_some_and(|r| r.at_ns > at_ns) {
                return Err("timestamp moved backwards".into());
            }
            let source = TraceSource::ContainerObject {
                container_file_offset: 144,
                uncompressed_offset: at,
                object_index: records.len() + 1,
            };
            let body = &object[32..];
            let channel = u16_at(body, 0)?;
            if channel == 0 {
                return Err("channel must be positive".into());
            }
            let flags = body[2];
            let dlc = body[3];
            let raw = u32_at(body, 4)?;
            if raw & 0x60000000 != 0 {
                return Err("invalid identifier flag bits".into());
            }
            let id = if raw & 0x80000000 != 0 {
                CanIdentifier::extended(raw & 0x1fffffff)
            } else {
                CanIdentifier::standard(raw)
            }
            .map_err(|e| e.to_string())?;
            let frame = if kind == 1 {
                if flags & !0x81 != 0 {
                    return Err("unsupported Classic flags".into());
                }
                let len = ClassicDlc::new(dlc).map_err(|e| e.to_string())?;
                if flags & 0x80 != 0 {
                    zeros(&body[8..])?;
                    CanFrame::classic_remote(id, len)
                } else {
                    zeros(&body[8 + usize::from(dlc)..])?;
                    CanFrame::classic_data(id, &body[8..8 + usize::from(dlc)])
                        .map_err(|e| e.to_string())?
                }
            } else {
                if flags & !1 != 0 || body[13] & !7 != 0 || body[13] & 1 == 0 {
                    return Err("unsupported FD flags or remote form".into());
                }
                let len = usize::from(body[14]);
                if len > 64 {
                    return Err("invalid FD valid-byte count".into());
                }
                zeros(&body[15..20])?;
                zeros(&body[20 + len..])?;
                let frame = CanFrame::fd_data(
                    id,
                    &body[20..20 + len],
                    CanFdFlags::new(
                        body[13] & 2 != 0,
                        if body[13] & 4 != 0 {
                            ErrorStateIndicator::ErrorPassive
                        } else {
                            ErrorStateIndicator::ErrorActive
                        },
                    ),
                )
                .map_err(|e| e.to_string())?;
                if frame.data_length_code() != dlc {
                    return Err("FD length/DLC mismatch".into());
                }
                if u32_at(body, 8)? != 0 || body[12] != 0 {
                    losses.push(TraceLoss {
                        source: source.clone(),
                        description: format!(
                            "FD frame length/bit count omitted: {}/{}",
                            u32_at(body, 8)?,
                            body[12]
                        ),
                    });
                }
                frame
            };
            records.push(TraceRecord {
                source,
                at_ns,
                channel,
                direction: if flags & 1 != 0 {
                    TraceDirection::Tx
                } else {
                    TraceDirection::Rx
                },
                frame,
            });
            at += expected_size as usize;
        }
        if u32_at(b, 32)? as usize != records.len() {
            return Err("BLF object count mismatch".into());
        }
        Ok(ParsedCanTrace { records, losses })
    }
    fn write_frames(&self, records: &[TraceRecord]) -> Result<Vec<u8>, String> {
        if records.len() > MAX_TRACE_FRAMES {
            return Err("BLF exceeds64 frames".into());
        }
        let mut data = Vec::new();
        let mut last = 0;
        for r in records {
            if r.channel == 0 || r.at_ns < last {
                return Err("invalid channel/time order".into());
            }
            last = r.at_ns;
            let fd = r.frame.fd_flags();
            let size = if fd.is_some() { 116 } else { 48 };
            let mut o = vec![0; size];
            o[..4].copy_from_slice(b"LOBJ");
            p16(&mut o, 4, 32);
            p16(&mut o, 6, 1);
            p32(&mut o, 8, size as u32);
            p32(&mut o, 12, if fd.is_some() { 100 } else { 1 });
            p32(&mut o, 16, 2);
            p64(&mut o, 24, r.at_ns);
            p16(&mut o, 32, r.channel);
            o[34] = u8::from(r.direction == TraceDirection::Tx);
            o[35] = r.frame.data_length_code();
            p32(
                &mut o,
                36,
                r.frame.identifier().raw()
                    | if r.frame.identifier().is_extended() {
                        0x80000000
                    } else {
                        0
                    },
            );
            let payload = r.frame.payload().unwrap_or_default();
            if let Some(flags) = fd {
                o[45] = 1
                    | if flags.bit_rate_switch() { 2 } else { 0 }
                    | if flags.error_state_indicator() == ErrorStateIndicator::ErrorPassive {
                        4
                    } else {
                        0
                    };
                o[46] = payload.len() as u8;
                o[52..52 + payload.len()].copy_from_slice(payload);
            } else if r.frame.form() == CanFrameForm::ClassicRemote {
                o[34] |= 0x80;
            } else {
                o[40..40 + payload.len()].copy_from_slice(payload);
            }
            data.extend_from_slice(&o);
        }
        let mut out = vec![0; 176];
        out[..4].copy_from_slice(b"LOGG");
        p32(&mut out, 4, 144);
        out[12..16].copy_from_slice(&[2, 6, 8, 1]);
        p64(&mut out, 16, 176 + data.len() as u64);
        p64(&mut out, 24, 176 + data.len() as u64);
        p32(&mut out, 32, records.len() as u32);
        // Origin is unspecified and timing zeroes are placeholders, never invented measurements.
        out[144..148].copy_from_slice(b"LOBJ");
        p16(&mut out, 148, 16);
        p16(&mut out, 150, 1);
        p32(&mut out, 152, 32 + data.len() as u32);
        p32(&mut out, 156, 10);
        p32(&mut out, 168, data.len() as u32);
        out.extend_from_slice(&data);
        Ok(out)
    }
}
