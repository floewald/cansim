//! Strict, bounded ASC frames-only profile. Unsupported events fail the whole import.
use cansim_application::TraceSource;
use cansim_application::{
    CanTraceCodec, MAX_TRACE_FRAMES, MAX_TRACE_SOURCE_BYTES, ParsedCanTrace, TraceDirection,
    TraceLoss, TraceRecord,
};
use cansim_core::{
    CanFdFlags, CanFrame, CanFrameForm, CanIdentifier, CanIdentifierFormat, ClassicDlc,
    ErrorStateIndicator,
};
use std::fmt::Write;

pub struct AscCodec;
impl CanTraceCodec for AscCodec {
    fn profile(&self) -> &'static str {
        "asc-hex-absolute-can-v1"
    }
    fn read(&self, source: &str) -> Result<ParsedCanTrace, String> {
        if source.len() > MAX_TRACE_SOURCE_BYTES
            || !source.is_ascii()
            || source
                .bytes()
                .any(|b| (b < 32 && !b"\n\r\t".contains(&b)) || b == 127)
        {
            return Err("ASC requires bounded ASCII text".into());
        }
        let mut records: Vec<TraceRecord> = Vec::new();
        let mut losses = Vec::new();
        let mut state = 0;
        for (index, line) in source.lines().enumerate() {
            let n = index + 1;
            if n > 256 || line.len() > 1024 {
                return Err(format!("line {n}: ASC line limit exceeded"));
            }
            let text = line.trim();
            if text.is_empty() {
                continue;
            }
            let loss = |description: String| TraceLoss {
                source: TraceSource::Line(n),
                description,
            };
            if text.starts_with("//") {
                losses.push(loss(format!("Comment omitted: {text}")));
                continue;
            }
            let header_ok = match state {
                0 => text.strip_prefix("date ").is_some_and(|v| !v.is_empty()),
                1 => text
                    .split_whitespace()
                    .eq(["base", "hex", "timestamps", "absolute"]),
                2 => text == "internal events logged" || text == "no internal events logged",
                3 => text
                    .strip_prefix("Begin Triggerblock ")
                    .is_some_and(|v| !v.is_empty()),
                4 => text
                    .split_whitespace()
                    .eq(["0.000000", "Start", "of", "measurement"]),
                _ => false,
            };
            if state < 5 {
                if !header_ok {
                    return Err(format!(
                        "line {n}: unsupported or missing ASC header/block marker"
                    ));
                }
                if state == 0 || state == 3 {
                    losses.push(loss(format!(
                        "Original origin label replaced by nominal epoch: {text}"
                    )));
                }
                if state == 2 {
                    losses.push(loss(format!(
                        "Internal-event declaration normalized; completeness unknown: {text}"
                    )));
                }
                state += 1;
                continue;
            }
            if state == 6 {
                return Err(format!("line {n}: content after End TriggerBlock"));
            }
            if text == "End TriggerBlock" {
                state = 6;
                continue;
            }
            if records.len() == MAX_TRACE_FRAMES {
                return Err(format!("line {n}: trace exceeds 64 frames"));
            }
            let record =
                parse_record(text, n, &mut losses).map_err(|e| format!("line {n}: {e}"))?;
            if records.last().is_some_and(|last| last.at_ns > record.at_ns) {
                return Err(format!("line {n}: timestamp moved backwards"));
            }
            records.push(record);
        }
        if state != 6 {
            return Err("truncated ASC: missing block/footer".into());
        }
        Ok(ParsedCanTrace { records, losses })
    }
    fn write_frames(&self, records: &[TraceRecord]) -> Result<String, String> {
        if records.len() > MAX_TRACE_FRAMES {
            return Err("trace exceeds 64 frames".into());
        }
        // Epoch is a nominal container origin, not a recovered acquisition time.
        let mut out = String::from(
            "date Thu Jan 01 00:00:00.000 1970\nbase hex timestamps absolute\nno internal events logged\n// Cansim frames-only export: nominal epoch; FD duration/CRC/timing zeroes are placeholders\nBegin Triggerblock Thu Jan 01 00:00:00.000 1970\n0.000000 Start of measurement\n",
        );
        let mut last = 0;
        for r in records {
            if r.at_ns < last || r.at_ns % 1000 != 0 || r.channel == 0 {
                return Err("unrepresentable ASC timestamp/channel".into());
            }
            last = r.at_ns;
            let id = format!(
                "{:X}{}",
                r.frame.identifier().raw(),
                if r.frame.identifier().format() == CanIdentifierFormat::Extended {
                    "x"
                } else {
                    ""
                }
            );
            let dir = if r.direction == TraceDirection::Rx {
                "Rx"
            } else {
                "Tx"
            };
            write!(
                out,
                "{}.{:06} ",
                r.at_ns / 1_000_000_000,
                (r.at_ns % 1_000_000_000) / 1000
            )
            .unwrap();
            if let Some(flags) = r.frame.fd_flags() {
                let brs = u8::from(flags.bit_rate_switch());
                let esi =
                    u8::from(flags.error_state_indicator() == ErrorStateIndicator::ErrorPassive);
                let payload = r.frame.payload().unwrap();
                write!(
                    out,
                    "CANFD {} {dir} {id} {brs} {esi} {:x} {}",
                    r.channel,
                    r.frame.data_length_code(),
                    payload.len()
                )
                .unwrap();
                for byte in payload {
                    write!(out, " {byte:02X}").unwrap();
                }
                // Flags agree with the separate fields. All other trailer values are placeholders.
                writeln!(
                    out,
                    " 0 0 {:X} 0 0 0 0 0",
                    0x1000 | (u16::from(brs) << 13) | (u16::from(esi) << 14)
                )
                .unwrap();
            } else {
                write!(
                    out,
                    "{} {id} {dir} {} {:x}",
                    r.channel,
                    if r.frame.form() == CanFrameForm::ClassicRemote {
                        "r"
                    } else {
                        "d"
                    },
                    r.frame.data_length_code()
                )
                .unwrap();
                for byte in r.frame.payload().unwrap_or_default() {
                    write!(out, " {byte:02X}").unwrap();
                }
                out.push('\n');
            }
        }
        out.push_str("End TriggerBlock\n");
        Ok(out)
    }
}
fn number(s: &str, base: u32) -> Result<u64, String> {
    if s.is_empty() || !s.chars().all(|c| c.is_digit(base)) {
        return Err("invalid unsigned numeric field".into());
    }
    u64::from_str_radix(s, base).map_err(|_| "numeric overflow".into())
}
fn timestamp(s: &str) -> Result<u64, String> {
    let (whole, part) = s.split_once('.').unwrap_or((s, ""));
    if part.len() > 6 || (!part.is_empty() && !part.bytes().all(|b| b.is_ascii_digit())) {
        return Err("timestamp exceeds exact microsecond profile".into());
    }
    let whole = number(whole, 10)?;
    let frac = if part.is_empty() {
        0
    } else {
        number(part, 10)? * 10u64.pow(9 - part.len() as u32)
    };
    whole
        .checked_mul(1_000_000_000)
        .and_then(|v| v.checked_add(frac))
        .ok_or("timestamp overflow".into())
}
fn identifier(s: &str) -> Result<CanIdentifier, String> {
    let (s, ext) = s.strip_suffix('x').map_or((s, false), |v| (v, true));
    let raw = u32::try_from(number(s, 16)?).map_err(|_| "identifier overflow")?;
    if ext {
        CanIdentifier::extended(raw)
    } else {
        CanIdentifier::standard(raw)
    }
    .map_err(|e| e.to_string())
}
fn direction(s: &str) -> Result<TraceDirection, String> {
    match s {
        "Rx" => Ok(TraceDirection::Rx),
        "Tx" => Ok(TraceDirection::Tx),
        _ => Err("unknown direction".into()),
    }
}
fn channel(s: &str) -> Result<u16, String> {
    let n = u16::try_from(number(s, 10)?).map_err(|_| "channel overflow")?;
    if n == 0 {
        Err("channel must be positive".into())
    } else {
        Ok(n)
    }
}
fn bytes(words: &[&str]) -> Result<Vec<u8>, String> {
    words
        .iter()
        .map(|s| u8::try_from(number(s, 16)?).map_err(|_| "payload byte overflow".into()))
        .collect()
}
fn parse_record(
    text: &str,
    source_line: usize,
    losses: &mut Vec<TraceLoss>,
) -> Result<TraceRecord, String> {
    let w: Vec<_> = text.split_whitespace().collect();
    if w.len() < 6 {
        return Err("unsupported/truncated ASC record".into());
    }
    let at_ns = timestamp(w[0])?;
    let (channel, direction, frame) = if w[1] == "CANFD" {
        if w.len() < 17 {
            return Err("truncated FD record".into());
        }
        let channel = channel(w[2])?;
        let dir = direction(w[3])?;
        let id = identifier(w[4])?;
        let brs = number(w[5], 10)?;
        let esi = number(w[6], 10)?;
        if brs > 1 || esi > 1 {
            return Err("FD flags must be 0 or 1".into());
        }
        let dlc = number(w[7], 16)?;
        let length = usize::try_from(number(w[8], 10)?).map_err(|_| "FD length overflow")?;
        if length > 64 || w.len() != 17 + length {
            return Err("FD payload/trailer length mismatch".into());
        }
        let payload = bytes(&w[9..9 + length])?;
        let frame = CanFrame::fd_data(
            id,
            &payload,
            CanFdFlags::new(
                brs == 1,
                if esi == 1 {
                    ErrorStateIndicator::ErrorPassive
                } else {
                    ErrorStateIndicator::ErrorActive
                },
            ),
        )
        .map_err(|e| e.to_string())?;
        if u64::from(frame.data_length_code()) != dlc {
            return Err("FD DLC does not match payload length".into());
        }
        let tail = &w[9 + length..];
        let flags = number(tail[2], 16)?;
        if flags != 0x1000 | (brs << 13) | (esi << 14) {
            return Err("unknown or contradictory FD flag bits".into());
        }
        for (index, token) in tail.iter().enumerate() {
            if index == 2 {
                continue;
            }
            // Metadata encodings are validated but not promoted to frame or capture truth.
            let value = number(token, if index <= 1 { 10 } else { 16 })?;
            if value != 0 {
                losses.push(TraceLoss {
                    source: TraceSource::Line(source_line),
                    description: format!("FD trailer field {index} omitted: {token}"),
                });
            }
        }
        (channel, dir, frame)
    } else {
        let channel = channel(w[1])?;
        let id = identifier(w[2])?;
        let dir = direction(w[3])?;
        let dlc = u8::try_from(number(w[5], 16)?).map_err(|_| "DLC overflow")?;
        let requested = ClassicDlc::new(dlc).map_err(|e| e.to_string())?;
        let frame = match w[4] {
            "r" if w.len() == 6 => CanFrame::classic_remote(id, requested),
            "d" if w.len() == 6 + usize::from(dlc) => {
                CanFrame::classic_data(id, &bytes(&w[6..])?).map_err(|e| e.to_string())?
            }
            _ => return Err("unsupported form or payload/DLC mismatch".into()),
        };
        (channel, dir, frame)
    };
    Ok(TraceRecord {
        source: TraceSource::Line(source_line),
        at_ns,
        channel,
        direction,
        frame,
    })
}
