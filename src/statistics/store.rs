//! Labs › Statistics' file: one JSON line per finished dictation in
//! `statistics.ndjson` beside `settings.json`, readable only by its owner.
//!
//! The file is bounded: once it grows past [`MAX_FILE_BYTES`] it is
//! rewritten with its newest [`MAX_RECORDS`] lines. Each line is a
//! [`Record`]: a day, an hour, a word count, seconds, and an application's
//! file name, never text. Writing never delays a paste: [`note`] hands the
//! line to a short-lived thread.

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use super::Record;

const FILE_NAME: &str = "statistics.ndjson";
/// How many dictations the file keeps, newest last.
pub const MAX_RECORDS: usize = 50_000;
/// Past this the file is cut back to [`MAX_RECORDS`]; a record is ~80 bytes.
const MAX_FILE_BYTES: u64 = 6 * 1024 * 1024;
/// A file larger than this is never read whole (a foreign or damaged file).
const MAX_READ_BYTES: u64 = 4 * MAX_FILE_BYTES;

/// One writer at a time, so a compaction never races an append.
static WRITER: Mutex<()> = Mutex::new(());

/// The statistics file in the support folder. Tests never touch it.
pub fn path() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    crate::app_paths::support_dir()
        .ok()
        .map(|dir| dir.join(FILE_NAME))
}

/// Counts one finished dictation while Labs › Statistics is on: its words,
/// recorded time, and the front application's file name. The write runs on
/// its own thread and a failure is only logged.
pub fn note(words: usize, audio_ms: u64, application: Option<&str>) {
    if !crate::labs::statistics() {
        return;
    }
    let Some(path) = path() else {
        return;
    };
    let record = Record::new(
        chrono::Utc::now(),
        words,
        audio_ms as f64 / 1000.0,
        application,
    );
    let spawned = std::thread::Builder::new()
        .name("hex-statistics".into())
        .spawn(move || {
            if let Err(error) = append(&path, &record) {
                tracing::warn!(%error, "could not record dictation statistics");
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "could not start the statistics writer");
    }
}

/// Appends `record` to `path`, cutting the file back once it is too large.
pub fn append(path: &Path, record: &Record) -> io::Result<()> {
    let _guard = WRITER
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(parent) = path.parent() {
        crate::app_paths::create_private_dir(parent)?;
    }
    let mut line = serde_json::to_vec(record).map_err(io::Error::other)?;
    line.push(b'\n');
    let mut file = crate::app_paths::open_private_append(path)?;
    file.write_all(&line)?;
    let size = file.metadata()?.len();
    drop(file);
    if size > MAX_FILE_BYTES {
        compact(path, MAX_RECORDS)?;
    }
    Ok(())
}

/// Rewrites `path` with only its newest `keep` readable records.
fn compact(path: &Path, keep: usize) -> io::Result<()> {
    let records = read(path)?;
    let start = records.len().saturating_sub(keep);
    let mut contents = Vec::new();
    for record in &records[start..] {
        serde_json::to_writer(&mut contents, record).map_err(io::Error::other)?;
        contents.push(b'\n');
    }
    crate::durable::write_private(path, &contents)
}

/// Every readable record, oldest first; a missing file has none. Lines that
/// don't parse (a cut-off write, a newer format) are skipped.
pub fn read(path: &Path) -> io::Result<Vec<Record>> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let reader = BufReader::new(file.take(MAX_READ_BYTES));
    let mut records = Vec::new();
    for line in reader.split(b'\n') {
        let line = line?;
        if let Ok(record) = serde_json::from_slice::<Record>(&line) {
            records.push(record);
        }
    }
    Ok(records)
}

/// The records in the support folder, or none when it can't be read.
pub fn load() -> Vec<Record> {
    let Some(path) = path() else {
        return Vec::new();
    };
    read(&path).unwrap_or_else(|error| {
        tracing::warn!(%error, "could not read dictation statistics");
        Vec::new()
    })
}

/// When the file last changed and its size, so the pane reloads only then.
pub fn stamp() -> Option<(SystemTime, u64)> {
    let metadata = fs::metadata(path()?).ok()?;
    Some((metadata.modified().ok()?, metadata.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn temp_dir(name: &str) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("hex-statistics-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        directory
    }

    fn record(day: u32, words: usize) -> Record {
        Record {
            day: NaiveDate::from_ymd_opt(2026, 10, day).unwrap(),
            hour: Some(9),
            words,
            seconds: 2.0,
            app: Some("slack".into()),
        }
    }

    #[test]
    fn appends_reads_and_skips_damaged_lines() {
        let path = temp_dir("append").join("hex").join(FILE_NAME);
        assert!(read(&path).unwrap().is_empty(), "a missing file is empty");
        append(&path, &record(1, 3)).unwrap();
        fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all(b"{\"day\":\"2026-10-0\n")
            .unwrap();
        append(&path, &record(2, 5)).unwrap();
        assert_eq!(read(&path).unwrap(), vec![record(1, 3), record(2, 5)]);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "owner-only");
        }
    }

    #[test]
    fn compaction_keeps_the_newest_records() {
        let path = temp_dir("compact").join(FILE_NAME);
        for day in 1..=9 {
            append(&path, &record(day, day as usize)).unwrap();
        }
        compact(&path, 3).unwrap();
        assert_eq!(
            read(&path).unwrap(),
            vec![record(7, 7), record(8, 8), record(9, 9)]
        );
    }

    #[test]
    fn the_file_holds_no_text() {
        let path = temp_dir("no-text").join(FILE_NAME);
        append(&path, &record(1, 3)).unwrap();
        let contents = fs::read_to_string(&path).unwrap();
        assert_eq!(
            contents,
            "{\"day\":\"2026-10-01\",\"hour\":9,\"words\":3,\"seconds\":2.0,\"app\":\"slack\"}\n"
        );
    }
}
