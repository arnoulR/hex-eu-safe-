//! HexS: the other participants stay out of a meeting until the person
//! recording confirms that everyone agreed.
//!
//! Hex hears the call through the computer's audio, outside the call app, so
//! it cannot ask anyone itself. Every recording therefore starts with only
//! the microphone: the system track (the other participants) carries exact
//! zeros, as a paused one does, until the recording capsule's "Everyone
//! agreed" says otherwise. "Someone objects" leaves them out again for the
//! rest of the meeting, and the finished recording overwrites what the
//! system track already held with silence, so the final transcript keeps
//! none of their words. Each step is kept with the meeting
//! ([`ConsentEvent`]) and named in its exported Markdown.

use std::fs::OpenOptions;
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use color_eyre::eyre::Result;
use serde::{Deserialize, Serialize};

/// Whether the other participants are in the recording under way.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OthersConsent {
    /// Nobody confirmed yet: only the microphone is recorded.
    #[default]
    Pending,
    /// The person recording confirmed that everyone agreed.
    Agreed,
    /// Someone objected: the others stay out for the rest of the meeting,
    /// and what was recorded of them is dropped.
    Objected,
}

impl OthersConsent {
    const fn encode(self) -> u8 {
        match self {
            Self::Pending => 0,
            Self::Agreed => 1,
            Self::Objected => 2,
        }
    }

    const fn decode(value: u8) -> Self {
        match value {
            1 => Self::Agreed,
            2 => Self::Objected,
            _ => Self::Pending,
        }
    }
}

/// One answer in a meeting's consent record, at the wall-clock time it was
/// given.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ConsentEvent {
    pub at_ms: u64,
    pub consent: OthersConsent,
}

/// Where a recording starts. Tests of everything else record as upstream Hex
/// does, with the others in; each nextest case runs in its own process, so
/// the consent tests turn the gate on with [`gate_for_test`].
#[cfg(not(test))]
const START: OthersConsent = OthersConsent::Pending;
#[cfg(test)]
const START: OthersConsent = OthersConsent::Agreed;

static STATE: AtomicU8 = AtomicU8::new(START.encode());
#[cfg(test)]
static GATED_IN_TEST: AtomicBool = AtomicBool::new(false);
static ANNOUNCED: AtomicBool = AtomicBool::new(false);
static EVENTS: Mutex<Vec<ConsentEvent>> = Mutex::new(Vec::new());

/// Whether recordings run behind the gate, so the capsule offers its rows:
/// always, except in tests that didn't turn it on.
pub fn gated() -> bool {
    #[cfg(test)]
    return GATED_IN_TEST.load(Ordering::Relaxed);
    #[cfg(not(test))]
    true
}

/// Where the recording under way stands.
pub fn others_consent() -> OthersConsent {
    OthersConsent::decode(STATE.load(Ordering::Relaxed))
}

/// Whether the system track goes silent now: until everyone agreed, and for
/// good once someone objected.
pub fn others_left_out() -> bool {
    others_consent() != OthersConsent::Agreed
}

/// Starts a recording's record afresh: only the microphone until someone
/// confirms. The controller calls it as each recording starts and ends.
pub(crate) fn reset() {
    #[cfg(test)]
    let start = if GATED_IN_TEST.load(Ordering::Relaxed) {
        OthersConsent::Pending
    } else {
        START
    };
    #[cfg(not(test))]
    let start = START;
    STATE.store(start.encode(), Ordering::Relaxed);
    ANNOUNCED.store(false, Ordering::Relaxed);
    events().clear();
}

/// Marks the recording under way as announced in its calendar invitation,
/// which the capsule names while it waits for everyone's agreement.
pub(crate) fn set_announced(announced: bool) {
    ANNOUNCED.store(announced, Ordering::Relaxed);
}

/// Whether the recording under way was announced in its invitation.
pub fn announced() -> bool {
    ANNOUNCED.load(Ordering::Relaxed)
}

/// Applies an answer from the recording capsule while a recording runs, and
/// reports whether it landed. An objection is final for that recording: a
/// later "agreed" can't bring back someone who said no.
pub(crate) fn answer(recording: bool, consent: OthersConsent, now_ms: u64) -> bool {
    if !recording || consent == OthersConsent::Pending || consent == others_consent() {
        return false;
    }
    if others_consent() == OthersConsent::Objected {
        return false;
    }
    STATE.store(consent.encode(), Ordering::Relaxed);
    events().push(ConsentEvent {
        at_ms: now_ms,
        consent,
    });
    true
}

/// The answers given during the recording that just ended, for its manifest.
pub(super) fn take_events() -> Vec<ConsentEvent> {
    std::mem::take(&mut *events())
}

fn events() -> std::sync::MutexGuard<'static, Vec<ConsentEvent>> {
    EVENTS.lock().unwrap_or_else(|error| error.into_inner())
}

/// Whether a meeting's record ends in an objection, so its system track and
/// every line from it are dropped.
pub fn objected(events: &[ConsentEvent]) -> bool {
    events
        .last()
        .is_some_and(|event| event.consent == OthersConsent::Objected)
}

/// Overwrites a finished WAV track's samples with silence, keeping its
/// header and length so the two tracks still share one timeline.
pub(super) fn silence_track(path: &Path) -> Result<()> {
    const HEADER_BYTES: u64 = 44;
    static ZEROES: [u8; 64 * 1024] = [0; 64 * 1024];
    if !path.exists() {
        return Ok(());
    }
    let mut file = OpenOptions::new().write(true).open(path)?;
    let length = file.metadata()?.len();
    file.seek(SeekFrom::Start(HEADER_BYTES.min(length)))?;
    let mut remaining = length.saturating_sub(HEADER_BYTES);
    while remaining > 0 {
        let chunk = remaining.min(ZEROES.len() as u64) as usize;
        file.write_all(&ZEROES[..chunk])?;
        remaining -= chunk as u64;
    }
    file.sync_all()?;
    Ok(())
}

/// The invitation's marker that announces a recording beforehand, as the
/// copied notice writes it.
pub const INVITATION_MARKER: &str = "[HexS]";

/// Whether an invitation's text announces the recording with
/// [`INVITATION_MARKER`], in any case.
pub fn announces(text: &str) -> bool {
    text.to_ascii_lowercase()
        .contains(&INVITATION_MARKER.to_ascii_lowercase())
}

/// Turns the consent gate on for this test process.
#[cfg(test)]
pub(crate) fn gate_for_test() {
    GATED_IN_TEST.store(true, Ordering::Relaxed);
    reset();
}

#[cfg(test)]
mod tests {
    use super::*;

    // One test drives the shared switch, so parallel tests can't race it.
    #[test]
    fn the_others_join_only_after_agreement_and_an_objection_is_final() {
        gate_for_test();
        assert_eq!(others_consent(), OthersConsent::Pending);
        assert!(others_left_out());
        // Idle, nothing lands.
        assert!(!answer(false, OthersConsent::Agreed, 1));
        assert!(answer(true, OthersConsent::Agreed, 2));
        assert!(!others_left_out());
        // Answering the same twice records it once.
        assert!(!answer(true, OthersConsent::Agreed, 3));
        assert!(answer(true, OthersConsent::Objected, 4));
        assert!(others_left_out());
        assert!(!answer(true, OthersConsent::Agreed, 5));
        assert_eq!(others_consent(), OthersConsent::Objected);
        let events = take_events();
        assert_eq!(
            events,
            [
                ConsentEvent {
                    at_ms: 2,
                    consent: OthersConsent::Agreed
                },
                ConsentEvent {
                    at_ms: 4,
                    consent: OthersConsent::Objected
                },
            ]
        );
        assert!(objected(&events));
        assert!(take_events().is_empty());
        reset();
        assert_eq!(others_consent(), OthersConsent::Pending);
    }

    #[test]
    fn silencing_a_track_keeps_its_header_and_length() {
        let directory = std::env::temp_dir().join(format!("hexs-consent-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("system.wav");
        let mut bytes = vec![7u8; 44];
        bytes.extend(std::iter::repeat_n(9u8, 100_000));
        std::fs::write(&path, &bytes).unwrap();
        silence_track(&path).unwrap();
        let silenced = std::fs::read(&path).unwrap();
        assert_eq!(silenced.len(), bytes.len());
        assert!(silenced[..44].iter().all(|byte| *byte == 7));
        assert!(silenced[44..].iter().all(|byte| *byte == 0));
        silence_track(&directory.join("missing.wav")).unwrap();
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn an_invitation_announces_the_recording_with_its_marker() {
        assert!(announces("Agenda\n[HexS] This meeting is transcribed."));
        assert!(announces("[hexs]"));
        assert!(!announces("HexS is a tool"));
    }
}
