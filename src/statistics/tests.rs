use super::*;
use chrono::TimeZone;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn rec(day: NaiveDate, words: usize, seconds: f64, app: Option<&str>) -> Record {
    Record {
        day,
        hour: Some(10),
        words,
        seconds,
        app: app.map(normalize_app),
    }
}

fn record(day: NaiveDate, words: usize, seconds: f64) -> Record {
    rec(day, words, seconds, Some("notepad.exe"))
}

#[test]
fn periods_weighted_speed_and_streaks() {
    let today = date(2026, 10, 14);
    let records = vec![
        record(today, 120, 60.),
        record(today, 60, 60.),
        record(today - Days::new(1), 120, 60.),
        record(today - Days::new(6), 100, 60.),
        record(today - Days::new(7), 100, 60.),
        record(today - Days::new(29), 100, 60.),
        record(today - Days::new(30), 100, 60.),
    ];
    let week = Summary::new(&records, Period::Week, today);
    assert_eq!((week.dictations, week.words, week.active_days), (4, 400, 3));
    assert_eq!((week.current_streak, week.longest_streak), (2, 2));
    assert!(!week.streak_at_risk);
    assert_eq!(week.wpm(), 100.);
    assert_eq!(week.saved_minutes(DEFAULT_TYPING_WPM), 6.);
    assert_eq!(week.apps["Editor"].dictations, 4);
    assert_eq!(week.avg_words_per_dictation(), 100.);
    assert_eq!(week.avg_seconds_per_dictation(), 60.);
    assert_eq!(Summary::new(&records, Period::Month, today).dictations, 6);
    assert_eq!(Summary::new(&records, Period::Total, today).dictations, 7);
}

#[test]
fn yesterday_keeps_streak_alive_and_empty_data_is_zero() {
    let today = date(2026, 10, 14);
    let records = vec![
        record(today - Days::new(1), 5, 60.),
        record(today - Days::new(2), 5, 60.),
    ];
    let s = Summary::new(&records, Period::Total, today);
    assert_eq!(s.current_streak, 2);
    assert!(s.streak_at_risk);
    let later = Summary::new(&records, Period::Total, today + Days::new(1));
    assert_eq!(later.current_streak, 0);
    assert!(!later.streak_at_risk);
    assert_eq!(s.saved_minutes(DEFAULT_TYPING_WPM), 0.);
    let empty = Summary::new(&[], Period::Total, today);
    assert_eq!(empty.wpm(), 0.);
    assert_eq!(empty.avg_words_per_dictation(), 0.);
    assert_eq!(empty.best_day(), None);
    assert!(empty.daily_words().is_empty());
    assert!(empty.apps_sorted().is_empty());
}

#[test]
fn berlin_time_zone_decides_day_and_hour() {
    // Winter time (UTC+1): 23:30 UTC is already 00:30 the next day.
    let winter = Record::new(
        Utc.with_ymd_and_hms(2026, 12, 20, 23, 30, 0).unwrap(),
        1,
        1.,
        None,
    );
    assert_eq!((winter.day, winter.hour), (date(2026, 12, 21), Some(0)));
    // Summer time (UTC+2): 22:30 UTC is already 00:30 the next day.
    let summer = Record::new(
        Utc.with_ymd_and_hms(2026, 7, 1, 22, 30, 0).unwrap(),
        1,
        1.,
        None,
    );
    assert_eq!((summer.day, summer.hour), (date(2026, 7, 2), Some(0)));
    // 21:30 UTC in summer stays on the same day, at 23.
    let evening = Record::new(
        Utc.with_ymd_and_hms(2026, 7, 1, 21, 30, 0).unwrap(),
        1,
        1.,
        None,
    );
    assert_eq!((evening.day, evening.hour), (date(2026, 7, 1), Some(23)));
}

#[test]
fn apps_missing_case_and_paths_are_grouped_and_sorted() {
    let today = date(2026, 10, 14);
    let at = Utc.with_ymd_and_hms(2026, 10, 14, 8, 0, 0).unwrap();
    let records = vec![
        Record::new(
            at,
            10,
            10.,
            Some("C:\\Program Files\\Microsoft Office\\OUTLOOK.EXE"),
        ),
        Record::new(at, 20, 10., Some("olk.exe")),
        Record::new(at, 30, 10., Some("outlook.exe")),
        Record::new(at, 5, 10., Some("WINWORD.EXE")),
        Record::new(at, 5, 10., Some("slack.exe")),
        Record::new(at, 7, 10., None),
        Record::new(at, 8, 10., Some("  ")),
    ];
    assert_eq!(records[0].app.as_deref(), Some("outlook.exe"));
    let s = Summary::new(&records, Period::Week, today);
    let sorted = s.apps_sorted();
    let names: Vec<_> = sorted.iter().map(|(n, t)| (*n, t.dictations)).collect();
    assert_eq!(
        names,
        vec![("Outlook", 3), (UNKNOWN_APP, 2), ("Slack", 1), ("Word", 1)]
    );
    assert_eq!(s.apps["Outlook"].words, 60);
    let app_total: usize = s.apps.values().map(|t| t.dictations).sum();
    assert_eq!(app_total, s.dictations);
}

#[test]
fn display_names() {
    assert_eq!(app_display_name(Some("winword.exe")), "Word");
    assert_eq!(app_display_name(Some("POWERPNT.EXE")), "PowerPoint");
    assert_eq!(app_display_name(Some("obsidian.exe")), "Obsidian");
    assert_eq!(app_display_name(Some("zoom")), "Zoom");
    assert_eq!(app_display_name(Some(".exe")), UNKNOWN_APP);
    assert_eq!(app_display_name(None), UNKNOWN_APP);
    // macOS reports the application's name rather than its file.
    assert_eq!(app_display_name(Some("Microsoft Word")), "Word");
    assert_eq!(app_display_name(Some("Google Chrome")), "Chrome");
    assert_eq!(app_display_name(Some("System Settings")), "System Settings");
}

#[test]
fn future_negative_and_invalid_seconds_are_ignored() {
    let today = date(2026, 10, 14);
    let records = vec![
        record(today, 100, 60.),
        record(today, 50, -30.),
        record(today, 50, f64::NAN),
        record(today, 50, f64::INFINITY),
        record(today + Days::new(1), 999, 60.),
    ];
    let s = Summary::new(&records, Period::Total, today);
    assert_eq!((s.dictations, s.words, s.seconds), (4, 250, 60.));
    assert_eq!(s.wpm(), 250.);
    assert_eq!(s.saved_minutes(0.), 0.);
    assert_eq!(s.saved_minutes(50.), 4.);
}

#[test]
fn longest_streak_in_middle_and_independent_of_period() {
    let today = date(2026, 10, 14);
    let mut records: Vec<_> = (40..=50)
        .map(|n| record(today - Days::new(n), 10, 10.))
        .collect();
    records.push(record(today, 10, 10.));
    let week = Summary::new(&records, Period::Week, today);
    assert_eq!((week.current_streak, week.longest_streak), (1, 11));
    assert_eq!(
        Summary::new(&records, Period::Total, today).longest_streak,
        11
    );
}

#[test]
fn daily_words_fill_gaps_and_best_day() {
    let today = date(2026, 10, 14);
    let records = vec![
        record(today, 30, 10.),
        record(today - Days::new(3), 80, 10.),
        record(today - Days::new(5), 80, 10.),
    ];
    let week = Summary::new(&records, Period::Week, today);
    let daily = week.daily_words();
    assert_eq!(daily.len(), 7);
    assert_eq!(daily.first().unwrap().0, today - Days::new(6));
    assert_eq!(
        daily.iter().map(|d| d.1).collect::<Vec<_>>(),
        vec![0, 80, 0, 80, 0, 0, 30]
    );
    assert_eq!(week.best_day(), Some((today - Days::new(3), 80)));
    let total = Summary::new(&records, Period::Total, today);
    assert_eq!(total.daily_words().len(), 6);
}

#[test]
fn hours_histogram() {
    let today = date(2026, 10, 14);
    let mut a = record(today, 1, 1.);
    a.hour = Some(9);
    let mut b = record(today, 1, 1.);
    b.hour = Some(9);
    let mut c = record(today, 1, 1.);
    c.hour = None;
    let s = Summary::new(&[a, b, c], Period::Total, today);
    assert_eq!(s.hours[9], 2);
    assert_eq!(s.hours.iter().sum::<usize>(), 2);
}

#[test]
fn comparison_with_previous_period() {
    let today = date(2026, 10, 14);
    assert_eq!(
        Period::Week.previous(today),
        Some((today - Days::new(13), today - Days::new(7)))
    );
    assert_eq!(Period::Total.previous(today), None);
    let records = vec![
        record(today, 150, 60.),
        record(today - Days::new(7), 100, 60.),
        record(today - Days::new(13), 100, 60.),
        record(today - Days::new(14), 500, 60.),
    ];
    let week = Summary::new(&records, Period::Week, today);
    assert_eq!(week.previous.unwrap().words, 200);
    assert_eq!(week.words_change_percent(), Some(-25.));
    assert_eq!(week.dictations_change_percent(), Some(-50.));
    let total = Summary::new(&records, Period::Total, today);
    assert_eq!(total.words_change_percent(), None);
    let empty_before = Summary::new(&records[..1], Period::Week, today);
    assert_eq!(empty_before.words_change_percent(), None);
}

#[test]
fn old_records_without_hour_still_load() {
    // Older files carried an id; it is ignored.
    let json = r#"{"id":"00000000-0000-0000-0000-000000000000","day":"2026-10-14","words":3,"seconds":2.0,"app":"notepad.exe"}"#;
    let r: Record = serde_json::from_str(json).unwrap();
    assert_eq!(r.hour, None);
    assert_eq!(r.app.as_deref(), Some("notepad.exe"));
}

#[test]
fn a_record_holds_no_text_or_path() {
    let at = Utc.with_ymd_and_hms(2026, 10, 14, 8, 0, 0).unwrap();
    let record = Record::new(at, 3, 1.5, Some("/Applications/Secret Folder/Slack"));
    let json = serde_json::to_string(&record).unwrap();
    assert_eq!(
        json,
        r#"{"day":"2026-10-14","hour":10,"words":3,"seconds":1.5,"app":"slack"}"#
    );
}
