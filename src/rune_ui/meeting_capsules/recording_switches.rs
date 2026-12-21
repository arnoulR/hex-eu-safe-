//! The open recording pill's switch rows, between Stop and the copies: Pause
//! or Resume (Labs › Pause meeting recordings, #4161), Mute or Unmute the
//! microphone (Labs › Mute the microphone while recording), and Labs ›
//! Meeting radar's call-audio mute. Each row shows only while its lab is on.
//! HexS adds its consent rows to every recording ([`crate::meeting::consent`]):
//! Everyone agreed and Copy notice for the chat until someone confirms, then
//! Someone objects, and none once someone did.

use rune::{El, Tx};

use super::super::controls::{PAUSE, Paint};
use super::metrics::{CAPSULE_INSET, NOTICE_HEIGHT, RECORDING_WINDOW, ROW_GAP, ROW_HEIGHT};
use super::panel::Notice;
use super::{Capsule, ControllerCommand};
use crate::desktop::i18n::{tr, tr_fill};
use crate::meeting::consent::OthersConsent;

fn pause_row_on() -> bool {
    crate::labs::meeting_pause()
}

fn mute_row_on() -> bool {
    crate::labs::meeting_microphone_mute()
}

/// The room the switch rows add to the open pill's action block.
pub(super) fn height() -> f32 {
    room(pause_row_on(), mute_row_on(), crate::labs::meeting_radar())
        + consent_rows(crate::meeting::consent::others_consent()) as f32 * (ROW_HEIGHT + ROW_GAP)
}

/// How many consent rows a recording shows while its others stand at
/// `consent`.
fn consent_rows(consent: OthersConsent) -> usize {
    if !crate::meeting::consent::gated() {
        return 0;
    }
    match consent {
        OthersConsent::Pending => 2,
        OthersConsent::Agreed => 1,
        OthersConsent::Objected => 0,
    }
}

/// The room the switch rows take with these labs on: one row and the gap
/// under it each.
pub(super) fn room(pause: bool, mute: bool, radar: bool) -> f32 {
    let rows = [pause, mute, radar].into_iter().filter(|on| *on).count();
    rows as f32 * (ROW_HEIGHT + ROW_GAP)
}

/// The recording capsule's window outside Windows, where it stays at its
/// largest: [`RECORDING_WINDOW`], grown only when the open pill (with its
/// notice, foot and switch rows) and a Labs › Meeting radar alert card
/// stacked beside it would not fit. With the switch labs off it never grows.
pub(super) fn fixed_window() -> (f32, f32) {
    fixed_window_for(height(), crate::labs::meeting_radar())
}

/// [`fixed_window`] with the switch rows' room and Meeting radar given.
pub(super) fn fixed_window_for(switches: f32, radar: bool) -> (f32, f32) {
    let open = super::panel::open_height_without_notice()
        + switches
        + NOTICE_HEIGHT
        + super::panel::LINK_FOOT
        + 2. * CAPSULE_INSET;
    let card = if radar {
        super::radar::WINDOW_EXTRA
    } else {
        0.
    };
    (RECORDING_WINDOW.0, RECORDING_WINDOW.1.max(open + card))
}

/// The switch rows the open pill draws over its copies, in order.
pub(super) fn rows(p: Paint, capsule: &Capsule, open: bool) -> Vec<El> {
    let presence = capsule.action_presence(1).opacity;
    let mut rows = Vec::new();
    let consent = if crate::meeting::consent::gated() {
        Some(crate::meeting::consent::others_consent())
    } else {
        None
    };
    match consent {
        None => {}
        Some(OthersConsent::Pending) => {
            rows.push(super::panel::panel_row(
                p,
                "others-agreed",
                &crate::rune_ui::icons::CALL,
                tr("Everyone agreed"),
                None,
                true,
                true,
                open,
                presence,
                |capsule, tx| answer_consent(capsule, tx, OthersConsent::Agreed),
            ));
            rows.push(super::panel::panel_row(
                p,
                "copy-consent-notice",
                &crate::rune_ui::icons::PASTE,
                tr("Copy notice for the chat"),
                None,
                false,
                false,
                open,
                presence,
                copy_chat_notice,
            ));
        }
        Some(OthersConsent::Agreed) => rows.push(super::panel::panel_row(
            p,
            "others-objected",
            &crate::rune_ui::icons::HAND,
            tr("Someone objects"),
            None,
            true,
            false,
            open,
            presence,
            |capsule, tx| answer_consent(capsule, tx, OthersConsent::Objected),
        )),
        Some(OthersConsent::Objected) => {}
    }
    if pause_row_on() {
        let paused = crate::meeting::recording_paused();
        let (key, glyph, label) = if paused {
            (
                "resume-recording",
                &crate::rune_ui::icons::PLAY,
                tr("Resume recording"),
            )
        } else {
            ("pause-recording", &PAUSE, tr("Pause recording"))
        };
        rows.push(super::panel::panel_row(
            p,
            key,
            glyph,
            label,
            None,
            true,
            false,
            open,
            presence,
            toggle_pause,
        ));
    }
    if mute_row_on() {
        let muted = crate::meeting::microphone_muted();
        let (key, glyph, label) = if muted {
            (
                "unmute-microphone",
                &crate::rune_ui::icons::MIC,
                tr("Unmute microphone"),
            )
        } else {
            (
                "mute-microphone",
                &crate::rune_ui::icons::MIC_OFF,
                tr("Mute microphone"),
            )
        };
        rows.push(super::panel::panel_row(
            p,
            key,
            glyph,
            label,
            None,
            true,
            false,
            open,
            presence,
            toggle_microphone_mute,
        ));
    }
    rows.extend(super::radar::mute_row(p, capsule, open));
    rows
}

/// The switch flips here too, so the row and the notice change on this frame
/// rather than after the controller's next pass, which applies the same
/// request only while a recording runs with the lab on.
fn toggle_pause(capsule: &mut Capsule, tx: &mut Tx) {
    let next = !crate::meeting::recording_paused();
    crate::meeting::pause::set_recording_paused(next);
    capsule.send(ControllerCommand::SetRecordingPaused(next));
    capsule.stir(tx);
}

/// What the capsule says while HexS leaves the others out: until everyone
/// agreed (named as announced when the invitation said so), or after an
/// objection.
pub(super) fn consent_notice() -> Option<Notice> {
    use crate::meeting::consent;
    match consent::others_consent() {
        OthersConsent::Pending if consent::announced() => Some(Notice::OthersAnnounced),
        OthersConsent::Pending => Some(Notice::OthersPending),
        OthersConsent::Objected => Some(Notice::OthersObjected),
        OthersConsent::Agreed => None,
    }
}

pub(super) fn consent_notice_text(notice: Notice) -> &'static str {
    match notice {
        Notice::OthersAnnounced => tr("Announced in the invite · ask everyone"),
        Notice::OthersObjected => tr("Others left out after an objection"),
        _ => tr("Only your voice until everyone agrees"),
    }
}

/// Applied here too, so the rows and the notice change on this frame; the
/// controller records the answer with its time.
fn answer_consent(capsule: &mut Capsule, tx: &mut Tx, consent: OthersConsent) {
    crate::meeting::consent::answer(true, consent, crate::desktop::events::now_ms());
    capsule.send(ControllerCommand::SetOthersConsent(consent));
    capsule.stir(tx);
}

/// The note to paste into the call's chat, naming how long HexS keeps the
/// text.
pub(crate) fn chat_notice() -> String {
    let retention = crate::app_settings::meeting_retention()
        .unwrap_or(crate::app_settings::MeetingRetention::DEFAULT)
        .offered();
    tr_fill(
        "Note: I'm transcribing this meeting locally with HexS. Only the text is kept, for {} at most, and nobody else is recorded unless everyone agrees. Please say if you don't.",
        tr(retention.label()),
    )
}

fn copy_chat_notice(capsule: &mut Capsule, tx: &mut Tx) {
    tx.copy(chat_notice());
    capsule.stir(tx);
}

fn toggle_microphone_mute(capsule: &mut Capsule, tx: &mut Tx) {
    let next = !crate::meeting::microphone_muted();
    crate::meeting::set_microphone_muted(next);
    capsule.send(ControllerCommand::SetMicrophoneMuted(next));
    capsule.stir(tx);
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::rune_ui::meeting_capsules::Recording;

    fn noticed() -> Recording {
        Recording {
            id: "noticed".into(),
            title: "Design sync".into(),
            started: Instant::now(),
            automatic: true,
            warning: None,
        }
    }

    /// The open pill with its notice and foot, and a radar alert card beside
    /// it, fit the window with every switch lab on (#4161).
    #[test]
    fn the_open_pill_and_a_radar_card_fit_with_every_switch_on() {
        let noticed = noticed();
        for (pause, mute, radar) in [
            (true, true, true),
            (true, false, true),
            (true, true, false),
            (false, false, true),
        ] {
            let switches = room(pause, mute, radar);
            let open = super::super::panel::open_window_with(
                Some(&noticed),
                super::super::panel::LINK_FOOT,
                switches,
            );
            let card = if radar {
                super::super::radar::WINDOW_EXTRA
            } else {
                0.
            };
            let window = fixed_window_for(switches, radar);
            assert!(open.1 + card <= window.1, "{pause} {mute} {radar}");
            assert_eq!(window.0, RECORDING_WINDOW.0);
        }
    }

    /// With the switch labs off, the window is the one it always was.
    #[test]
    fn the_window_is_unchanged_with_the_switch_labs_off() {
        assert_eq!(
            fixed_window_for(room(false, false, false), false),
            RECORDING_WINDOW
        );
        assert_eq!(
            fixed_window_for(room(false, false, true), true),
            RECORDING_WINDOW
        );
    }
}
