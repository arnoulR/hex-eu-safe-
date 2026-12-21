//! Labs › Statistics: what each finished dictation adds to the Statistics
//! pane, and the summaries the pane draws.
//!
//! A record holds a calendar day and hour in Berlin time, a word count, the
//! recorded seconds, and the front application's file name, lowercased. It
//! never holds dictated text, audio, a window title, or a full path. Records
//! live owner-only in `statistics.ndjson` in the support folder
//! ([`store`]); nothing is sent anywhere.

use chrono::{DateTime, Days, NaiveDate, Timelike, Utc};
use chrono_tz::{Europe::Berlin, Tz};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub mod store;

/// Every day and hour is counted in German time (CET/CEST).
pub const TIME_ZONE: Tz = Berlin;
/// The typing speed time saved is measured against when none is set.
#[cfg_attr(not(test), allow(dead_code))]
pub const DEFAULT_TYPING_WPM: f64 = 40.;
/// The group of dictations with no known application. The pane shows it
/// translated.
pub const UNKNOWN_APP: &str = "Unknown";

/// Today's date in Berlin time.
pub fn today() -> NaiveDate {
    Utc::now().with_timezone(&TIME_ZONE).date_naive()
}

/// One finished dictation. Deliberately holds no transcript, audio, window
/// title, or full process path.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    /// The calendar day in Berlin time.
    pub day: NaiveDate,
    /// The hour 0–23 in Berlin time; missing from older records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hour: Option<u8>,
    pub words: usize,
    pub seconds: f64,
    /// Only the process's file name, lowercased, such as "winword.exe".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
}

impl Record {
    /// A record at `at` (UTC), with its day and hour in Berlin time. A path
    /// given as `app` is cut to its file name.
    pub fn new(at: DateTime<Utc>, words: usize, seconds: f64, app: Option<&str>) -> Self {
        let local = at.with_timezone(&TIME_ZONE);
        Self {
            day: local.date_naive(),
            hour: Some(local.hour() as u8),
            words,
            seconds: clean_seconds(seconds),
            app: app.map(normalize_app).filter(|app| !app.is_empty()),
        }
    }
}

/// The file name without its folders or surrounding space, lowercased.
pub fn normalize_app(app: &str) -> String {
    app.rsplit(['\\', '/'])
        .next()
        .unwrap_or(app)
        .trim()
        .to_lowercase()
}

/// A readable name: "winword.exe" → "Word", "slack.exe" → "Slack",
/// "google chrome" → "Chrome". Dictations without an application read
/// [`UNKNOWN_APP`].
pub fn app_display_name(app: Option<&str>) -> String {
    let Some(app) = app else {
        return UNKNOWN_APP.into();
    };
    let lower = normalize_app(app);
    let stem = lower
        .strip_suffix(".exe")
        .or_else(|| lower.strip_suffix(".app"))
        .unwrap_or(&lower);
    let known = match stem {
        "winword" | "microsoft word" => "Word",
        "excel" | "microsoft excel" => "Excel",
        "powerpnt" | "microsoft powerpoint" => "PowerPoint",
        "onenote" | "microsoft onenote" => "OneNote",
        "outlook" | "olk" | "microsoft outlook" => "Outlook",
        "ms-teams" | "teams" | "microsoft teams" => "Teams",
        "msedge" | "microsoft edge" => "Edge",
        "chrome" | "google chrome" => "Chrome",
        "firefox" => "Firefox",
        "code" | "visual studio code" => "VS Code",
        "notepad" => "Editor",
        "explorer" => "Explorer",
        "textedit" => "TextEdit",
        "iterm2" => "iTerm2",
        _ => "",
    };
    if !known.is_empty() {
        return known.into();
    }
    let words: Vec<String> = stem
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        })
        .collect();
    if words.is_empty() {
        UNKNOWN_APP.into()
    } else {
        words.join(" ")
    }
}

fn clean_seconds(seconds: f64) -> f64 {
    if seconds.is_finite() {
        seconds.max(0.)
    } else {
        0.
    }
}

/// The span the pane summarizes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Period {
    Week,
    Month,
    #[default]
    Total,
}

impl Period {
    pub const ALL: [Period; 3] = [Period::Week, Period::Month, Period::Total];

    /// The number of days in the span; `None` for all time.
    pub fn length_days(self) -> Option<u64> {
        match self {
            Self::Week => Some(7),
            Self::Month => Some(30),
            Self::Total => None,
        }
    }

    /// The span's first day (rolling, today included).
    pub fn start(self, today: NaiveDate) -> Option<NaiveDate> {
        today.checked_sub_days(Days::new(self.length_days()? - 1))
    }

    /// The equally long span right before, as inclusive (start, end).
    pub fn previous(self, today: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
        let end = self.start(today)?.pred_opt()?;
        let start = end.checked_sub_days(Days::new(self.length_days()? - 1))?;
        Some((start, end))
    }
}

/// Sums for a span or one application.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Totals {
    pub dictations: usize,
    pub words: usize,
    pub seconds: f64,
}

impl Totals {
    fn add(&mut self, record: &Record) {
        self.dictations += 1;
        self.words += record.words;
        self.seconds += clean_seconds(record.seconds);
    }
}

#[derive(Default)]
pub struct Summary {
    pub period: Period,
    pub today: NaiveDate,
    pub dictations: usize,
    pub words: usize,
    pub seconds: f64,
    pub active_days: usize,
    /// Streaks always count every record, whatever the span.
    pub current_streak: usize,
    pub longest_streak: usize,
    /// No dictation yet today: the streak lives only through yesterday.
    pub streak_at_risk: bool,
    /// Grouped by display name; no application groups under [`UNKNOWN_APP`].
    pub apps: BTreeMap<String, Totals>,
    /// Words per active day. Charts use [`Summary::daily_words`].
    pub days: BTreeMap<NaiveDate, usize>,
    /// Dictations by hour (Berlin time), index 0–23.
    pub hours: [usize; 24],
    /// The equally long span before; `None` for all time.
    pub previous: Option<Totals>,
}

impl Summary {
    pub fn new(records: &[Record], period: Period, today: NaiveDate) -> Self {
        let mut result = Self {
            period,
            today,
            ..Self::default()
        };
        let start = period.start(today);
        let previous_range = period.previous(today);
        let mut previous = Totals::default();
        let mut all_days = BTreeSet::new();

        for record in records.iter().filter(|r| r.day <= today) {
            all_days.insert(record.day);
            if let Some((from, to)) = previous_range
                && record.day >= from
                && record.day <= to
            {
                previous.add(record);
            }
            if start.is_some_and(|s| record.day < s) {
                continue;
            }
            result.dictations += 1;
            result.words += record.words;
            result.seconds += clean_seconds(record.seconds);
            *result.days.entry(record.day).or_default() += record.words;
            result
                .apps
                .entry(app_display_name(record.app.as_deref()))
                .or_default()
                .add(record);
            if let Some(hour) = record.hour.filter(|h| *h < 24) {
                result.hours[hour as usize] += 1;
            }
        }
        result.active_days = result.days.len();
        result.previous = previous_range.map(|_| previous);

        let mut last: Option<NaiveDate> = None;
        let mut streak = 0;
        for day in &all_days {
            streak = if last.is_some_and(|p| p.succ_opt() == Some(*day)) {
                streak + 1
            } else {
                1
            };
            result.longest_streak = result.longest_streak.max(streak);
            last = Some(*day);
        }
        let mut day = if all_days.contains(&today) {
            Some(today)
        } else {
            today.pred_opt()
        };
        while let Some(d) = day.filter(|d| all_days.contains(d)) {
            result.current_streak += 1;
            day = d.pred_opt();
        }
        result.streak_at_risk = result.current_streak > 0 && !all_days.contains(&today);
        result
    }

    pub fn wpm(&self) -> f64 {
        if self.seconds > 0. {
            self.words as f64 * 60. / self.seconds
        } else {
            0.
        }
    }

    /// Minutes saved against typing at `typing_wpm` words per minute.
    pub fn saved_minutes(&self, typing_wpm: f64) -> f64 {
        if typing_wpm.is_nan() || typing_wpm <= 0. {
            return 0.;
        }
        (self.words as f64 / typing_wpm - self.seconds / 60.).max(0.)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn avg_words_per_dictation(&self) -> f64 {
        if self.dictations > 0 {
            self.words as f64 / self.dictations as f64
        } else {
            0.
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn avg_seconds_per_dictation(&self) -> f64 {
        if self.dictations > 0 {
            self.seconds / self.dictations as f64
        } else {
            0.
        }
    }

    /// The day with the most words; the later day on a tie.
    pub fn best_day(&self) -> Option<(NaiveDate, usize)> {
        self.days
            .iter()
            .max_by_key(|(day, words)| (**words, **day))
            .map(|(d, w)| (*d, *w))
    }

    /// Applications by dictations, most first, then alphabetically.
    pub fn apps_sorted(&self) -> Vec<(&str, &Totals)> {
        let mut apps: Vec<_> = self.apps.iter().map(|(n, t)| (n.as_str(), t)).collect();
        apps.sort_by(|a, b| b.1.dictations.cmp(&a.1.dictations).then(a.0.cmp(b.0)));
        apps
    }

    /// Words per day without gaps (0 on a day without a dictation), from the
    /// span's start (for all time, the first active day) through today.
    pub fn daily_words(&self) -> Vec<(NaiveDate, usize)> {
        let Some(first) = self
            .period
            .start(self.today)
            .or_else(|| self.days.keys().next().copied())
        else {
            return Vec::new();
        };
        first
            .iter_days()
            .take_while(|d| *d <= self.today)
            .map(|d| (d, self.days.get(&d).copied().unwrap_or(0)))
            .collect()
    }

    /// The change in words against the span before, in percent. `None` for
    /// all time or when the span before was empty.
    pub fn words_change_percent(&self) -> Option<f64> {
        change_percent(self.words as f64, self.previous?.words as f64)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn dictations_change_percent(&self) -> Option<f64> {
        change_percent(self.dictations as f64, self.previous?.dictations as f64)
    }
}

fn change_percent(current: f64, previous: f64) -> Option<f64> {
    (previous > 0.).then(|| (current - previous) / previous * 100.)
}

#[cfg(test)]
mod tests;
