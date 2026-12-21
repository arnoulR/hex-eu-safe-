//! Strings the window refresh added: History's empty-state hints, Output's
//! Cleanup section and Custom tag, Labs' search, the folder rows' Change,
//! Annotate's setup screen, and General › History's Retention and Clear.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Its text and details show here", ["Tutaj pojawi się jego tekst i szczegóły", "其文本和详细信息会显示在这里", "テキストと詳細がここに表示されます", "Text und Details erscheinen hier", "Su texto y sus detalles aparecen aquí", "Тут з'являться його текст і подробиці"]),
    ("Custom", ["Własny", "自定义", "カスタム", "Benutzerdefiniert", "Personalizado", "Власний"]),
    ("Cleanup", ["Czyszczenie", "清理", "クリーンアップ", "Bereinigung", "Limpieza", "Очищення"]),
    ("Removes ums and repeats, and writes numbers, emails, and links as text", ["Usuwa „um” i powtórzenia oraz zapisuje liczby, adresy e-mail i linki jako tekst", "移除“um”和重复，并将数字、电子邮件和链接写成文本", "「um」や繰り返しを取り除き、数字、メールアドレス、リンクを文字にします", "Entfernt „um“ und Wiederholungen und schreibt Zahlen, E-Mail-Adressen und Links als Text", "Quita los «um» y las repeticiones, y escribe como texto los números, correos y enlaces", "Прибирає «um» і повтори та записує числа, адреси e-mail і посилання як текст"]),
    ("Search labs", ["Szukaj eksperymentów", "搜索实验功能", "ラボを検索", "Labs durchsuchen", "Buscar labs", "Пошук експериментів"]),
    ("Retention", ["Przechowywanie", "保留时间", "保持期間", "Aufbewahrung", "Retención", "Зберігання"]),
    ("Clear…", ["Wyczyść…", "清除…", "消去…", "Löschen…", "Borrar…", "Очистити…"]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Its text and details show here", "Son texte et ses détails s'affichent ici"),
    ("Custom", "Personnalisé"),
    ("Cleanup", "Nettoyage"),
    ("Removes ums and repeats, and writes numbers, emails, and links as text", "Supprime les « euh » et les répétitions, et écrit les nombres, e-mails et liens sous forme de texte"),
    ("Search labs", "Rechercher des labs"),
    ("Retention", "Conservation"),
    ("Clear…", "Effacer…"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Its text and details show here", "O texto e os detalhes aparecem aqui"),
    ("Custom", "Personalizado"),
    ("Cleanup", "Limpeza"),
    ("Removes ums and repeats, and writes numbers, emails, and links as text", "Remove os “hum” e as repetições e escreve números, e-mails e links como texto"),
    ("Search labs", "Pesquisar labs"),
    ("Retention", "Retenção"),
    ("Clear…", "Limpar…"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Its text and details show here", "Здесь появятся её текст и сведения"),
    ("Custom", "Свой"),
    ("Cleanup", "Очистка"),
    ("Removes ums and repeats, and writes numbers, emails, and links as text", "Убирает «э-э» и повторы и записывает числа, адреса почты и ссылки текстом"),
    ("Search labs", "Поиск экспериментов"),
    ("Retention", "Хранение"),
    ("Clear…", "Очистить…"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Its text and details show here", "A szövege és a részletei itt jelennek meg"),
    ("Custom", "Egyéni"),
    ("Cleanup", "Tisztítás"),
    ("Removes ums and repeats, and writes numbers, emails, and links as text", "Eltávolítja a töltelékszavakat és az ismétléseket, és szövegként írja le a számokat, e-mail-címeket és linkeket"),
    ("Search labs", "Labor-funkciók keresése"),
    ("Retention", "Megőrzés"),
    ("Clear…", "Törlés…"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Its text and details show here", "Metni ve ayrıntıları burada görünür"),
    ("Custom", "Özel"),
    ("Cleanup", "Temizleme"),
    ("Removes ums and repeats, and writes numbers, emails, and links as text", "“Iıı” seslerini ve tekrarları kaldırır, sayıları, e-postaları ve bağlantıları metin olarak yazar"),
    ("Search labs", "Lab ara"),
    ("Retention", "Saklama"),
    ("Clear…", "Temizle…"),
];
