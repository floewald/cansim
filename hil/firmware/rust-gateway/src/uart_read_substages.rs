//! Pure one-byte equivalent of the pinned HAL's two-pass UART read.
//! The caller supplies separately instrumented IDF reads; no hardware here.

#[derive(Debug, PartialEq, Eq)]
pub enum ReadOutcome {
    Timeout,
    Byte(u8),
}

pub fn read_one(ticks: u32, mut read: impl FnMut(u8, u32, &mut u8) -> i32) -> ReadOutcome {
    let mut byte = 0;
    let first = read(11, 0, &mut byte);
    // HAL maps -1/0 to timeout and does not issue a second read for delay 0.
    let count = if first > 0 || ticks == 0 {
        first
    } else {
        read(12, ticks, &mut byte)
    };
    if count == 0 || count == -1 {
        ReadOutcome::Timeout
    } else {
        ReadOutcome::Byte(byte)
    }
}
