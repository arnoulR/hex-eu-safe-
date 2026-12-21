//! Statistics: the person's dictations by week, month, or all
//! time. The header switches the span; the page shows the headline numbers,
//! words per day, the apps dictations went to, and the hours they land in,
//! each bar with its number. Time saved is measured against typing at
//! [`TYPING_WPM`]. It reads the owner-only
//! records [`crate::statistics::store`] writes; nothing leaves the computer.

use std::time::SystemTime;

use chrono::NaiveDate;
use rune::{Align, El, col, el, row, text};
use rune_kit::Progress;

use super::controls::{METRICS, Paint, card_surface, page, section, section_with, segmented};
use super::icons::CHART;
use super::list_detail::empty_state;
use super::meetings::length;
use super::{Pane, Ui, settings_body};
use crate::desktop::i18n::numbers;
use crate::desktop::i18n::{clock_time, tr, tr_fill, tr_named};
use crate::statistics::{Period, Record, Summary, UNKNOWN_APP, store};

/// The typing speed time saved is measured against: an average typist's.
pub(in crate::rune_ui) const TYPING_WPM: u32 = 60;
/// A chart's bar area, the room over it for the bars' numbers, and the gap
/// between bars.
const CHART_HEIGHT: f32 = 96.0;
const VALUE_HEIGHT: f32 = 18.0;
const BAR_GAP: f32 = 4.0;
/// The most bars a chart labels each of; a longer chart labels only its
/// highest and current bars, and every seventh bar's day.
const MAX_LABELLED_BARS: usize = 24;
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
    pub(in crate::rune_ui) records: Vec<Record>,
    /// The file's change time and size when `records` were read.
    stamp: Option<(SystemTime, u64)>,
    /// A scene's fixed day and records: never reloaded from disk.
    fixture: Option<NaiveDate>,
}

impl Default for StatisticsPane {
    fn default() -> Self {
        Self {
            period: Period::Week,
            records: Vec::new(),
            stamp: None,
            fixture: None,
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
    let mut content = page(p, "statistics-content").child(tiles(p, &summary));
    if let Some(words) = words_chart(p, &summary) {
        content = content.child(words);
    }
    if let Some(apps) = top_apps(p, &summary) {
        content = content.child(apps);
    }
    if let Some(hours) = hours_chart(p, &summary) {
        content = content.child(hours);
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
fn tiles(p: Paint, summary: &Summary) -> El {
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
            minutes(summary.saved_minutes(f64::from(TYPING_WPM))),
            tr("Time saved"),
            Some(tr_fill("vs. typing at {} wpm", &TYPING_WPM.to_string())),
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

/// One bar of a chart: its value, the label under it, and whether it is
/// the bar the chart points out (today, or the busiest hour).
struct Bar {
    value: u64,
    axis: Option<String>,
    current: bool,
}

/// A bar chart whose bars carry their numbers: every bar's value over it
/// when they fit, else only the highest and the current one, and the labels
/// under the axis.
fn bar_chart(p: Paint, key: &str, label: String, bars: &[Bar]) -> Option<El> {
    let peak = bars
        .iter()
        .map(|bar| bar.value)
        .max()
        .filter(|peak| *peak > 0)?;
    let every_value = bars.len() <= MAX_LABELLED_BARS;
    let peak_index = bars.iter().rposition(|bar| bar.value == peak);
    let columns = bars.iter().enumerate().fold(
        row()
            .key("bars")
            .role("img")
            .label(label)
            .w_full()
            .h(CHART_HEIGHT + VALUE_HEIGHT)
            .gap(BAR_GAP)
            .items_end(),
        |columns, (index, bar)| {
            let labelled =
                bar.value > 0 && (every_value || bar.current || Some(index) == peak_index);
            columns.child(column(p, index, bar, peak, labelled))
        },
    );
    let axis_labels = bars.iter().enumerate().fold(
        row().key("axis-labels").w_full().gap(BAR_GAP).a11y_hidden(),
        |labels, (index, bar)| {
            labels.child(
                row()
                    .key(format!("tick-{index}"))
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .justify_center()
                    .children(bar.axis.as_ref().map(|axis| {
                        text(axis.clone())
                            .key("tick")
                            .font(p.tabular(p.meta()))
                            .color(if bar.current { p.text() } else { p.muted() })
                    })),
            )
        },
    );
    Some(
        col()
            .key(key.to_owned())
            .gap(6.0)
            .child(columns)
            .child(
                el().key("axis")
                    .w_full()
                    .h(p.hair)
                    .fill(p.k.c.border_muted)
                    .a11y_hidden(),
            )
            .child(axis_labels),
    )
}

/// One bar under its number, its height against the chart's highest bar.
fn column(p: Paint, index: usize, bar: &Bar, peak: u64, labelled: bool) -> El {
    let height = if bar.value == 0 {
        0.0
    } else {
        // Any value is at least a visible sliver.
        ((bar.value as f32 / peak as f32) * CHART_HEIGHT).max(2.0)
    };
    col()
        .key(format!("bar-{index}"))
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .justify_end()
        .items_center()
        .gap(4.0)
        .a11y_hidden()
        .children(labelled.then(|| {
            text(numbers::grouped(bar.value))
                .key("value")
                .font(p.tabular(p.meta()))
                .color(if bar.current { p.text() } else { p.muted() })
        }))
        .child(
            el().key("fill")
                .w_full()
                .h(height)
                .radius(p.k.radius.xs)
                .fill(if bar.current { p.accent() } else { p.faint() }),
        )
}

/// A day's short name, or "Today".
fn weekday(day: NaiveDate, today: NaiveDate) -> String {
    use chrono::Datelike;
    if day == today {
        return tr("Today").to_owned();
    }
    tr(match day.weekday() {
        chrono::Weekday::Mon => "Mon",
        chrono::Weekday::Tue => "Tue",
        chrono::Weekday::Wed => "Wed",
        chrono::Weekday::Thu => "Thu",
        chrono::Weekday::Fri => "Fri",
        chrono::Weekday::Sat => "Sat",
        chrono::Weekday::Sun => "Sun",
    })
    .to_owned()
}

/// A day as its day and month in numbers, `14.10.`
fn day_month(day: NaiveDate) -> String {
    use chrono::Datelike;
    format!("{}.{}.", day.day(), day.month())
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
    // Buckets end today, so the last bar is always the current one; each is
    // named by its first day.
    let mut buckets: Vec<(NaiveDate, usize)> = daily
        .rchunks(size)
        .filter_map(|chunk| {
            let first = chunk.first()?.0;
            Some((first, chunk.iter().map(|(_, words)| words).sum()))
        })
        .collect();
    buckets.reverse();
    let today = summary.today;
    let count = buckets.len();
    let last = count.saturating_sub(1);
    let bars: Vec<Bar> = buckets
        .iter()
        .enumerate()
        .map(|(index, (day, words))| {
            let axis = if size == 1 && count <= MAX_LABELLED_BARS {
                Some(weekday(*day, today))
            } else if (last - index).is_multiple_of(7) {
                // Every seventh bar back from the current one.
                Some(if index == last && size == 1 {
                    tr("Today").to_owned()
                } else {
                    day_month(*day)
                })
            } else {
                None
            };
            Bar {
                value: *words as u64,
                axis,
                current: index == last,
            }
        })
        .collect();
    let today_words = daily.last().map_or(0, |(_, words)| *words);
    let best = summary.best_day().map_or(0, |(_, words)| words);
    let label = tr_named(
        "Words per day: {today} today, {best} on the best day",
        &[
            ("today", &numbers::grouped(today_words as u64)),
            ("best", &numbers::grouped(best as u64)),
        ],
    );
    let chart = bar_chart(p, "words", label, &bars)?;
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

/// Dictations in each hour of the day, the busiest in the accent colour.
fn hours_chart(p: Paint, summary: &Summary) -> Option<El> {
    let busiest = summary
        .hours
        .iter()
        .enumerate()
        .max_by_key(|(hour, count)| (**count, std::cmp::Reverse(*hour)))
        .filter(|(_, count)| **count > 0)
        .map(|(hour, _)| hour)?;
    let bars: Vec<Bar> = summary
        .hours
        .iter()
        .enumerate()
        .map(|(hour, count)| Bar {
            value: *count as u64,
            axis: (hour % 6 == 0).then(|| clock_time(hour as u32, 0)),
            current: hour == busiest,
        })
        .collect();
    let busiest_at = clock_time(busiest as u32, 0);
    let label = tr_named(
        "Dictations by hour: busiest at {hour}",
        &[("hour", &busiest_at)],
    );
    let chart = bar_chart(p, "hours", label, &bars)?;
    let accessory = text(tr_fill("Busiest at {}", &busiest_at))
        .key("busiest")
        .font(p.meta())
        .color(p.muted());
    Some(section_with(
        p,
        "statistics-hours",
        tr("Dictations by hour"),
        accessory,
        vec![padded(chart)],
    ))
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
