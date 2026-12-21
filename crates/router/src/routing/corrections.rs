//! The local routing log (`routing-decisions.jsonl` in the host's log folder): one line per
//! correction a person made to a route, such as an undo. Nothing here leaves the machine.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::env::log as scrawl_log;

/// Maximum size of `routing-decisions.jsonl` before trimming to its newest half.
const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// One line per correction, across captures: the host's log
/// ([`RouterDirs::log`](crate::RouterDirs)).
pub fn log_path() -> Option<PathBuf> {
    crate::env::get().dirs.log.clone()
}

fn append(line: &Value) {
    if let Err(err) = try_append(line) {
        scrawl_log(format!("routing: couldn't log a correction: {err:#}"));
    }
}

fn try_append(line: &Value) -> Result<()> {
    let Some(path) = log_path() else {
        return Ok(());
    };
    append_capped(&path, line, MAX_LOG_BYTES)
}

fn append_capped(path: &Path, line: &Value, max_bytes: u64) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut file =
        crate::routing::undo::private(std::fs::OpenOptions::new().create(true).append(true))
            .open(path)
            .with_context(|| format!("couldn't open {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    writeln!(file, "{line}")?;
    if file.metadata().map(|m| m.len()).unwrap_or(0) > max_bytes {
        drop(file);
        trim(path, (max_bytes / 2) as usize)?;
    }
    Ok(())
}

fn trim(path: &Path, keep_bytes: usize) -> Result<()> {
    let bytes = std::fs::read(path)?;
    if bytes.len() <= keep_bytes {
        return Ok(());
    }
    let cut = bytes.len().saturating_sub(keep_bytes);
    let start = bytes[cut..]
        .iter()
        .position(|&b| b == b'\n')
        .map_or(cut, |nl| cut + nl + 1);
    let tmp = path.with_extension("jsonl.tmp");
    crate::routing::undo::write_private(&tmp, &bytes[start..])?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// How Kit corrected a route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Not sent after all (Esc or ✕ during the countdown; Hex's cancel).
    Cancel,
    /// Sent somewhere else (a chip, `scrawl send --reroute`, Hex's picker).
    Redirect,
    /// Pasted instead.
    Paste,
    /// Edited before it went.
    Edit,
}

impl Action {
    pub const ALL: [Self; 4] = [Self::Cancel, Self::Redirect, Self::Paste, Self::Edit];

    /// `cancel`, `redirect`, `paste` or `edit`.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.label() == text)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cancel => "cancel",
            Self::Redirect => "redirect",
            Self::Paste => "paste",
            Self::Edit => "edit",
        }
    }
}

/// Checks a correction line against the schema and appends it to the local log.
pub fn write_correction(line: &Value) -> Result<()> {
    check(line)?;
    append(line);
    Ok(())
}

/// The schema check [`write_correction`] makes.
pub fn check(line: &Value) -> Result<()> {
    let text = |key: &str| line.get(key).and_then(Value::as_str);
    if !line.is_object() {
        bail!("a correction is a JSON object");
    }
    if !matches!(text("kind"), Some("capture" | "dictation")) {
        bail!("kind must be capture or dictation");
    }
    // An undo (`scrawl router undo`) is a correction made after the send.
    if !matches!(text("event"), Some("correction" | "undo")) {
        bail!("event must be correction or undo");
    }
    let action = text("action").unwrap_or_default();
    if Action::parse(action).is_none() {
        bail!("action must be cancel, redirect, paste or edit, not {action:?}");
    }
    if ["decision_id", "item_id", "bundle"]
        .iter()
        .all(|key| text(key).is_none_or(str::is_empty))
    {
        bail!("a correction needs a decision_id, an item_id or a bundle");
    }
    if !line.get("time").is_some_and(Value::is_u64) {
        bail!("time must be epoch milliseconds");
    }
    for key in ["from", "to"] {
        match line.get(key) {
            None | Some(Value::Null) => {}
            Some(session) if session.get("id").and_then(Value::as_str).is_some() => {}
            Some(_) => bail!("{key} must be null or {{\"id\", \"title\"}}"),
        }
    }
    if action == "redirect" && line.get("to").is_none_or(Value::is_null) {
        bail!("a redirect needs to");
    }
    Ok(())
}
