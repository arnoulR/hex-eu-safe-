//! Labs › Statistics pane: the person's dictations by week, month, or all
//! time. The header switches the span; the page shows the headline numbers,
//! the typing speed time saved is measured against, words per day, the apps
//! dictations went to, and the hours they land in. It reads the owner-only
//! records [`crate::statistics::store`] writes; nothing leaves the computer.

use std::time::SystemTime;

use chrono::NaiveDate;
use rune::{Align, El, col, el, row, text};
use rune_kit::Progress;

use super::super::controls::{
    METRICS, Paint, card_surface, page, section, section_with, segmented, setting_row,
};
use super::super::history::heatmap;
use super::super::icons::CHART;
use super::super::list_detail::empty_state;
use super::super::lists::inline_slider;
use super::super::meetings::length;
use super::super::{Pane, Ui, settings_body};
use crate::desktop::i18n::numbers;
use crate::desktop::i18n::{tr, tr_fill, tr_named};
use crate::statistics::{Period, Record, Summary, UNKNOWN_APP, store};

/// The words chart's height and the gap between its bars.
const CHART_HEIGHT: f32 = 64.0;
const BAR_GAP: f32 = 3.0;
/// The most bars the words chart draws before it sums days into weeks, and
/// weeks into months.
const MAX_BARS: usize = 62;
/// How many applications the list names.
const TOP_APPS: usize = 6;
/// An application's dictation count on the trailing edge.
const COUNT_WIDTH: f32 = 40.0;
/// Inside a chart card: the row inset on both sides, 12 above and below.
const CARD_PAD_Y: f32 = 12.0;

/// The pane's records and span, loaded when the file changes.
pub(in crate::rune_ui) struct StatisticsPane {
    pub(in crate::rune_ui) period: Period,
    records: Vec<Record>,
    /// The file's change time and size when `records` were read.
    stamp: Option<(SystemTime, u64)>,
    /// A scene's fixed day and records: never reloaded from disk.
    fixture: Option<NaiveDate>,
    /// The typing speed while its slider drags.
    typing_drag: Option<u32>,
}

impl Default for StatisticsPane {
    fn default() -> Self {
        Self {
            period: Period::Week,
            records: Vec::new(),
            stamp: None,
            fixture: None,
            typing_drag: None,
        }
    }
}

impl StatisticsPane {
    /// A scene's pane: `records` as of `today`, never read from disk.
    pub(in crate::rune_ui) fn fixture(today: NaiveDate, records: Vec<Record>) -> Self {
        Self {
            records,
            fixture: Some(today),
            ..Self::default()
        }
    }

    fn today(&self) -> NaiveDate {
        self.fixture.unwrap_or_else(crate::statistics::today)
    }
}

/// Reads the records again while the pane shows and the file changed.
pub(in crate::rune_ui) fn poll(ui: &mut Ui) -> bool {
    if ui.pane != Pane::Statistics || ui.labs_open || ui.statistics.fixture.is_some() {
        return false;
    }
    let stamp = store::stamp();
    if stamp == ui.statistics.stamp && (stamp.is_some() || !ui.statistics.records.is_empty()) {
        return false;
    }
    ui.statistics.stamp = stamp;
    ui.statistics.records = store::load();
    true
}

fn period_label(period: Period) -> &'static str {
    match period {
        Period::Week => tr("Week"),
        Period::Month => tr("Month"),
        Period::Total => tr("All time"),
    }
}

fn period_description(period: Period) -> &'static str {
    match period {
        Period::Week => tr("Last 7 days, including today"),
        Period::Month => tr("Last 30 days, including today"),
        Period::Total => tr("All recorded activity"),
    }
}

/// Week, Month, or All time, beside the pane's title.
pub(in crate::rune_ui) fn view_switch(ui: &Ui, p: Paint) -> Option<El> {
    if ui.statistics.records.is_empty() {
        return None;
    }
    let labels = Period::ALL.map(period_label);
    let selected = Period::ALL
        .iter()
        .position(|period| *period == ui.statistics.period)
        .unwrap_or_default();
    Some(
        segmented(
            p,
            "statistics-period",
            &labels,
            selected,
            |ui: &mut Ui, index| {
                if let Some(period) = Period::ALL.get(index) {
                    ui.statistics.period = *period;
                }
            },
        )
        .label(tr("Period")),
    )
}

pub(in crate::rune_ui) fn pane(ui: &Ui, p: Paint) -> El {
    let state = &ui.statistics;
    if state.records.is_empty() {
        return empty_state(
            p,
            "statistics-empty",
            &CHART,
            tr("No dictations yet"),
            Some(tr("Each dictation History keeps adds to your statistics")),
        );
    }
    let summary = Summary::new(&state.records, state.period, state.today());
    let typing_wpm = state
        .typing_drag
        .unwrap_or_else(|| crate::app_settings::clamp_typing_wpm(ui.settings.typing_wpm));
    let mut content = page(p, "statistics-content")
        .child(tiles(p, &summary, typing_wpm))
        .child(typing_speed(p, typing_wpm));
    if let Some(words) = words_chart(p, &summary) {
        content = content.child(words);
    }
    if let Some(apps) = top_apps(p, &summary) {
        content = content.child(apps);
    }
    let hours = summary.hours.map(|count| count as u64);
    if let Some(chart) = heatmap::hours(p, &hours, None) {
        content = content.child(section(
            p,
            "statistics-hours",
            tr("Dictations by hour"),
            vec![padded(chart)],
        ));
    }
    settings_body(p, "statistics-scroll", content)
}

/// A chart inside its card, on the rows' inset.
fn padded(content: El) -> El {
    col()
        .key("chart")
        .px(METRICS.row_px)
        .py(CARD_PAD_Y)
        .child(content)
}

/// `12 %` with its sign, `+12 %` or `−25 %`.
fn signed_percent(percent: f64) -> String {
    let rounded = percent.round() as i64;
    match rounded {
        0 => "±0 %".to_owned(),
        1.. => format!("+{rounded} %"),
        _ => format!("−{} %", rounded.unsigned_abs()),
    }
}

/// `0 min`, `42 min`, or `1 h 05 min`.
fn minutes(minutes: f64) -> String {
    if minutes < 1.0 {
        tr_fill("{} min", "0")
    } else {
        length((minutes * 60_000.0) as u64)
    }
}

/// The six headline numbers, two rows of three tiles.
fn tiles(p: Paint, summary: &Summary, typing_wpm: u32) -> El {
    let change = summary.words_change_percent().map(|percent| {
        let percent = signed_percent(percent);
        match summary.period {
            Period::Month => tr_fill("{} vs. previous 30 days", &percent),
            _ => tr_fill("{} vs. previous 7 days", &percent),
        }
    });
    let wpm = summary.wpm();
    let wpm = if wpm > 0.0 {
        numbers::grouped(wpm.round() as u64)
    } else {
        "–".to_owned()
    };
    let streak_note = summary
        .streak_at_risk
        .then(|| tr("Dictate today to keep your streak").to_owned());
    let items: [(&str, String, &str, Option<String>); 6] = [
        (
            "words",
            numbers::grouped(summary.words as u64),
            tr("Words"),
            change,
        ),
        (
            "dictations",
            numbers::grouped(summary.dictations as u64),
            tr("Dictations"),
            None,
        ),
        ("wpm", wpm, tr("Words per minute"), None),
        (
            "time-saved",
            minutes(summary.saved_minutes(f64::from(typing_wpm))),
            tr("Time saved"),
            None,
        ),
        (
            "streak",
            numbers::grouped(summary.current_streak as u64),
            tr("Daily streak"),
            streak_note,
        ),
        (
            "longest-streak",
            numbers::grouped(summary.longest_streak as u64),
            tr("Longest streak"),
            None,
        ),
    ];
    col()
        .key("statistics-tiles")
        .w_full()
        .gap(8.0)
        .children(items.chunks(3).enumerate().map(|(index, chunk)| {
            chunk.iter().fold(
                row().key(format!("tiles-row-{index}")).w_full().gap(8.0),
                |line, (key, value, label, note)| {
                    line.child(tile(p, key, value, label, note.as_deref()))
                },
            )
        }))
}

/// One number over its label, and a short note under them when it has one.
fn tile(p: Paint, key: &str, value: &str, label: &str, note: Option<&str>) -> El {
    card_surface(p, &format!("tile-{key}"))
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .px(METRICS.row_px)
        .py(CARD_PAD_Y)
        .gap(2.0)
        .child(
            text(value.to_owned())
                .key("value")
                .font(p.tabular(p.display()))
                .color(p.text())
                .truncate(),
        )
        .child(
            text(label.to_owned())
                .key("label")
                .font(p.k.ty.small)
                .color(p.muted())
                .wrap(),
        )
        .children(note.map(|note| {
            text(note.to_owned())
                .key("note")
                .font(p.meta())
                .color(p.muted())
                .wrap()
        }))
}

/// The typing speed time saved is measured against, saved as `typing_wpm`.
fn typing_speed(p: Paint, typing_wpm: u32) -> El {
    use crate::app_settings::{MAX_TYPING_WPM, MIN_TYPING_WPM};
    let range = (MAX_TYPING_WPM - MIN_TYPING_WPM) as f32;
    let value = (typing_wpm - MIN_TYPING_WPM) as f32 / range;
    let slider = inline_slider(
        p,
        "statistics-typing-speed",
        tr("Typing speed"),
        value,
        tr_fill("{} wpm", &typing_wpm.to_string()),
        160.0,
        move |ui: &mut Ui, position: f32, done: bool| {
            let wpm = crate::app_settings::clamp_typing_wpm(
                (MIN_TYPING_WPM as f32 + position.clamp(0.0, 1.0) * range).round() as u32,
            );
            ui.statistics.typing_drag = (!done).then_some(wpm);
            if done {
                ui.update(|settings| settings.typing_wpm = wpm);
            }
        },
    );
    card_surface(p, "statistics-typing").child(setting_row(
        p,
        "typing",
        tr("Typing speed"),
        Some(tr(
            "Time saved compares dictating with typing at this speed",
        )),
        slider,
    ))
}

/// Words per day over the span, today's bar in the accent colour. A long
/// span sums its days into weeks, or into months.
fn words_chart(p: Paint, summary: &Summary) -> Option<El> {
    let daily = summary.daily_words();
    let (size, title) = if daily.len() <= MAX_BARS {
        (1, tr("Words per day"))
    } else if daily.len().div_ceil(7) <= MAX_BARS {
        (7, tr("Words per week"))
    } else {
        (30, tr("Words per month"))
    };
    // Buckets end today, so the last bar is always the current one.
    let mut buckets: Vec<usize> = daily
        .rchunks(size)
        .map(|chunk| chunk.iter().map(|(_, words)| words).sum())
        .collect();
    buckets.reverse();
    let peak = buckets.iter().copied().max().filter(|peak| *peak > 0)?;
    let today = daily.last().map_or(0, |(_, words)| *words);
    let best = summary.best_day().map_or(0, |(_, words)| words);
    let label = tr_named(
        "Words per day: {today} today, {best} on the best day",
        &[
            ("today", &numbers::grouped(today as u64)),
            ("best", &numbers::grouped(best as u64)),
        ],
    );
    let last = buckets.len().saturating_sub(1);
    let bars = buckets.iter().enumerate().fold(
        row()
            .key("bars")
            .role("img")
            .label(label)
            .w_full()
            .h(CHART_HEIGHT)
            .gap(BAR_GAP)
            .items_end(),
        |bars, (index, words)| bars.child(bar(p, index, *words, peak, index == last)),
    );
    let chart = col().key("words").gap(6.0).child(bars).child(
        el().key("axis")
            .w_full()
            .h(p.hair)
            .fill(p.k.c.border_muted)
            .a11y_hidden(),
    );
    let accessory = text(period_description(summary.period))
        .key("span")
        .font(p.meta())
        .color(p.muted());
    Some(section_with(
        p,
        "statistics-words",
        title,
        accessory,
        vec![padded(chart)],
    ))
}

/// One bar: its height against the span's busiest bar.
fn bar(p: Paint, index: usize, words: usize, peak: usize, current: bool) -> El {
    let height = if words == 0 {
        0.0
    } else {
        // Any word is at least a visible sliver.
        ((words as f32 / peak as f32) * CHART_HEIGHT).max(2.0)
    };
    el().key(format!("bar-{index}"))
        .grow(1.0)
        .shrink()
        .h(height)
        .radius(p.k.radius.xs)
        .fill(if current { p.accent() } else { p.faint() })
        .a11y_hidden()
}

/// The applications dictations went to, each bar against the busiest one.
fn top_apps(p: Paint, summary: &Summary) -> Option<El> {
    let apps = summary.apps_sorted();
    let top = apps.first()?.1.dictations;
    if top == 0 {
        return None;
    }
    let rows = apps.iter().take(TOP_APPS).enumerate().fold(
        col().key("apps").w_full().gap(10.0),
        |rows, (index, (name, totals))| {
            let name = if *name == UNKNOWN_APP {
                tr("Unknown")
            } else {
                name
            };
            rows.child(
                row()
                    .key(format!("app-{index}"))
                    .w_full()
                    .gap(12.0)
                    .center_y()
                    .child(
                        text(name.to_owned())
                            .key("name")
                            .font(p.row_title())
                            .color(p.text())
                            .w(METRICS.fact_label_w)
                            .truncate(),
                    )
                    .child(
                        Progress::new(Some(totals.dictations as f32 / top as f32))
                            .build(p.k)
                            .grow(1.0)
                            .a11y_hidden(),
                    )
                    .child(
                        text(numbers::grouped(totals.dictations as u64))
                            .key("count")
                            .font(p.tabular(p.k.ty.small))
                            .color(p.muted())
                            .w(COUNT_WIDTH)
                            .align(Align::End),
                    ),
            )
        },
    );
    Some(section(
        p,
        "statistics-apps",
        tr("Top apps"),
        vec![padded(rows)],
    ))
}

/// The `statistics` scene: five weeks of dictations across a handful of
/// apps, as of a fixed day; `empty` shows the pane before any dictation.
pub(in crate::rune_ui) fn scene(ui: &mut Ui, base: Ui, empty: bool) {
    use chrono::Days;
    *ui = base;
    ui.settings.labs.statistics = true;
    crate::labs::apply(&ui.settings.labs);
    let today = NaiveDate::from_ymd_opt(2026, 10, 14).expect("a date");
    const APPS: [Option<&str>; 6] = [
        Some("slack"),
        Some("microsoft word"),
        Some("slack"),
        Some("google chrome"),
        Some("code"),
        None,
    ];
    let mut records = Vec::new();
    for offset in (0..36_u64).filter(|offset| !empty && offset % 6 != 4) {
        let day = today - Days::new(offset);
        for index in 0..(1 + (offset * 7) % 5) {
            let words = 18 + ((offset * 13 + index * 29) % 70) as usize;
            records.push(Record {
                day,
                hour: Some((8 + (offset + index * 3) % 11) as u8),
                words,
                seconds: words as f64 * 0.5,
                app: APPS[((offset + index) % 6) as usize].map(str::to_owned),
            });
        }
    }
    ui.statistics = StatisticsPane::fixture(today, records);
    ui.pane = Pane::Statistics;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_changes_read_with_their_sign() {
        assert_eq!(signed_percent(12.4), "+12 %");
        assert_eq!(signed_percent(-25.0), "−25 %");
        assert_eq!(signed_percent(0.2), "±0 %");
    }
}
