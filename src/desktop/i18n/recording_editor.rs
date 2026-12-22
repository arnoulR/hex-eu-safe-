//! Screen recording editor, playback controls, timeline and export sheet.

/// Polish, Simplified Chinese, Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Edit", ["Edycja", "编辑", "編集", "Bearbeiten", "Edición", "Редагування"]),
    ("Sessions", ["Sesje", "会话", "セッション", "Sitzungen", "Sesiones", "Сеанси"]),
    ("Good", ["Dobra", "良好", "良好", "Gut", "Buena", "Добра"]),
    ("Couldn't export", ["Nie udało się wyeksportować", "无法导出", "書き出せませんでした", "Export fehlgeschlagen", "No se pudo exportar", "Не вдалося експортувати"]),
    ("Couldn't load recording", ["Nie udało się wczytać nagrania", "无法加载录屏", "録画を読み込めませんでした", "Aufnahme konnte nicht geladen werden", "No se pudo cargar la grabación", "Не вдалося завантажити запис"]),
    ("Audio unavailable", ["Dźwięk niedostępny", "音频不可用", "音声を利用できません", "Audio nicht verfügbar", "Audio no disponible", "Звук недоступний"]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Edit", "Montage"),
    ("Sessions", "Sessions"),
    ("Good", "Bonne"),
    ("Couldn't export", "Échec de l’exportation"),
    ("Couldn't load recording", "Impossible de charger l’enregistrement"),
    ("Audio unavailable", "Audio indisponible"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Edit", "Edição"),
    ("Sessions", "Sessões"),
    ("Good", "Boa"),
    ("Couldn't export", "Não foi possível exportar"),
    ("Couldn't load recording", "Não foi possível carregar a gravação"),
    ("Audio unavailable", "Áudio indisponível"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Edit", "Монтаж"),
    ("Sessions", "Сессии"),
    ("Good", "Хорошее"),
    ("Couldn't export", "Не удалось экспортировать"),
    ("Couldn't load recording", "Не удалось загрузить запись"),
    ("Audio unavailable", "Звук недоступен"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Edit", "Szerkesztés"),
    ("Sessions", "Munkamenetek"),
    ("Good", "Jó"),
    ("Couldn't export", "Nem sikerült exportálni"),
    ("Couldn't load recording", "Nem sikerült betölteni a felvételt"),
    ("Audio unavailable", "A hang nem érhető el"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Edit", "Düzenleme"),
    ("Sessions", "Oturumlar"),
    ("Good", "İyi"),
    ("Couldn't export", "Dışa aktarılamadı"),
    ("Couldn't load recording", "Kayıt yüklenemedi"),
    ("Audio unavailable", "Ses kullanılamıyor"),
];
