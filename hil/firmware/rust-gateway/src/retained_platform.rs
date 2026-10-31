//! Explicit R5 adapter: one main-task writer, no ISR/flash/mutex/allocator.
//! Read only after boot; never use this journal to recover control authority.
use cansim_physical::gateway_restart_payload_v2::*;
use cansim_rust_gateway_experiment::breadcrumbs::*;
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering, fence};

// SDK's linker treats .rtc_noinit as NOLOAD. Inspect the final ELF section,
// not the initializer, before claiming retention instrumentation is packaged.
#[unsafe(link_section = ".rtc_noinit.cansim_r5")]
#[unsafe(no_mangle)]
static mut CANSIM_R5_RTC_WORDS: [u32; JOURNAL_WORDS] = [0; JOURNAL_WORDS];
static mut TRACKER: Tracker = Tracker::new(0);
static MARKERS: AtomicU32 = AtomicU32::new(0);
#[unsafe(no_mangle)]
pub static CANSIM_R5_MARKER_ERROR: AtomicI32 = AtomicI32::new(0);

fn clock() -> Option<u64> {
    // SAFETY: scalar SDK monotonic read, no pointer/lifetime transfer.
    u64::try_from(unsafe { esp_idf_hal::sys::esp_timer_get_time() }).ok()
}
fn store(index: usize, value: u32) {
    // SAFETY: fixed bounded aligned static RTC words, touched exclusively by
    // the main gateway task. No shared reference/ISR/second writer exists.
    unsafe {
        std::ptr::write_volatile(
            std::ptr::addr_of_mut!(CANSIM_R5_RTC_WORDS)
                .cast::<u32>()
                .add(index),
            value,
        )
    };
}
fn publish(writes: &[Store]) {
    for &(index, value) in writes {
        store(index, value);
        // Both compiler and CPU ordering: an old commit cannot cover new
        // partial data; new commit is not visible before its complete body.
        fence(Ordering::SeqCst);
    }
}
pub fn initialize(boot: u64) -> RestartDiagnostics {
    // SAFETY: scalar SDK reset classification. RTC content is inspected only
    // after reset; it is never borrowed concurrently with retained writes.
    let reason = unsafe { esp_idf_hal::sys::esp_reset_reason() } as u8;
    let mut words = [0; JOURNAL_WORDS];
    for (i, word) in words.iter_mut().enumerate() {
        // SAFETY: aligned volatile hardware-backed RTC word; arbitrary bit
        // patterns are treated as untrusted u32 data, then checksum validated.
        *word = unsafe {
            std::ptr::read_volatile(std::ptr::addr_of!(CANSIM_R5_RTC_WORDS).cast::<u32>().add(i))
        };
    }
    // Single gate invalidates BOTH slots before any current boot publication.
    // A reset before instrumentation's first store is necessarily outside the
    // provenance claim: report last committed instrumented boot, not immediate.
    store(0, 0);
    fence(Ordering::SeqCst);
    let previous = recover(reason, &words);
    let mut tracker = Tracker::new(boot);
    let first = tracker
        .advance(1, ProgressPhase::Entered, clock(), 0, 0)
        .unwrap();
    publish(&boot_update(first).unwrap());
    // SAFETY: initialize before main loop; subsequent accesses use a copied
    // tracker on the same task. No static mutable reference escapes.
    unsafe { std::ptr::write(std::ptr::addr_of_mut!(TRACKER), tracker) };
    previous
}
#[cfg(feature = "diagnostic-raw-substages")]
pub fn raw_reset_reasons() -> (u8, u8) {
    // These are current boot ROM values for each CPU, not trusted proof of the
    // immediate predecessor; 255 explicitly means the raw value did not fit.
    let read = |cpu| {
        u8::try_from(unsafe { esp_idf_hal::sys::esp_rom_get_reset_reason(cpu) }).unwrap_or(255)
    };
    (read(0), read(1))
}
pub fn progress(stage: u8, phase: ProgressPhase, code: i32, alerts: u32) {
    if !should_publish_progress(cfg!(feature = "diagnostic-failure-only"), phase) {
        return;
    }
    // SAFETY: this module is called only from the sole gateway main task.
    let mut tracker = unsafe { std::ptr::read(std::ptr::addr_of!(TRACKER)) };
    if let Some(entry) = tracker.advance(stage, phase, clock(), code, alerts) {
        if let Ok(writes) = update(((entry.sequence - 1) % 2) as usize, entry) {
            publish(&writes);
        }
    }
    unsafe { std::ptr::write(std::ptr::addr_of_mut!(TRACKER), tracker) };
}
pub fn initialize_markers(failure: bool, driver: bool) {
    if !failure || !driver {
        CANSIM_R5_MARKER_ERROR.store(if !failure { -1400 } else { -1401 }, Ordering::Relaxed);
    }
    MARKERS.store(
        u32::from(failure) | (u32::from(driver) << 1),
        Ordering::Relaxed,
    );
    marker(32, false, 1);
    marker(33, false, 2);
}
fn marker(pin: i32, high: bool, bit: u32) {
    if MARKERS.load(Ordering::Relaxed) & bit == 0 {
        return;
    }
    // SAFETY: these fixed output pins are owned by retained PinDriver values
    // on the same task. Failure makes that marker unavailable, not healthy.
    let code = unsafe { esp_idf_hal::sys::gpio_set_level(pin, u32::from(high)) };
    if code != 0 {
        MARKERS.fetch_and(!bit, Ordering::Relaxed);
        let _ =
            CANSIM_R5_MARKER_ERROR.compare_exchange(0, code, Ordering::Relaxed, Ordering::Relaxed);
    }
}
pub fn driver_entry(stage: u8) {
    progress(stage, ProgressPhase::Entered, 0, 0);
    #[cfg(not(feature = "diagnostic-no-driver-marker"))]
    marker(33, true, 2);
}
pub fn driver_return(stage: u8) {
    #[cfg(not(feature = "diagnostic-no-driver-marker"))]
    marker(33, false, 2);
    progress(stage, ProgressPhase::Completed, 0, 0);
}
pub fn failed(stage: u8, code: i32, alerts: u32) {
    progress(stage, ProgressPhase::Failed, code, alerts);
    marker(32, true, 1);
}
