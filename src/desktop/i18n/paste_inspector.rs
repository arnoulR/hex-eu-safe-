//! The Paste Last picker's split inspector strings: its search bar, day
//! labels, stats, and Raw view. Kept beside the main table so it stays under
//! the source cap.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Cleaned", ["Oczyszczony", "已整理", "整形済み", "Bereinigt", "Limpio", "Очищений"]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Cleaned", "Nettoyé"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Cleaned", "Limpo"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Cleaned", "Очищенный"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Cleaned", "Tisztított"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Cleaned", "Temizlenmiş"),
];
