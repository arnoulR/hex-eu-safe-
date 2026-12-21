//! Annotate Auto-send rules and redesigned finished-capsule strings, kept
//! beside [`super::TRANSLATIONS`] and the French, Portuguese, Russian, and
//! Hungarian tables so those stay under the source cap.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("App", ["Aplikacja", "应用", "アプリ", "App", "App", "Програма"]),
    ("Address", ["Adres", "地址", "アドレス", "Adresse", "Dirección", "Адреса"]),
    ("queued", ["w kolejce", "已排队", "送信待ち", "in Warteschlange", "en cola", "у черзі"]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("App", "App"),
    ("Address", "Adresse"),
    ("queued", "en file"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("App", "App"),
    ("Address", "Endereço"),
    ("queued", "na fila"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("App", "Приложение"),
    ("Address", "Адрес"),
    ("queued", "в очереди"),
];

/// Hungarian, for the strings above.
#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("App", "Alkalmazás"),
    ("Address", "Cím"),
    ("queued", "sorban"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("App", "Uygulama"),
    ("Address", "Adres"),
    ("queued", "sırada"),
];
