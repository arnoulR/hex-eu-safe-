//! The recording widget's plate: a click-through plate beside the recording
//! HUD, on every OS, with how long the recording has run (General › Show
//! recording time) and the last few lines of what the dictation has said so
//! far (General › Show live transcript); newer lines push older ones off its
//! top. It shows while a recording runs with either on and hides when the
//! recording ends ([`crate::dictation::live_text`]); `rune_hud` says where
//! the HUD is, so the plate hangs just past it, on the HUD's screen. A failed dictation
//! reuses the same plate for one line saying why, for a few seconds or until
//! the next capture, and a long dictation's first cancel press for the line
//! asking for a second press.
//!
//! The overlay is prewarmed: macOS keeps it drawn while hidden and refreshes
//! it before a reveal, so it never reappears with the last dictation's
//! words for a frame.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use rune::{
    Anim, Cx, El, OverlayHandle, OverlayOptions, OverlayPlacement, OverlaySpec, ScreenEdge, row,
    text,
};

use super::controls::Paint;
use crate::transcription::engine::Partial;

/// The overlay's size: room for about a dozen words a line, [`LINES`] lines.
pub(crate) const SIZE: (f32, f32) = (560.0, 108.0);
/// The plate's height with one line.
const PLATE_H: f32 = 32.0;
/// The overlay's room between its edge nearest the HUD and the plate.
const PAD: f32 = 6.0;
/// The most lines of words the plate shows; older ones leave from its top.
const LINES: usize = 3;
/// The plate's corner radius: a pill with one line.
const PLATE_RADIUS: f32 = PLATE_H / 2.0;
/// How long a failure notice stays beside the HUD.
const FAILURE_VISIBLE: Duration = Duration::from_secs(6);

#[derive(Default)]
pub(crate) struct Plate {
    stable: String,
    tentative: String,
    /// Why the last dictation failed, shown instead of the live words while
    /// it lasts.
    failure: Option<String>,
    /// Whether live words are being published (a recording is showing text).
    live: bool,
    /// Whether the overlay is on screen. Every change happens in an overlay
    /// update, in queue order, so a queued hide cannot race a newer notice.
    shown: bool,
    /// When the recording started, while its time shows.
    started: Option<Instant>,
    /// Whether the plate hangs down from its spot (the HUD is above it).
    below: bool,
}

impl Plate {
    fn set_words(&mut self, stable: String, tentative: String) {
        self.stable = stable;
        self.tentative = tentative;
        self.live = true;
    }

    /// The recording stopped publishing words. Its last words stay drawn
    /// while the plate fades.
    fn words_ended(&mut self) {
        self.live = false;
    }

    fn show_failure(&mut self, message: String) {
        self.failure = Some(message);
    }

    fn take_failure(&mut self) -> bool {
        self.failure.take().is_some()
    }

    fn mark_shown(&mut self, shown: bool) {
        self.shown = shown;
    }

    /// Nothing live, timed, or failed remains to justify the plate.
    fn should_hide(&self) -> bool {
        !self.live && self.failure.is_none() && self.started.is_none()
    }

    /// Places and shows the overlay unless it already shows.
    fn reveal(&mut self, spot: Spot, overlay: &OverlayHandle<Plate>) {
        if self.shown {
            return;
        }
        self.below = spot.below();
        spot.apply(overlay);
        overlay.show();
        self.mark_shown(true);
    }
}

/// A failure notice's message and deadline, kept apart from the drawn plate
/// so a timer thread can dismiss it without the live text's state.
#[derive(Default)]
struct FailureNotice {
    message: Option<String>,
    expires_at: Option<Instant>,
}

impl FailureNotice {
    /// Replaces any notice with `message` until `visible` from `now`;
    /// returns the new deadline.
    fn show(&mut self, message: String, now: Instant, visible: Duration) -> Instant {
        self.message = Some(message);
        let deadline = now + visible;
        self.expires_at = Some(deadline);
        deadline
    }

    /// A new capture dismisses the notice at once; whether one was showing.
    fn capture_started(&mut self) -> bool {
        self.expires_at = None;
        self.message.take().is_some()
    }

    /// Dismisses a notice whose own deadline is due; whether it was showing.
    fn expire(&mut self, deadline: Instant, now: Instant) -> bool {
        if self.expires_at != Some(deadline) || now < deadline {
            return false;
        }
        self.expires_at = None;
        self.message.take().is_some()
    }
}

/// Where the plate starts, just past the HUD.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Spot {
    /// This far from the edge that the HUD is on, on the HUD's display
    /// (`rune_hud::display`).
    Edge(ScreenEdge, f32),
    /// At `y` in Rune's global space (points from the primary display's
    /// top-left, y down), centred on `x`; the plate hangs down from `y`
    /// when `below`, else rises from it.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Global { x: f32, y: f32, below: bool },
}

impl Spot {
    /// Whether the plate hangs down from this spot rather than rising from it.
    fn below(self) -> bool {
        match self {
            Self::Edge(edge, _) => edge == ScreenEdge::Top,
            Self::Global { below, .. } => below,
        }
    }

    /// The overlay's placement for the plate to start at this spot.
    fn placement(self) -> OverlayPlacement {
        match self {
            Self::Edge(edge, margin) => OverlayPlacement::Edge {
                edge,
                margin: margin - PAD,
                align: rune::Align::Center,
                inset: 0.0,
            },
            Self::Global { x, y, below } => OverlayPlacement::Rect {
                x: x - SIZE.0 / 2.0,
                y: if below { y - PAD } else { y - SIZE.1 + PAD },
                width: SIZE.0,
                height: SIZE.1,
            },
        }
    }

    /// Places `overlay` for the plate to start at this spot.
    fn apply(self, overlay: &OverlayHandle<Plate>) {
        // Off macOS the HUD is placed with `place`, which picks the display
        // again and measures from the same edge of its work area (above the
        // Windows taskbar), so the plate is placed the same way and never
        // lands under the HUD (#797).
        #[cfg(not(target_os = "macos"))]
        if let Self::Edge(edge, margin) = self {
            overlay.place(edge, margin - PAD);
            return;
        }
        overlay.set_placement(Some(self.placement()));
    }
}

/// The plate's overlay, once installed.
static LIVE: std::sync::OnceLock<rune::OverlayHandle<Plate>> = std::sync::OnceLock::new();

/// Whether a non-blank partial has been queued since the last words-ended
/// update. It lets that update be skipped while nothing was ever shown,
/// without deciding visibility outside the overlay's queue.
static WORDS: AtomicBool = AtomicBool::new(false);

/// Where the plate goes, kept for a failure notice that appears after
/// installation.
static PLACE: OnceLock<Place> = OnceLock::new();

/// The current failure notice, which a timer thread dismisses.
static NOTICE: Mutex<FailureNotice> = Mutex::new(FailureNotice {
    message: None,
    expires_at: None,
});

/// The timer thread's queue: each newer notice's deadline supersedes the
/// one before it.
static TIMER: OnceLock<Sender<Instant>> = OnceLock::new();

fn notice() -> std::sync::MutexGuard<'static, FailureNotice> {
    NOTICE.lock().unwrap_or_else(|error| error.into_inner())
}

/// Moves a shown plate to the display under the pointer when it changed
/// (`rune_hud`'s follow, #807).
#[cfg(not(target_os = "macos"))]
pub(crate) fn refollow_pointer() {
    if let Some(overlay) = LIVE.get() {
        overlay.refollow_pointer();
    }
}

/// Where the plate goes. Called on the app's thread each time the plate
/// appears, so it may read the screen.
pub(crate) type Place = fn() -> Spot;

/// Adds the plate to the app. It shows while a dictation publishes its text
/// (Labs › Live text) or while a failure notice explains a failed dictation,
/// applied at once. It's always prewarmed, since Labs › Live text may be
/// turned on after launch and an unprewarmed plate reappears for a frame with
/// the last dictation's words (#1075).
pub(crate) fn install<S: 'static>(app: &mut rune::App<S>, place: Place) {
    let spec = OverlaySpec::new("Hex live text", SIZE, view)
        // Placed for real each time it appears.
        .edge(ScreenEdge::Top)
        .margin(0.0)
        .align(rune::Align::Center)
        .inset(0.0)
        .interactive(false)
        .options(OverlayOptions {
            prewarm: true,
            #[cfg(not(target_os = "macos"))]
            display: crate::rune_hud::display(),
            ..Default::default()
        })
        // Hidden, it holds no GPU surface (nor, on Windows, a window), so it
        // never passes for a game to capture tools (#1308).
        .frame_latency(1)
        .release_gpu_when_hidden();
    let overlay = app.overlay(spec, Plate::default());
    let _ = LIVE.set(overlay.clone());
    let _ = PLACE.set(place);
    crate::dictation::live_text::watch(move |partial| {
        let partial = partial.filter(|partial| !is_blank(partial));
        let Some(Partial { stable, tentative }) = partial.cloned() else {
            // Nothing was published since the last end and no notice is up:
            // this is a no-op, and skipping it keeps a dictation that never
            // showed text off the update queue.
            let words = WORDS.swap(false, Ordering::AcqRel);
            let notice_up = notice().message.is_some();
            if !words && !notice_up {
                return;
            }
            let handle = overlay.clone();
            overlay.update(move |plate, _| {
                plate.words_ended();
                if plate.should_hide() && plate.shown {
                    // Hidden from the same queue that shows it, so a recording
                    // that ends as its plate appears never leaves it showing.
                    // Its last words stay while it fades (macOS and Windows);
                    // the next appearance replaces them first.
                    handle.fade_out(FADE);
                    plate.mark_shown(false);
                }
            });
            return;
        };
        WORDS.store(true, Ordering::Release);
        let handle = overlay.clone();
        overlay.update(move |plate, tx| {
            plate.set_words(stable, tentative);
            tx.instant();
            if plate.failure.is_none() {
                // Placed and shown after the new words, so it appears
                // where it belongs with them already drawn.
                plate.reveal(place(), &handle);
            }
        });
    });
}

/// Shows `message` as a one-line notice beside the HUD for
/// [`FAILURE_VISIBLE`], replacing any live words until it leaves or a new
/// capture starts.
pub(crate) fn show_failure(message: &str) {
    let message = crate::desktop::activity::failure_explanation(message);
    show_for(&message, FAILURE_VISIBLE);
}

/// Shows `message` on the same plate for `visible`, so a first cancel press
/// says the next one discards the dictation.
pub(crate) fn show_notice(message: String, visible: Duration) {
    show_for(&message, visible);
}

fn show_for(message: &str, visible: Duration) {
    let (Some(overlay), Some(place)) = (LIVE.get(), PLACE.get().copied()) else {
        return;
    };
    let message = message.to_owned();
    let deadline = notice().show(message.clone(), Instant::now(), visible);
    schedule(deadline);
    let handle = overlay.clone();
    overlay.update(move |plate, tx| {
        plate.show_failure(message);
        tx.instant();
        plate.reveal(place(), &handle);
    });
}

/// Hides a failure notice at once when a new capture starts; live words
/// already on the plate stay. With General › Show recording time on, the
/// plate shows the recording's time from now until [`capture_ended`].
pub(crate) fn capture_started() {
    dismiss_notice();
    if !crate::app_settings::indicator_timer() {
        return;
    }
    let (Some(overlay), Some(place)) = (LIVE.get(), PLACE.get().copied()) else {
        return;
    };
    let started = Instant::now();
    let generation = CLOCK.fetch_add(1, Ordering::AcqRel) + 1;
    let handle = overlay.clone();
    overlay.update(move |plate, tx| {
        plate.started = Some(started);
        tx.instant();
        if plate.failure.is_none() {
            plate.reveal(place(), &handle);
        }
    });
    let ticking = overlay.clone();
    let _ = std::thread::Builder::new()
        .name("hex-recording-clock".into())
        .spawn(move || tick(&ticking, started, generation));
}

/// The recording ended: its time leaves the plate, which hides once no
/// words or notice remain.
pub(crate) fn capture_ended() {
    CLOCK.fetch_add(1, Ordering::AcqRel);
    let Some(overlay) = LIVE.get() else {
        return;
    };
    let handle = overlay.clone();
    overlay.update_if(move |plate, _| {
        if plate.started.take().is_none() {
            return false;
        }
        if plate.should_hide() && plate.shown {
            handle.fade_out(FADE);
            plate.mark_shown(false);
        }
        true
    });
}

/// Which recording's clock may tick: each start and end moves it on, so an
/// older recording's clock thread stops.
static CLOCK: AtomicU64 = AtomicU64::new(0);

/// Redraws the plate as each second of the recording begins, until the
/// recording `generation` ends.
fn tick(overlay: &OverlayHandle<Plate>, started: Instant, generation: u64) {
    let mut second = 0_u64;
    loop {
        second += 1;
        let due = started + Duration::from_secs(second);
        std::thread::sleep(due.saturating_duration_since(Instant::now()));
        if CLOCK.load(Ordering::Acquire) != generation {
            return;
        }
        overlay.update_if(move |plate, _| plate.started == Some(started));
    }
}

/// `00:12`, or `1:02:03` from an hour on, as the meeting capsules count.
fn elapsed(duration: Duration) -> String {
    let total = duration.as_secs();
    let (hours, minutes, seconds) = (total / 3_600, (total / 60) % 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

/// Hides a failure notice at once, as a confirmed cancel does.
pub(crate) fn dismiss_failure() {
    dismiss_notice();
}

fn dismiss_notice() {
    let cleared = { notice().capture_started() };
    if !cleared {
        return;
    }
    let Some(overlay) = LIVE.get() else {
        return;
    };
    let handle = overlay.clone();
    overlay.update(move |plate, tx| {
        // A failure that arrived after this dismissal keeps its notice.
        if notice().message.is_some() {
            return;
        }
        if plate.take_failure() {
            tx.instant();
        }
        if plate.should_hide() && plate.shown {
            handle.fade_out(FADE);
            plate.mark_shown(false);
        }
    });
}

/// Queues `deadline` to the timer thread, starting it on the first notice so
/// a Hex with the lab off runs no notice thread.
fn schedule(deadline: Instant) {
    let sender = TIMER.get_or_init(|| {
        let (sender, receiver) = mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("hex-failure-notice".into())
            .spawn(move || run_timer(receiver));
        sender
    });
    let _ = sender.send(deadline);
}

fn run_timer(receiver: Receiver<Instant>) {
    while let Ok(mut deadline) = receiver.recv() {
        loop {
            let now = Instant::now();
            if now >= deadline {
                hide_expired(deadline);
                break;
            }
            match receiver.recv_timeout(deadline - now) {
                Ok(newer) => deadline = newer,
                Err(RecvTimeoutError::Timeout) => {
                    hide_expired(deadline);
                    break;
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

fn hide_expired(deadline: Instant) {
    let expired = { notice().expire(deadline, Instant::now()) };
    if !expired {
        return;
    }
    let Some(overlay) = LIVE.get() else {
        return;
    };
    let handle = overlay.clone();
    overlay.update(move |plate, tx| {
        // A failure that arrived after this deadline keeps its notice.
        if notice().message.is_some() {
            return;
        }
        if plate.take_failure() {
            tx.instant();
        }
        if plate.should_hide() && plate.shown {
            handle.fade_out(FADE);
            plate.mark_shown(false);
        }
    });
}

/// How long the plate fades out once a dictation stops publishing.
const FADE: Duration = Duration::from_millis(150);

/// The model's first update often has no words yet.
fn is_blank(partial: &Partial) -> bool {
    partial.stable.trim().is_empty() && partial.tentative.trim().is_empty()
}

fn plate(p: &Paint, content: El) -> El {
    let c = &p.k.c;
    row()
        .key("plate")
        .min_h(PLATE_H)
        .max_w(SIZE.0 - 8.0)
        .px(14.0)
        .py(6.0)
        .gap(10.0)
        .items_start()
        .radius(PLATE_RADIUS)
        .fill(c.bg_base)
        .border(p.hair, c.border_base)
        .child(content)
}

/// The recording's time beside a red dot.
fn clock(p: &Paint, started: Instant) -> El {
    row()
        .key("clock")
        .gap(6.0)
        .center_y()
        .h(18.0)
        .child(
            rune::el()
                .key("dot")
                .w(6.0)
                .h(6.0)
                .radius(3.0)
                .fill(p.danger()),
        )
        .child(
            text(elapsed(started.elapsed()))
                .key("time")
                .font(p.tabular(p.k.ty.ui))
                .color(p.text()),
        )
}

/// The words so far, the tentative ones fainter, as up to [`LINES`] lines
/// that keep the newest words: the start gives way with "…".
fn words(p: &Paint, stable: &str, tentative: &str) -> Option<El> {
    let stable = stable.trim();
    let tentative = if stable.is_empty() {
        tentative.trim()
    } else {
        tentative.trim_end()
    };
    if stable.is_empty() && tentative.trim().is_empty() {
        return None;
    }
    let all = format!("{stable}{tentative}");
    let spans: Vec<rune::Span> = (!tentative.trim().is_empty())
        .then(|| rune::Span::new(stable.len(), all.len()).color(p.faint()))
        .into_iter()
        .collect();
    Some(
        text(all)
            .key("words")
            .font(p.k.ty.ui)
            .color(p.text())
            .spans(spans)
            .wrap()
            .max_lines(LINES)
            .elide_head()
            .shrink()
            .min_w(0.0),
    )
}

fn view(plate_state: &Plate, cx: &mut Cx<Plate>) -> El {
    let p = Paint::new(cx.system_dark(), cx.env().scale);
    let root = rune::col()
        .key("live-text")
        .w_full()
        .h_full()
        .items_center()
        .px(4.0)
        .py(PAD)
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT);
    // The plate hangs from the HUD's side and grows away from it.
    let root = if plate_state.below {
        root.justify_start()
    } else {
        root.justify_end()
    };
    if let Some(failure) = &plate_state.failure {
        let line = text(failure.clone())
            .key("failure")
            .truncate()
            .h(18.0)
            .font(p.k.ty.ui)
            .color(p.danger());
        return root.child(plate(&p, line));
    }
    let words = words(&p, &plate_state.stable, &plate_state.tentative);
    let clock = plate_state.started.map(|started| clock(&p, started));
    if words.is_none() && clock.is_none() {
        return root;
    }
    let content = row()
        .key("content")
        .gap(10.0)
        .items_start()
        .min_w(0.0)
        .shrink()
        .children(clock)
        .children(words);
    root.child(plate(&p, content))
}

#[cfg(test)]
mod tests {
    use rune::Runtime;
    use rune::text::TextSystem;

    use super::*;

    const SHORT: &str = "So the plan for today";
    const LONG: &str = "So the plan for today is to finish the release notes, then check the \
        streaming numbers on the M4, and after lunch we can review the onboarding flow together";
    const HEBREW: &str = "אז התוכנית להיום";

    #[test]
    fn a_failure_notice_lasts_six_seconds() {
        let start = Instant::now();
        let mut notice = FailureNotice::default();
        let deadline = notice.show(
            "No microphone is available. Connect a microphone.".into(),
            start,
            FAILURE_VISIBLE,
        );
        assert_eq!(
            notice.message.as_deref(),
            Some("No microphone is available. Connect a microphone.")
        );
        assert!(!notice.expire(deadline, start + FAILURE_VISIBLE - Duration::from_millis(1)));
        assert!(notice.expire(deadline, start + FAILURE_VISIBLE));
        assert_eq!(notice.message, None);
    }

    #[test]
    fn a_new_capture_dismisses_a_failure_notice_at_once() {
        let start = Instant::now();
        let mut notice = FailureNotice::default();
        let deadline = notice.show("Could not open microphone".into(), start, FAILURE_VISIBLE);
        assert!(notice.capture_started());
        assert_eq!(notice.message, None);
        assert!(!notice.capture_started());
        assert!(
            !notice.expire(deadline, start + FAILURE_VISIBLE),
            "the old deadline cannot dismiss a later notice"
        );
    }

    #[test]
    fn only_a_notices_own_deadline_dismisses_it() {
        let start = Instant::now();
        let mut notice = FailureNotice::default();
        let older = notice.show("first".into(), start, FAILURE_VISIBLE);
        let newer = notice.show(
            "second".into(),
            start + Duration::from_secs(1),
            FAILURE_VISIBLE,
        );
        assert!(!notice.expire(older, start + FAILURE_VISIBLE));
        assert_eq!(notice.message.as_deref(), Some("second"));
        assert!(notice.expire(newer, start + Duration::from_secs(1) + FAILURE_VISIBLE));
        assert_eq!(notice.message, None);
    }

    fn runtime(stable: &str, tentative: &str, dark: bool) -> Runtime<Plate> {
        runtime_plate(
            Plate {
                stable: stable.into(),
                tentative: tentative.into(),
                ..Plate::default()
            },
            dark,
        )
    }

    fn runtime_plate(plate: Plate, dark: bool) -> Runtime<Plate> {
        let mut rt = crate::rune_ui::offscreen::runtime(
            plate,
            view,
            SIZE,
            rune::Env {
                system_dark: dark,
                scale: 2.0,
            },
            TextSystem::new(rune_theme_opencode::FONTS, rune_theme_opencode::FAMILIES),
        );
        rt.settle_all();
        rt.frame(0.0);
        rt
    }

    fn rect(rt: &Runtime<Plate>, key: &str) -> Option<[f32; 4]> {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .map(|e| e.rect)
    }

    #[test]
    fn a_short_line_hugs_its_words_and_hangs_from_the_hud() {
        for below in [true, false] {
            let rt = runtime_plate(
                Plate {
                    stable: SHORT.into(),
                    below,
                    ..Plate::default()
                },
                false,
            );
            let [x, y, w, h] = rect(&rt, "plate").expect("the plate draws");
            assert!(w < SIZE.0 / 2.0, "the plate hugs a short line: {w}");
            assert!((x + w / 2.0 - SIZE.0 / 2.0).abs() < 1.0, "centred: {x} {w}");
            assert!((h - PLATE_H).abs() < 1.0, "one line: {h}");
            if below {
                assert!((y - PAD).abs() < 1.0, "hangs from the top: {y}");
            } else {
                assert!(
                    (y + h - (SIZE.1 - PAD)).abs() < 1.0,
                    "rises from the bottom: {y}"
                );
            }
        }
    }

    #[test]
    fn a_long_dictation_keeps_its_newest_lines_inside_the_overlay() {
        let long = format!("{LONG} {LONG} {LONG}");
        for tentative in ["", " together with the team"] {
            let rt = runtime(&long, tentative, true);
            let [x, y, w, h] = rect(&rt, "plate").unwrap();
            assert!(x >= 0.0 && x + w <= SIZE.0, "inside: {x} {w}");
            assert!(y >= 0.0 && y + h <= SIZE.1, "inside: {y} {h}");
            assert!(h > PLATE_H * 1.5, "several lines: {h}");
            let [wx, _, ww, _] = rect(&rt, "words").unwrap();
            assert!(wx + ww <= x + w, "the words fit the plate: {wx} {ww}");
        }
    }

    #[test]
    fn the_clock_counts_minutes_and_hours() {
        assert_eq!(elapsed(Duration::from_secs(0)), "00:00");
        assert_eq!(elapsed(Duration::from_secs(75)), "01:15");
        assert_eq!(elapsed(Duration::from_secs(3_723)), "1:02:03");
        let rt = runtime_plate(
            Plate {
                started: Some(Instant::now()),
                ..Plate::default()
            },
            false,
        );
        assert!(
            rect(&rt, "clock").is_some(),
            "the clock shows before any words"
        );
        assert!(rect(&rt, "words").is_none());
    }

    #[test]
    fn a_running_clock_keeps_the_plate_up_after_the_words_end() {
        let mut plate = Plate {
            started: Some(Instant::now()),
            ..Plate::default()
        };
        plate.set_words("words".into(), String::new());
        plate.words_ended();
        assert!(!plate.should_hide());
        plate.started = None;
        assert!(plate.should_hide());
    }

    #[test]
    fn a_spot_places_the_plate_just_past_the_hud() {
        assert_eq!(
            Spot::Edge(ScreenEdge::Bottom, 50.0).placement(),
            OverlayPlacement::Edge {
                edge: ScreenEdge::Bottom,
                margin: 50.0 - PAD,
                align: rune::Align::Center,
                inset: 0.0,
            }
        );
        let rect = |below| match (Spot::Global {
            x: 700.0,
            y: 100.0,
            below,
        })
        .placement()
        {
            OverlayPlacement::Rect { x, y, width, .. } => (x, y, width),
            other => panic!("{other:?}"),
        };
        // Centred on the HUD; the plate's top edge at the spot when hanging
        // below it, its bottom edge at the spot when rising above it.
        assert_eq!(rect(true), (700.0 - SIZE.0 / 2.0, 100.0 - PAD, SIZE.0));
        assert_eq!(
            rect(false),
            (700.0 - SIZE.0 / 2.0, 100.0 - SIZE.1 + PAD, SIZE.0)
        );
        assert!(Spot::Edge(ScreenEdge::Top, 50.0).below());
        assert!(!Spot::Edge(ScreenEdge::Bottom, 50.0).below());
    }

    #[test]
    fn a_failure_arriving_after_a_queued_words_end_stays_visible() {
        let mut plate = Plate::default();
        plate.set_words("old words".into(), String::new());
        plate.mark_shown(true);

        // A queued words-ended update runs first and would hide an empty
        // plate, but the failure queued behind it brings the plate back.
        plate.words_ended();
        assert!(plate.should_hide());
        plate.show_failure("No microphone is available.".into());
        assert!(!plate.should_hide());
        assert_eq!(plate.stable, "old words", "the old words stay for the fade");

        // Once the notice is up, a later words end cannot hide it.
        plate.words_ended();
        assert!(!plate.should_hide());
        assert!(plate.take_failure());
        assert!(plate.should_hide());
        plate.mark_shown(false);
    }

    #[test]
    fn a_failure_notice_takes_the_plate_from_the_live_words() {
        let rt = runtime_plate(
            Plate {
                stable: SHORT.into(),
                tentative: " and then".into(),
                failure: Some("No microphone is available. Connect a microphone.".into()),
                ..Plate::default()
            },
            false,
        );
        assert!(rect(&rt, "plate").is_some());
        assert!(rect(&rt, "failure").is_some());
        assert!(rect(&rt, "words").is_none());
    }

    #[test]
    fn no_words_draw_nothing() {
        let rt = runtime("  ", "", false);
        assert!(rect(&rt, "plate").is_none());
        let blank = |stable: &str, tentative: &str| {
            is_blank(&Partial {
                stable: stable.into(),
                tentative: tentative.into(),
            })
        };
        assert!(blank("", ""));
        assert!(blank("  ", " "));
        assert!(!blank("", " so"));
        assert!(!blank("so", ""));
    }

    /// Renders the plate to `HEX_LIVE_TEXT_SNAPS/live-text-*.png` in both
    /// appearances, to look at.
    #[test]
    #[ignore = "set HEX_LIVE_TEXT_SNAPS to a folder; needs a GPU"]
    fn snapshots() {
        let folder = std::path::PathBuf::from(std::env::var("HEX_LIVE_TEXT_SNAPS").unwrap());
        let gpu = rune::render::Gpu::try_new(rune::render::Gpu::instance(), None).unwrap();
        let longer = format!("{LONG} {LONG}");
        for (name, stable, tentative, clock) in [
            ("short", SHORT, "", false),
            ("long", LONG, "", false),
            ("longer", longer.as_str(), " is to finish", false),
            ("clock", "", "", true),
            ("clock-words", longer.as_str(), " is to finish", true),
            ("rtl", HEBREW, " והיום", false),
        ] {
            for dark in [false, true] {
                let mut rt = runtime_plate(
                    Plate {
                        stable: stable.into(),
                        tentative: tentative.into(),
                        started: clock.then(|| Instant::now() - Duration::from_secs(83)),
                        below: true,
                        ..Plate::default()
                    },
                    dark,
                );
                let (w, h) = ((SIZE.0 * 2.0) as u32, (SIZE.1 * 2.0) as u32);
                let mut renderer = crate::rune_ui::offscreen::renderer(&gpu.device);
                let target = crate::rune_ui::offscreen::target(&gpu.device, w, h);
                renderer.upload_images(&gpu.device, &gpu.queue, &mut rt.images);
                renderer.prepare(
                    &gpu.device,
                    &gpu.queue,
                    &mut rt.text.atlas,
                    &rt.instances,
                    (w, h),
                );
                let mut encoder = gpu.device.create_command_encoder(&Default::default());
                // A desktop grey behind the clear overlay.
                let backdrop = if dark { 0.08 } else { 0.62 };
                renderer.draw(
                    &mut encoder,
                    &target.view,
                    [backdrop, backdrop, backdrop, 1.0],
                );
                target.copy(&mut encoder);
                gpu.queue.submit([encoder.finish()]);
                let theme = if dark { "dark" } else { "light" };
                let path = folder.join(format!("live-text-{name}-{theme}.png"));
                rune::render::write_png(&path, w, h, &target.read(&gpu.device)).unwrap();
            }
        }
    }
}
