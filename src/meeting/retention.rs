//! Meeting retention: how long finished meetings, and separately their WAV
//! tracks, are kept before moving to the Trash.

use std::path::Path;

use color_eyre::eyre::{Result, eyre};

use super::{
    FINAL_PENDING_FILE, MeetingManifest, MeetingStatus, final_transcript_exists, list_all,
    meeting_is_active, notes_in_progress, now_ms, pending_final_transcripts, read_manifest, root,
    write_manifest,
};
use crate::app_settings::MeetingRetention;

/// Every meeting whose final transcript is still owed: one with a
/// `final.pending` marker, or one the launch recovery will finish while it
/// can actually run. With Meetings off or no installed model, unfinished
/// meetings expire like any other.
fn awaiting_final_transcript(meetings: &[MeetingManifest]) -> Vec<String> {
    let mut ids = pending_final_transcripts();
    if super::recovery::can_recover() {
        ids.extend(super::recovery::stranded_among(meetings));
    }
    ids.sort();
    ids.dedup();
    ids
}

/// User-facing readers omit expired meetings even before the Trash sweep.
pub fn list() -> Result<Vec<MeetingManifest>> {
    let chosen = crate::app_settings::meeting_retention();
    let now = now_ms();
    let meetings = list_all()?;
    let pending = awaiting_final_transcript(&meetings);
    Ok(meetings
        .into_iter()
        .filter(|meeting| {
            readable(
                meeting,
                meeting.status,
                pending.contains(&meeting.id),
                chosen,
                now,
            )
        })
        .collect())
}

/// How long `manifest` is kept: the retention the user chose, else
/// [`MeetingRetention::DEFAULT`] for meetings recorded since it began, and
/// older meetings for good.
///
/// HexS keeps no meeting for good: an older meeting (one copied over from
/// Hex) keeps a year, and a saved Hex `forever` acts as a year too.
pub fn retention_for(
    manifest: &MeetingManifest,
    chosen: Option<MeetingRetention>,
) -> MeetingRetention {
    chosen
        .unwrap_or(if manifest.retention_applies {
            MeetingRetention::DEFAULT
        } else {
            MeetingRetention::Year
        })
        .offered()
}

/// Read admission and retention share the same pending-final exception.
/// A retained draft must remain readable while its final pass waits or fails.
pub(super) fn readable(
    manifest: &MeetingManifest,
    status: MeetingStatus,
    pending_final: bool,
    chosen: Option<MeetingRetention>,
    now_ms: u64,
) -> bool {
    pending_final
        || status.is_active()
        || retention_for(manifest, chosen)
            .max_age_ms()
            .is_none_or(|max_age_ms| {
                let ended = manifest.ended_at_ms.unwrap_or(manifest.created_at_ms);
                now_ms.saturating_sub(ended) <= max_age_ms
            })
}

/// Deletes every expired meeting for good: its recording folder, its
/// exported Markdown, and its notes file, so nothing outlives the retention
/// (HexS; Hex moved only the folder to the Trash). One that is recording,
/// transcribing, writing notes, or waiting for its final transcript stays
/// for a later pass. Returns how many were deleted.
pub fn expire(chosen: Option<MeetingRetention>) -> Result<usize> {
    let meetings = list_all()?;
    let pending = awaiting_final_transcript(&meetings);
    let root = root()?;
    let mut moved = 0;
    for id in expired_meetings(&meetings, chosen, &pending, now_ms()) {
        match super::delete::delete_meeting(&root.join(id), remove_for_good) {
            Ok(_) => {
                moved += 1;
                tracing::info!(meeting = id, "deleted an expired meeting");
            }
            Err(error) => {
                tracing::info!(%error, meeting = id, "kept an expired meeting for now");
            }
        }
    }
    Ok(moved)
}

/// The expired meetings in `meetings`, leaving out `pending` ones.
pub(super) fn expired_meetings<'a>(
    meetings: &'a [MeetingManifest],
    chosen: Option<MeetingRetention>,
    pending: &[String],
    now_ms: u64,
) -> Vec<&'a str> {
    meetings
        .iter()
        .filter(|meeting| {
            !readable(
                meeting,
                meeting.status,
                pending.contains(&meeting.id),
                chosen,
                now_ms,
            )
        })
        .map(|meeting| meeting.id.as_str())
        .collect()
}

/// Deletes the WAV tracks of every finished meeting for good, keeping its
/// transcript, notes, summary, and exported Markdown: HexS keeps a meeting's
/// audio only until its final transcript is written, whatever Keep audio
/// said in Hex. One that is not Complete, has a pending or missing final
/// transcript, is recording, or is writing notes stays for a later pass.
/// Returns how many lost audio.
pub fn expire_audio(_chosen: Option<MeetingRetention>) -> Result<usize> {
    let meetings = list_all()?;
    let pending = awaiting_final_transcript(&meetings);
    let root = root()?;
    let mut removed = 0;
    for id in finished_with_audio(&meetings, &pending) {
        match trash_audio_tracks(&root.join(id), notes_in_progress, remove_for_good) {
            Ok(()) => {
                removed += 1;
                tracing::info!(meeting = id, "deleted a finished meeting's audio");
            }
            Err(error) => {
                tracing::info!(%error, meeting = id, "kept a finished meeting's audio for now");
            }
        }
    }
    Ok(removed)
}

/// Deletes the audio of meeting `id` right after its final transcript is
/// written, so HexS keeps the text alone. Anything that keeps it for now (its
/// notes still being written) leaves it to the hourly sweep,
/// [`expire_audio`].
pub fn delete_finished_audio(id: &str) {
    let result = root()
        .and_then(|root| trash_audio_tracks(&root.join(id), notes_in_progress, remove_for_good));
    match result {
        Ok(()) => tracing::info!(meeting = id, "deleted the finished meeting's audio"),
        Err(error) => {
            tracing::info!(%error, meeting = id, "kept the finished meeting's audio for the sweep")
        }
    }
}

/// The Complete meetings in `meetings` that still hold audio, leaving out
/// `pending` ones.
pub(super) fn finished_with_audio<'a>(
    meetings: &'a [MeetingManifest],
    pending: &[String],
) -> Vec<&'a str> {
    meetings
        .iter()
        .filter(|meeting| !pending.contains(&meeting.id))
        .filter(|meeting| {
            meeting.status == MeetingStatus::Complete && meeting.audio_removed_at_ms.is_none()
        })
        .map(|meeting| meeting.id.as_str())
        .collect()
}

/// Deletes `path` for good: a folder with everything in it, or a file.
/// HexS's retention deletes rather than moving to the Trash, where expired
/// meetings would otherwise stay until the Trash is emptied.
pub(super) fn remove_for_good(path: &Path) -> Result<()> {
    if path.is_dir() {
        std::fs::remove_dir_all(path)?;
    } else {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

/// Moves only a finished meeting's WAV tracks to the Trash and records it in
/// the manifest; its text and Markdown stay.
pub(super) fn trash_audio_tracks(
    directory: &Path,
    notes_busy: impl Fn(&str) -> bool,
    mut move_to_trash: impl FnMut(&Path) -> Result<()>,
) -> Result<()> {
    let manifest = read_manifest(directory)?;
    if manifest.status != MeetingStatus::Complete {
        return Err(eyre!("the meeting is not finished"));
    }
    if directory.join(FINAL_PENDING_FILE).exists() {
        return Err(eyre!("its final transcript is still pending"));
    }
    // The WAVs are the only way to rebuild a transcript that went missing.
    if !final_transcript_exists(directory) {
        return Err(eyre!("its final transcript is missing"));
    }
    if meeting_is_active(directory) != Some(false) {
        return Err(eyre!("the meeting is recording"));
    }
    if notes_busy(&manifest.id) {
        return Err(eyre!("its notes are being written"));
    }
    if manifest.audio_removed_at_ms.is_some() {
        return Ok(());
    }
    for file in [&manifest.system.file, &manifest.microphone.file] {
        let path = directory.join(file);
        if path.exists() {
            move_to_trash(&path)?;
        }
    }
    // Re-read so concurrent manifest updates are not lost.
    let mut manifest = read_manifest(directory)?;
    manifest.audio_removed_at_ms = Some(now_ms());
    write_manifest(directory, &manifest)
}
