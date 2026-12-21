//! What the recording widget beside the HUD shows, as last saved: the
//! recording's time (`indicator_timer`) and the last few lines of the words
//! so far (`indicator_live_text`). Both are off by default.

use std::sync::atomic::{AtomicBool, Ordering};

static TIMER: AtomicBool = AtomicBool::new(false);
static LIVE_TEXT: AtomicBool = AtomicBool::new(false);

/// Publishes the saved switches for the dictation and HUD threads.
pub(super) fn publish(timer: bool, live_text: bool) {
    TIMER.store(timer, Ordering::Relaxed);
    LIVE_TEXT.store(live_text, Ordering::Relaxed);
}

/// Whether the widget shows the recording's time (read as each recording
/// starts).
pub fn indicator_timer() -> bool {
    TIMER.load(Ordering::Relaxed)
}

/// Whether the widget shows the words so far (read as each recording's live
/// stream opens).
pub fn indicator_live_text() -> bool {
    LIVE_TEXT.load(Ordering::Relaxed)
}
