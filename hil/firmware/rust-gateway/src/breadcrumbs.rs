//! Fixed RTC word journal policy; pure, no pointers/flash/SDK or background task.
use cansim_physical::gateway_restart_payload_v2::*;
pub const SLOT_WORDS: usize = 12;
pub const JOURNAL_WORDS: usize = 1 + 2 * SLOT_WORDS;
pub const BOOT_STORES: usize = JOURNAL_WORDS + SLOT_WORDS + 2;
const MAGIC: u32 = 0x43535235;
const COMMIT: u32 = 0x42435235;
pub type Store = (usize, u32);

/// Failure-only experiments intentionally retain no routine last-progress stage.
pub fn should_publish_progress(failure_only: bool, phase: ProgressPhase) -> bool {
    !failure_only || phase == ProgressPhase::Failed
}

pub fn invalidate(words: &mut [u32; JOURNAL_WORDS]) {
    words[0] = 0;
}
pub fn initialize(words: &mut [u32; JOURNAL_WORDS], first: Breadcrumb) -> Result<(), &'static str> {
    apply(words, &boot_update(first)?);
    Ok(())
}
pub fn boot_update(first: Breadcrumb) -> Result<[Store; BOOT_STORES], &'static str> {
    if first.sequence != 1 {
        return Err("initial sequence must be one");
    }
    let mut result = [(0, 0); BOOT_STORES];
    for (i, item) in result[..JOURNAL_WORDS].iter_mut().enumerate() {
        *item = (i, 0);
    }
    result[JOURNAL_WORDS..BOOT_STORES - 1].copy_from_slice(&update(0, first)?);
    result[BOOT_STORES - 1] = (0, MAGIC);
    Ok(result)
}
pub fn apply(words: &mut [u32; JOURNAL_WORDS], writes: &[Store]) {
    for &(index, value) in writes {
        words[index] = value;
    }
}
/// Invalidate destination first; commit last. Platform executes aligned
/// volatile stores with compiler+CPU fences at these publication boundaries.
pub fn update(slot: usize, b: Breadcrumb) -> Result<[Store; SLOT_WORDS + 1], &'static str> {
    b.validate()?;
    if slot > 1 {
        return Err("invalid RTC slot");
    }
    let time = b.device_time_us.unwrap_or(u64::MAX);
    let mut w = [
        COMMIT,
        1,
        b.sequence,
        b.boot as u32,
        (b.boot >> 32) as u32,
        u32::from(b.stage) | (b.phase as u32) << 8,
        time as u32,
        (time >> 32) as u32,
        b.error_code as u32,
        b.alerts,
        0,
        0,
    ];
    w[10] = checksum(&w[1..10]);
    w[11] = !w[10];
    let base = 1 + slot * SLOT_WORDS;
    let mut writes = [(base, 0); SLOT_WORDS + 1];
    for i in 1..SLOT_WORDS {
        writes[i] = (base + i, w[i]);
    }
    writes[SLOT_WORDS] = (base, COMMIT);
    Ok(writes)
}
fn checksum(words: &[u32]) -> u32 {
    // CRC32C over an explicitly little-endian word representation. Integrity
    // detects torn/random records; it is not an electrical retention proof.
    let mut crc = !0u32;
    for byte in words.iter().flat_map(|w| w.to_le_bytes()) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ if crc & 1 != 0 { 0x82f63b78 } else { 0 };
        }
    }
    !crc
}
fn slot(words: &[u32]) -> Option<Breadcrumb> {
    if words[0] != COMMIT
        || words[1] != 1
        || words[10] != checksum(&words[1..10])
        || words[11] != !words[10]
        || words[5] >> 16 != 0
    {
        return None;
    }
    let phase = match (words[5] >> 8) as u8 {
        1 => ProgressPhase::Entered,
        2 => ProgressPhase::Completed,
        3 => ProgressPhase::Failed,
        _ => return None,
    };
    let time = u64::from(words[6]) | (u64::from(words[7]) << 32);
    let b = Breadcrumb {
        boot: u64::from(words[3]) | (u64::from(words[4]) << 32),
        sequence: words[2],
        stage: words[5] as u8,
        phase,
        device_time_us: (time != u64::MAX).then_some(time),
        error_code: words[8] as i32,
        alerts: words[9],
    };
    b.validate().ok()?;
    Some(b)
}
pub fn recover(reset_reason: u8, words: &[u32; JOURNAL_WORDS]) -> RestartDiagnostics {
    let mut r = RestartDiagnostics {
        reset_reason,
        disposition: RetentionDisposition::Excluded,
        previous: None,
    };
    // Explicit pinned-SDK reasons only. Unknown, power-on, external, brownout,
    // USB/eFuse/power-glitch are not trusted to preserve RTC provenance.
    if !retention_eligible(reset_reason) {
        return r;
    }
    r.disposition = RetentionDisposition::Missing;
    if words[0] != MAGIC {
        return r;
    }
    r.disposition = RetentionDisposition::Invalid;
    let a = slot(&words[1..1 + SLOT_WORDS]);
    let b = slot(&words[1 + SLOT_WORDS..]);
    r.previous = match (a, b) {
        (Some(a), Some(b)) if a.boot == b.boot && a.sequence.abs_diff(b.sequence) == 1 => {
            Some(if a.sequence > b.sequence { a } else { b })
        }
        (Some(a), None) | (None, Some(a)) => Some(a),
        _ => None,
    };
    if r.previous.is_some() {
        r.disposition = RetentionDisposition::Valid;
    }
    r
}
/// One main-task writer. Stop forever at first fault/exhaustion; later
/// diagnostic servicing must not overwrite the boundary being investigated.
#[derive(Clone, Copy)]
pub struct Tracker {
    boot: u64,
    sequence: u32,
    frozen: bool,
}
impl Tracker {
    pub const fn new(boot: u64) -> Self {
        Self {
            boot,
            sequence: 0,
            frozen: false,
        }
    }
    pub fn advance(
        &mut self,
        stage: u8,
        phase: ProgressPhase,
        time: Option<u64>,
        code: i32,
        alerts: u32,
    ) -> Option<Breadcrumb> {
        if self.frozen {
            return None;
        }
        let Some(sequence) = self.sequence.checked_add(1) else {
            self.frozen = true;
            return None;
        };
        let b = Breadcrumb {
            boot: self.boot,
            sequence,
            stage,
            phase,
            device_time_us: time,
            error_code: code,
            alerts,
        };
        if b.validate().is_err() {
            self.frozen = true;
            return None;
        }
        self.sequence = sequence;
        self.frozen = phase == ProgressPhase::Failed;
        Some(b)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhausted_sequence_never_wraps_or_resumes() {
        let mut tracker = Tracker {
            boot: 7,
            sequence: u32::MAX,
            frozen: false,
        };
        assert!(
            tracker
                .advance(10, ProgressPhase::Entered, Some(1), 0, 0)
                .is_none()
        );
        assert!(tracker.frozen);
    }
}
