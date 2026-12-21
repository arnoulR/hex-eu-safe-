//! Labs › Keep cancelled words: a deliberately cancelled dictation's words
//! still reach History, labeled Cancelled. That is their only destination: no
//! paste worker, context, script, recorder or route is available here.
use crate::history::History;
use crate::transcription::{engine::TranscriptionEngine, speech_detector};
use std::sync::{
    Arc,
    mpsc::{self, SyncSender},
};

/// The lab as the listener holds it. `sync` runs on every listener pass, so
/// the lab applies without a restart, and turning it off drops the writer, so
/// a cancel discards its words again.
pub(super) struct Keeper {
    history: Option<History>,
    engine: Option<Arc<TranscriptionEngine>>,
    writer: Option<Writer>,
    on: bool,
}
impl Keeper {
    pub(super) fn new(history: Option<History>, engine: Option<Arc<TranscriptionEngine>>) -> Self {
        Self {
            history,
            engine,
            writer: None,
            on: false,
        }
    }
    pub(super) fn sync(&mut self, on: bool) {
        self.on = on;
        if !on {
            self.writer = None;
        }
    }
    /// Started on the first deliberate cancel after the lab turns on, and
    /// never while it is off.
    pub(super) fn writer(&mut self) -> Option<&Writer> {
        if !self.on {
            return None;
        }
        if self.writer.is_none() {
            self.writer = Writer::start(self.history.clone()?, self.engine.clone()?);
        }
        self.writer.as_ref()
    }
}

pub(super) struct Writer {
    history: History,
    queue: SyncSender<(u64, Vec<f32>)>,
}
impl Writer {
    fn start(history: History, engine: Arc<TranscriptionEngine>) -> Option<Self> {
        let (queue, rx) = mpsc::sync_channel::<(u64, Vec<f32>)>(2);
        let owner = history.clone();
        std::thread::Builder::new()
            .name("cancelled-words".into())
            .spawn(move || {
                while let Ok((generation, samples)) = rx.recv() {
                    if owner.cancel_generation() != Some(generation)
                        || crate::desktop::process_exit::quitting()
                    {
                        continue;
                    }
                    if let Err(error) = recover(&owner, &engine, generation, samples) {
                        tracing::warn!(%error,"could not recover cancelled words locally");
                    }
                }
            })
            .ok()?;
        Some(Self { history, queue })
    }
    /// Called only for the physical cancel decision of a shortcut recording.
    pub(super) fn cancel(
        &self,
        input: &crate::dictation::audio::DictationAudio,
        at: crate::audio::CaptureInstant,
    ) -> color_eyre::Result<()> {
        let samples = input.cancel_spoken(at)?;
        if !samples.is_empty()
            && let Some(generation) = self.history.cancel_generation()
        {
            let _ = self.queue.try_send((generation, samples));
        }
        Ok(())
    }
}

fn recover(
    owner: &History,
    engine: &TranscriptionEngine,
    generation: u64,
    samples: Vec<f32>,
) -> color_eyre::Result<()> {
    if samples.is_empty()
        || samples.iter().all(|&s| s == 0.)
        || !speech_detector::installed_speech(&samples)
    {
        return Ok(());
    }
    let duration = samples.len() as u64 / 16;
    let transcript = engine
        .foreground(
            samples,
            Box::new(|model, clip| {
                model
                    .active()
                    .ok_or("no local speech model")?
                    .transcribe(clip)
                    .map(crate::transcription::Heard::from)
                    .map_err(|e| e.to_string())
            }),
        )?
        .wait()
        .map_err(|e| color_eyre::eyre::eyre!(e))?;
    owner.keep_cancelled_words(generation, transcript.text, duration)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::{HistoryRetention, HistoryStore, now_ms};
    use crate::transcription::WarmTranscriber;

    #[test]
    fn a_writer_runs_only_while_the_lab_is_on() {
        let root = std::env::temp_dir().join(format!("hex-keeper-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let history = History::new(HistoryStore::open(
            root.join("history.json"),
            HistoryRetention::Day,
            now_ms(),
        ));
        let engine = TranscriptionEngine::start(WarmTranscriber::default()).unwrap();
        let mut keeper = Keeper::new(Some(history), Some(Arc::new(engine)));
        keeper.sync(false);
        assert!(
            keeper.writer().is_none(),
            "off, a cancel discards its words"
        );
        keeper.sync(true);
        assert!(keeper.writer().is_some(), "on, a cancel keeps them");
        keeper.sync(false);
        assert!(keeper.writer().is_none(), "off again without a restart");
        drop(keeper);
        std::fs::remove_dir_all(root).unwrap();
    }
}
