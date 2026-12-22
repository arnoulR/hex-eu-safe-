//! Screenshots' still-image settings: the PNG/JPEG output, the timer and
//! screen freeze, and how window shots are framed. Kept out of
//! [`super::screenshots`] so that module stays under the source cap.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Reading text…", ["Odczytywanie tekstu…", "正在识别文本…", "テキストを認識中…", "Text wird erkannt…", "Reconociendo texto…", "Розпізнавання тексту…"]),
    ("No text found", ["Nie znaleziono tekstu", "未找到文本", "テキストが見つかりません", "Kein Text gefunden", "No se encontró texto", "Текст не знайдено"]),
    ("Background", ["Tło", "背景", "背景", "Hintergrund", "Fondo", "Фон"]),
];

/// French, for the strings above.
#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Reading text…", "Reconnaissance du texte…"),
    ("No text found", "Aucun texte trouvé"),
    ("Background", "Arrière-plan"),
];

/// Brazilian Portuguese, for the strings above.
#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Reading text…", "Reconhecendo texto…"),
    ("No text found", "Nenhum texto encontrado"),
    ("Background", "Fundo"),
];

/// Russian, for the strings above.
#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Reading text…", "Распознавание текста…"),
    ("No text found", "Текст не найден"),
    ("Background", "Фон"),
];

/// Hungarian, for the strings above.
#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Reading text…", "Szövegfelismerés…"),
    ("No text found", "Nem található szöveg"),
    ("Background", "Háttér"),
];

/// Turkish, for the strings above.
#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Reading text…", "Metin okunuyor…"),
    ("No text found", "Metin bulunamadı"),
    ("Background", "Arka plan"),
];
