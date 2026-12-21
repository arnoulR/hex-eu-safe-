//! Screenshot history, quick access, pinning, capture choices, and OCR
//! notices, kept out of [`super::screenshots`] so it stays under the source
//! cap.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("1 screenshot", ["1 zrzut ekranu", "1 张截图", "スクリーンショット 1 枚", "1 Bildschirmfoto", "1 captura de pantalla", "1 знімок екрана"]),
    ("{} screenshots", ["Zrzuty ekranu: {}", "{} 张截图", "スクリーンショット {} 枚", "{} Bildschirmfotos", "{} capturas de pantalla", "Знімків екрана: {}"]),
    ("1 recording", ["1 nagranie", "1 段录屏", "画面収録 1 件", "1 Bildschirmaufnahme", "1 grabación", "1 запис"]),
    ("{} recordings", ["Nagrania: {}", "{} 段录屏", "画面収録 {} 件", "{} Bildschirmaufnahmen", "{} grabaciones", "Записів: {}"]),
    ("Screenshot history", ["Historia zrzutów ekranu", "截图历史记录", "スクリーンショット履歴", "Bildschirmfoto-Verlauf", "Historial de capturas de pantalla", "Історія знімків екрана"]),
    ("Saved files stay in their folder", ["Zapisane pliki pozostają w swoich folderach", "已保存的文件仍保留在原文件夹中", "保存済みのファイルはそのフォルダに残ります", "Gespeicherte Dateien bleiben in ihrem Ordner", "Los archivos guardados permanecen en su carpeta", "Збережені файли залишаються у своїй теці"]),
    ("Remove all private screenshots from history?", ["Usunąć wszystkie prywatne zrzuty ekranu z historii?", "从历史记录中移除所有私密截图？", "履歴からすべての非公開スクリーンショットを削除しますか？", "Alle privaten Bildschirmfotos aus dem Verlauf entfernen?", "¿Quitar todas las capturas privadas del historial?", "Вилучити всі приватні знімки екрана з історії?"]),
    ("Remove screenshots older than {} days from history?", ["Usunąć z historii zrzuty starsze niż {} dni?", "从历史记录中移除早于 {} 天的截图？", "履歴から {} 日より古いスクリーンショットを削除しますか？", "Bildschirmfotos, die älter als {} Tage sind, aus dem Verlauf entfernen?", "¿Quitar del historial las capturas con más de {} días?", "Вилучити з історії знімки, старші за {} дн.?"]),
    ("Remove screenshots older than 1 day from history?", ["Usunąć z historii zrzuty starsze niż 1 dzień?", "从历史记录中移除早于 1 天的截图？", "履歴から 1 日より古いスクリーンショットを削除しますか？", "Bildschirmfotos, die älter als 1 Tag sind, aus dem Verlauf entfernen?", "¿Quitar del historial las capturas con más de 1 día?", "Вилучити з історії знімки, старші за 1 день?"]),
    ("Keep up to 500 private copies (512 MiB) on this Mac. Saved files stay separate.", ["Przechowuj do 500 prywatnych kopii (512 MiB) na tym Macu. Zapisane pliki są przechowywane osobno.", "在这台 Mac 上最多保留 500 份私密副本（512 MiB）。已保存的文件单独存放。", "この Mac に最大 500 件の非公開コピー（512 MiB）を保存します。保存したファイルとは別です。", "Speichert bis zu 500 private Kopien (512 MiB) auf diesem Mac. Gespeicherte Dateien bleiben separat.", "Guarda hasta 500 copias privadas (512 MiB) en este Mac. Los archivos guardados se mantienen aparte.", "Зберігає до 500 приватних копій (512 MiB) на цьому Mac. Збережені файли лежать окремо."]),
    ("No screenshots yet", ["Brak jeszcze zrzutów ekranu", "还没有截图", "スクリーンショットはまだありません", "Noch keine Bildschirmfotos", "Aún no hay capturas de pantalla", "Ще немає знімків екрана"]),
    ("Couldn't capture the selection. Try again.", ["Nie udało się przechwycić zaznaczenia. Spróbuj ponownie.", "无法截取所选区域。请重试。", "選択範囲をキャプチャできませんでした。もう一度お試しください。", "Die Auswahl konnte nicht aufgenommen werden. Versuche es noch einmal.", "No se pudo capturar la selección. Inténtalo de nuevo.", "Не вдалося захопити виділення. Спробуйте ще раз."]),
    ("Couldn't read text. Try again.", ["Nie udało się odczytać tekstu. Spróbuj ponownie.", "无法读取文本。请重试。", "テキストを読み取れませんでした。もう一度お試しください。", "Text konnte nicht gelesen werden. Versuche es noch einmal.", "No se pudo leer el texto. Inténtalo de nuevo.", "Не вдалося прочитати текст. Спробуйте ще раз."]),
    ("Reading text took too long. Try again.", ["Odczyt tekstu trwał zbyt długo. Spróbuj ponownie.", "读取文本耗时过长。请重试。", "テキストの読み取りに時間がかかりすぎました。もう一度お試しください。", "Das Lesen des Texts hat zu lange gedauert. Versuche es noch einmal.", "La lectura del texto tardó demasiado. Inténtalo de nuevo.", "Читання тексту тривало занадто довго. Спробуйте ще раз."]),
    ("Clipboard changed. Copy text again to copy the recognized text.", ["Zawartość schowka uległa zmianie. Uruchom ponownie kopiowanie tekstu, aby skopiować rozpoznany tekst.", "剪贴板内容已更改。请再次复制文本，以复制识别出的文本。", "クリップボードの内容が変わりました。認識したテキストをコピーするには、もう一度テキストをコピーしてください。", "Die Zwischenablage hat sich geändert. Kopiere den Text noch einmal, um den erkannten Text zu kopieren.", "El portapapeles cambió. Vuelve a copiar el texto para copiar el texto reconocido.", "Вміст буфера обміну змінився. Повторіть копіювання тексту, щоб скопіювати розпізнаний текст."]),
    ("Couldn't copy text. Try again.", ["Nie udało się skopiować tekstu. Spróbuj ponownie.", "无法复制文本。请重试。", "テキストをコピーできませんでした。もう一度お試しください。", "Text konnte nicht kopiert werden. Versuche es noch einmal.", "No se pudo copiar el texto. Inténtalo de nuevo.", "Не вдалося скопіювати текст. Спробуйте ще раз."]),
    ("Text recognition is busy. Try again.", ["Rozpoznawanie tekstu jest zajęte. Spróbuj ponownie.", "文本识别正忙。请重试。", "テキスト認識は現在処理中です。もう一度お試しください。", "Die Texterkennung ist gerade ausgelastet. Versuche es noch einmal.", "El reconocimiento de texto está ocupado. Inténtalo de nuevo.", "Розпізнавання тексту зараз зайняте. Спробуйте ще раз."]),
    ("Text copy cancelled.", ["Anulowano kopiowanie tekstu.", "文本复制已取消。", "テキストのコピーをキャンセルしました。", "Kopieren des Texts abgebrochen.", "Se canceló la copia del texto.", "Копіювання тексту скасовано."]),
];

/// French, for the strings above.
#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("1 screenshot", "1 capture d’écran"),
    ("{} screenshots", "{} captures d’écran"),
    ("1 recording", "1 enregistrement"),
    ("{} recordings", "{} enregistrements"),
    ("Screenshot history", "Historique des captures d’écran"),
    ("Saved files stay in their folder", "Les fichiers enregistrés restent dans leur dossier"),
    ("Remove all private screenshots from history?", "Retirer toutes les captures privées de l’historique ?"),
    ("Remove screenshots older than {} days from history?", "Retirer de l’historique les captures de plus de {} jours ?"),
    ("Remove screenshots older than 1 day from history?", "Retirer de l’historique les captures de plus de 1 jour ?"),
    ("Keep up to 500 private copies (512 MiB) on this Mac. Saved files stay separate.", "Enregistre jusqu’à 500 copies privées (512 MiB) sur ce Mac. Les fichiers enregistrés restent séparés."),
    ("No screenshots yet", "Aucune capture d’écran pour l’instant"),
    ("Couldn't capture the selection. Try again.", "Impossible de capturer la sélection. Réessayez."),
    ("Couldn't read text. Try again.", "Impossible de lire le texte. Réessayez."),
    ("Reading text took too long. Try again.", "La lecture du texte a pris trop de temps. Réessayez."),
    ("Clipboard changed. Copy text again to copy the recognized text.", "Le presse-papiers a changé. Relancez la copie du texte pour copier le texte reconnu."),
    ("Couldn't copy text. Try again.", "Impossible de copier le texte. Réessayez."),
    ("Text recognition is busy. Try again.", "La reconnaissance de texte est occupée. Réessayez."),
    ("Text copy cancelled.", "Copie du texte annulée."),
];

/// Brazilian Portuguese, for the strings above.
#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("1 screenshot", "1 captura de tela"),
    ("{} screenshots", "{} capturas de tela"),
    ("1 recording", "1 gravação"),
    ("{} recordings", "{} gravações"),
    ("Screenshot history", "Histórico de capturas de tela"),
    ("Saved files stay in their folder", "Os arquivos salvos permanecem em sua pasta"),
    ("Remove all private screenshots from history?", "Remover todas as capturas privadas do histórico?"),
    ("Remove screenshots older than {} days from history?", "Remover do histórico as capturas com mais de {} dias?"),
    ("Remove screenshots older than 1 day from history?", "Remover do histórico as capturas com mais de 1 dia?"),
    ("Keep up to 500 private copies (512 MiB) on this Mac. Saved files stay separate.", "Armazena até 500 cópias privadas (512 MiB) neste Mac. Os arquivos salvos ficam separados."),
    ("No screenshots yet", "Ainda não há capturas de tela"),
    ("Couldn't capture the selection. Try again.", "Não foi possível capturar a seleção. Tente novamente."),
    ("Couldn't read text. Try again.", "Não foi possível ler o texto. Tente novamente."),
    ("Reading text took too long. Try again.", "A leitura do texto demorou demais. Tente novamente."),
    ("Clipboard changed. Copy text again to copy the recognized text.", "A área de transferência mudou. Copie o texto novamente para copiar o texto reconhecido."),
    ("Couldn't copy text. Try again.", "Não foi possível copiar o texto. Tente novamente."),
    ("Text recognition is busy. Try again.", "O reconhecimento de texto está ocupado. Tente novamente."),
    ("Text copy cancelled.", "Cópia do texto cancelada."),
];

/// Russian, for the strings above.
#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("1 screenshot", "1 снимок экрана"),
    ("{} screenshots", "Снимков экрана: {}"),
    ("1 recording", "1 запись"),
    ("{} recordings", "Записей: {}"),
    ("Screenshot history", "История снимков экрана"),
    ("Saved files stay in their folder", "Сохранённые файлы остаются в своей папке"),
    ("Remove all private screenshots from history?", "Убрать все приватные снимки экрана из истории?"),
    ("Remove screenshots older than {} days from history?", "Убрать из истории снимки старше {} дн.?"),
    ("Remove screenshots older than 1 day from history?", "Убрать из истории снимки старше 1 дня?"),
    ("Keep up to 500 private copies (512 MiB) on this Mac. Saved files stay separate.", "Хранит до 500 приватных копий (512 MiB) на этом Mac. Сохранённые файлы хранятся отдельно."),
    ("No screenshots yet", "Снимков экрана пока нет"),
    ("Couldn't capture the selection. Try again.", "Не удалось захватить выделение. Попробуйте ещё раз."),
    ("Couldn't read text. Try again.", "Не удалось прочитать текст. Попробуйте ещё раз."),
    ("Reading text took too long. Try again.", "Чтение текста заняло слишком много времени. Попробуйте ещё раз."),
    ("Clipboard changed. Copy text again to copy the recognized text.", "Содержимое буфера обмена изменилось. Скопируйте текст ещё раз, чтобы скопировать распознанный текст."),
    ("Couldn't copy text. Try again.", "Не удалось скопировать текст. Попробуйте ещё раз."),
    ("Text recognition is busy. Try again.", "Распознавание текста занято. Попробуйте ещё раз."),
    ("Text copy cancelled.", "Копирование текста отменено."),
];

/// Hungarian, for the strings above.
#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("1 screenshot", "1 képernyőkép"),
    ("{} screenshots", "{} képernyőkép"),
    ("1 recording", "1 felvétel"),
    ("{} recordings", "{} felvétel"),
    ("Screenshot history", "Képernyőkép-előzmények"),
    ("Saved files stay in their folder", "A mentett fájlok a saját mappájukban maradnak"),
    ("Remove all private screenshots from history?", "Eltávolítja az összes privát képernyőképet az előzményekből?"),
    ("Remove screenshots older than {} days from history?", "Eltávolítja az előzményekből a {} napnál régebbi képernyőképeket?"),
    ("Remove screenshots older than 1 day from history?", "Eltávolítja az előzményekből az 1 napnál régebbi képernyőképeket?"),
    ("Keep up to 500 private copies (512 MiB) on this Mac. Saved files stay separate.", "Legfeljebb 500 privát másolatot (512 MiB) tárol ezen a Macen. A mentett fájlok külön vannak."),
    ("No screenshots yet", "Még nincsenek képernyőképek"),
    ("Couldn't capture the selection. Try again.", "Nem sikerült rögzíteni a kijelölést. Próbálja újra."),
    ("Couldn't read text. Try again.", "Nem sikerült beolvasni a szöveget. Próbálja újra."),
    ("Reading text took too long. Try again.", "A szöveg beolvasása túl sokáig tartott. Próbálja újra."),
    ("Clipboard changed. Copy text again to copy the recognized text.", "A vágólap tartalma megváltozott. Másolja ki újra a szöveget a felismert szöveg másolásához."),
    ("Couldn't copy text. Try again.", "Nem sikerült másolni a szöveget. Próbálja újra."),
    ("Text recognition is busy. Try again.", "A szövegfelismerés épp foglalt. Próbálja újra."),
    ("Text copy cancelled.", "A szöveg másolása megszakítva."),
];

/// Turkish, for the strings above.
#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("1 screenshot", "1 ekran görüntüsü"),
    ("{} screenshots", "{} ekran görüntüsü"),
    ("1 recording", "1 kayıt"),
    ("{} recordings", "{} kayıt"),
    ("Screenshot history", "Ekran görüntüsü geçmişi"),
    ("Saved files stay in their folder", "Kaydedilen dosyalar kendi klasörlerinde kalır"),
    ("Remove all private screenshots from history?", "Tüm özel ekran görüntüleri geçmişten kaldırılsın mı?"),
    ("Remove screenshots older than {} days from history?", "{} günden eski ekran görüntüleri geçmişten kaldırılsın mı?"),
    ("Remove screenshots older than 1 day from history?", "1 günden eski ekran görüntüleri geçmişten kaldırılsın mı?"),
    ("Keep up to 500 private copies (512 MiB) on this Mac. Saved files stay separate.", "Bu Mac'te en fazla 500 özel kopya (512 MiB) saklar. Kaydedilen dosyalar ayrı tutulur."),
    ("No screenshots yet", "Henüz ekran görüntüsü yok"),
    ("Couldn't capture the selection. Try again.", "Seçim yakalanamadı. Tekrar deneyin."),
    ("Couldn't read text. Try again.", "Metin okunamadı. Tekrar deneyin."),
    ("Reading text took too long. Try again.", "Metin okuma çok uzun sürdü. Tekrar deneyin."),
    ("Clipboard changed. Copy text again to copy the recognized text.", "Pano değişti. Tanınan metni kopyalamak için metni yeniden kopyalayın."),
    ("Couldn't copy text. Try again.", "Metin kopyalanamadı. Tekrar deneyin."),
    ("Text recognition is busy. Try again.", "Metin tanıma şu anda meşgul. Tekrar deneyin."),
    ("Text copy cancelled.", "Metin kopyalama iptal edildi."),
];
