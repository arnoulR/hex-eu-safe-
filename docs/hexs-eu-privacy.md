# HexS: what makes this fork safer under EU data protection law

HexS is a fork of Hex. It changes how meetings are recorded, kept and deleted, and it trims the
model catalog, so that using it at work in the EU is easier to defend under the GDPR and under
national laws such as Germany's § 201 StGB.

This page lists every change, says why it helps, and says where it stops helping.

> **This is not legal advice.** The changes make lawful use easier. They do not make any
> particular use lawful. Ask your data protection officer (DSB/DPO) to approve how you use HexS,
> and keep their approval with your records of processing (Art. 30 GDPR).

## The problem with recording meetings

Hex records meetings outside the call app. It takes your microphone, and the other participants
through the computer's audio output. Nobody else in the call sees a bot join, and nothing shows
up in their window. Upstream Hex also kept both audio tracks as WAV files next to the transcript,
and by default kept them until you deleted them.

That raises four issues:

1. **Recording the spoken word.** In Germany, recording someone's non-public spoken words without
   their consent is a crime (§ 201 StGB). Telling people is not enough. They have to agree.
2. **Transparency** (Art. 13 GDPR). People must know who processes their data, what is processed,
   why, and for how long. Ideally they know this *before* it happens.
3. **Data minimisation and storage limitation** (Art. 5(1)(c) and (e) GDPR). Keep only what you
   need, and only for as long as you need it. Raw voice audio is more than a transcript needs.
   It can also count as biometric data (Art. 9 GDPR) once it is used to identify speakers.
4. **Right to object and erasure** (Art. 17 and 21 GDPR). Someone who says no must be able to
   stop the processing. What was already recorded of them must go.

## What HexS changes

### 1. Others are left out until everyone agrees (consent gate)

**What it does.** Every meeting recording starts with **only your microphone**. The call's audio
(the other participants) is replaced with exact silence before it reaches the disk or the
transcriber. The recording capsule shows *Only your voice until everyone agrees* in the warning
colour. Once you have asked, and everyone has agreed, press **Everyone agreed**. Only then does
HexS start hearing the others.

**Why it helps.** The default is the lawful one. Under § 201 StGB, recording others without
consent is the problem, and HexS does not do it unless you take an explicit step. Your own voice
is yours to record.

**Limits.** HexS cannot ask the others for you or check their answer. *Everyone agreed* is your
statement that you asked and nobody objected. Ask out loud at the start, or use the chat notice
(item 3), so the agreement is visible to everyone.

Code: `src/meeting/consent.rs`, `src/meeting/pause.rs` (`silences`), `src/meeting/capture.rs`.

### 2. "Someone objects" removes the others

**What it does.** After *Everyone agreed*, the capsule offers **Someone objects**. Pressing it:

- silences the call's audio again, for the rest of the meeting. An objection is final, and a
  later *agreed* cannot undo it;
- overwrites everything already recorded on the call's track with silence once the recording
  stops;
- throws away the live transcript and builds the final transcript again from the silenced
  tracks, so none of the others' words are kept;
- notes the objection in the meeting's record and in its exported Markdown.

**Why it helps.** This puts the right to object (Art. 21) and erasure (Art. 17) into practice
during the meeting. Nobody has to send a request afterwards.

**Limits.** It applies to the whole call track, not one person. HexS hears the call as a single
mixed stream, so it cannot remove one speaker and keep the rest.

### 3. Notices: before the meeting and in the chat

**Invitation notice (Meetings › Invitation notice › Copy).** This copies a short notice to paste
into a calendar invitation. It says that you plan to transcribe the meeting locally with HexS,
that only text is kept, for how long, and how to object. It starts with the marker `[HexS]`.
When the meeting's calendar event contains that marker in its title, location or notes, HexS
knows the meeting was announced:

- the capsule says *Announced in the invite · ask everyone*, because an announcement is not
  agreement;
- the exported Markdown records *Notice: announced in the calendar invitation*.

**Chat notice (recording capsule › Copy notice for the chat).** This copies a short note to paste
into the call's chat at the start. It says that you are transcribing locally, that only text is
kept, the retention period, and that nobody else is recorded unless everyone agrees.

**Why it helps.** Both notices meet the information duty of Art. 13. The invitation notice
informs people *before* the meeting, which is the strongest form. The chat notice leaves a
written, time-stamped trace inside the call itself.

**Limits.** The texts are short and cover the basics. Your organisation may need to add who the
controller is, the purpose, and a link to its privacy notice. The marker is detected only when
the calendar is connected (Meetings › Calendar).

Code: `src/meeting/consent.rs` (`INVITATION_MARKER`, `announces`), `src/calendar.rs`
(`CalendarMeeting::announced`), `src/rune_ui/platform_settings.rs` (`invitation_notice`),
`src/rune_ui/meeting_capsules/recording_switches.rs` (`chat_notice`).

### 4. A consent record in every transcript

Each meeting keeps who agreed or objected, and when, in its manifest (`consent`). The exported
Markdown lists it under the meeting's details, for example:

```
- **Notice:** announced in the calendar invitation
- **Consent:** everyone agreed at 10:03 (confirmed by the person recording)
- **Objection:** at 10:41; the other participants were removed from this transcript
```

A recording where nobody pressed *Everyone agreed* says *Consent: not confirmed; only the
microphone was transcribed*.

**Why it helps.** Accountability (Art. 5(2) GDPR). You can show when and how consent was
obtained, and the record travels with the transcript.

### 5. No audio is kept, only the transcript

**What it does.** HexS deletes a meeting's WAV tracks as soon as its final transcript is written.
If something still needs them at that moment, for example meeting notes being written, an hourly
sweep deletes them shortly after. The separate *Keep audio* setting from upstream Hex is gone.

**Why it helps.** This is data minimisation (Art. 5(1)(c)). A transcript is enough for the
purpose. Raw voice is more sensitive (it can identify a person by voice), and it would hold the
others' voices even after the text was edited.

**Limits.**

- While a meeting is recording, and until its final transcript is written, the audio sits
  on disk temporarily. The final transcript is more accurate when made from the whole recording,
  and a crash or quit can then resume it at the next launch.
- Without audio, a meeting cannot be transcribed again with another model or language, and
  speakers cannot be re-identified later.
- Labs › Keep recordings (for dictation) is a separate, explicit opt-in, and it is unaffected.

Code: `src/meeting/retention.rs` (`delete_finished_audio`, `expire_audio`),
`src/meeting/watcher.rs`.

### 6. Retention periods of 7 to 365 days, deleted for good

**What it does.** Meetings › Delete meetings after offers **7, 30, 90, 180 or 365 days**. The
default is **90 days**. *Never* and *1 day* are gone. A saved *Never* becomes 365 days, and a
saved *1 day* becomes 7 days (one-time migration, `hexs-meeting-retention`). When a meeting
expires, HexS:

- **deletes it permanently.** It is not moved to the Trash, where it would stay until someone
  empties it;
- **also deletes its exported Markdown transcript and its notes file.** In upstream Hex these
  stayed in your transcript folder for good.

**Why it helps.** Storage limitation (Art. 5(1)(e)). A fixed retention period that you can name
in the invitation and chat notices is what data protection officers usually ask for. Deleting
the exports too means the period really holds. No copy is left behind in a folder that nobody
cleans up.

**Limits.**

- Deletion runs while HexS is running, once an hour. Meetings that expire while it is closed go
  at the next launch.
- Copies you made yourself (pasted into another app, synced by a cloud folder, backed up by
  Time Machine) are outside HexS's reach. If your transcript folder sits in a synced folder,
  that service's retention applies too.
- `hex meetings delete` still moves a meeting to the Trash, so a deletion you start by hand can
  be undone.

Code: `src/app_settings/meetings.rs` (`MeetingRetention`), `src/app_settings.rs`
(`migrate_hexs_retention`), `src/meeting/retention.rs` (`expire`, `remove_for_good`).

### 7. A reduced, local-only model catalog

HexS offers seven speech-to-text models: Parakeet v3, Parakeet Unified English, Cohere
Transcribe 2, Cohere Transcribe 2 Nano, Orukeet, Fluid Speech Pro and Qwen3-ASR 0.6B. Every
other catalog model (including the Whisper family, older Parakeet and Cohere versions, and the
Parakeet Ultra lab) is hidden. Saved selections fall back to an offered model. Your own custom
models still work.

**Why it helps.** Fewer models are easier to assess, document and approve (one entry each in
your records of processing). All of them run locally on your computer. Audio and text are not
sent to any cloud service for transcription.

**Limits.** Models are downloaded once from their public sources (Hugging Face). Only the model
files are downloaded, never your audio.

Code: `src/transcription/definitions.rs` (`hexs_offers`), `src/transcription/models.rs`.

### 8. No automatic updates, and a separate identity

HexS never checks Hex's update server and never installs Hex releases: the in-app updater is a
Cargo feature, `updater`, off by default, so a normal build contains no update checks, release
notes, or `anoma.ly/release` requests (`src/updater_off.rs`), and Settings shows no Update channel
or Check for updates. A saved `updates.channel` is ignored. It runs
under its own name, bundle id (`anomaly.hex.s`), URL scheme (`hexs://`) and data folders
(`…/Application Support/hexs`, `~/.config/hexs`).

**Why it helps.**

- An update from the upstream project cannot silently undo these protections or bring back
  removed models.
- HexS's settings, history and meetings stay apart from any copy of upstream Hex on the same
  computer, so each one's retention applies to its own data only.

**Limits.** You have to update HexS yourself, including for security fixes from upstream.

### 9. Nothing sent to a hosted model behind your back

HexS removes two features that sent content to OpenCode's hosted gateway (`opencode.ai`):

- **Labs › Meeting radar**, which sent the last remote words of a running meeting to a hosted
  model to spot watched names or topics. The lab, its alert card, its Watch terms row and its
  call-audio mute are gone. An old `labs.meeting_radar` or `labs.meeting_radar_terms` in
  `settings.json` loads without error and is ignored.
- **Annotate's Jev routing** (Auto-send with Jev, `hex annotate route --ask-jev`), which sent a
  capture's screen text, speech and open session titles to a hosted model to pick a session.
  Annotate still routes captures with saved rules and local weighing only. An old `jevRouting`
  or `jevApiKey` in Scrawl's config or in `capture.routing` is ignored.

## What HexS does not change

- **It is still your processing.** You (or your employer) remain the controller. HexS is a tool.
  Lawful basis, purpose, and the records of processing are yours to set.
- **Workplace rules.** Recording colleagues can be subject to co-determination by the works
  council (in Germany, § 87(1) No. 6 BetrVG). Agree on it before rolling HexS out to a team.
- **Meeting notes.** Notes written by Apple Intelligence run on the device. Notes written by
  another agent you configure go wherever that agent sends them. Check its terms before use.
- **Dictation.** Dictation (not meetings) works as in Hex: no audio is kept by default, and
  History keeps dictated text for 7 days by default.

## Recommended way to use HexS in meetings

1. Paste the **invitation notice** into the invitation. It includes the `[HexS]` marker.
2. At the start, say that you transcribe locally and ask whether everyone agrees. You can also
   paste the **chat notice**.
3. Press **Everyone agreed** only after nobody has objected.
4. If someone objects, at any point, press **Someone objects**.
5. Choose the shortest retention period that fits your purpose (default 90 days).
