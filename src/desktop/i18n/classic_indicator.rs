//! Recording indicator strings: Labs › Classic indicator's card, and
//! General's recording widget switches.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Classic indicator", ["Klasyczny wskaźnik", "经典指示器", "クラシックインジケータ", "Klassische Anzeige", "Indicador clásico", "Класичний індикатор"]),
    ("Show Hex's classic slim red recording bar instead of the dot indicator", ["Pokazuj klasyczny wąski czerwony pasek nagrywania Hex zamiast wskaźnika kropkowego", "显示 Hex 经典的细长红色录音条，而不是点阵指示器", "ドットインジケータの代わりに Hex のクラシックな細い赤い録音バーを表示します", "Zeige den klassischen schmalen roten Aufnahmebalken von Hex statt der Punktanzeige", "Muestra la clásica barra roja delgada de grabación de Hex en lugar del indicador de puntos", "Показувати класичну вузьку червону смужку запису Hex замість точкового індикатора"]),
    ("Show recording time", ["Pokazuj czas nagrania", "显示录音时长", "録音時間を表示", "Aufnahmezeit anzeigen", "Mostrar tiempo de grabación", "Показувати час запису"]),
    ("A clock beside the recording indicator counts up while you dictate", ["Zegar obok wskaźnika nagrywania odlicza czas dyktowania", "录音指示器旁的计时器会在你听写时计时", "音声入力中、録音インジケータの横で時計がカウントアップします", "Eine Uhr neben der Aufnahmeanzeige zählt mit, während du diktierst", "Un reloj junto al indicador de grabación cuenta mientras dictas", "Годинник біля індикатора запису рахує час, поки ви диктуєте"]),
    ("Show live transcript", ["Pokazuj transkrypcję na żywo", "显示实时转写", "ライブ文字起こしを表示", "Live-Transkript anzeigen", "Mostrar transcripción en vivo", "Показувати транскрипцію наживо"]),
    ("The last few lines of what you're saying, beside the recording indicator", ["Kilka ostatnich wierszy tego, co mówisz, obok wskaźnika nagrywania", "录音指示器旁显示你所说内容的最后几行", "話している内容の最後の数行を録音インジケータの横に表示します", "Die letzten Zeilen dessen, was du sagst, neben der Aufnahmeanzeige", "Las últimas líneas de lo que dices, junto al indicador de grabación", "Останні кілька рядків того, що ви кажете, біля індикатора запису"]),
];

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Classic indicator", "Indicateur classique"),
    (
        "Show Hex's classic slim red recording bar instead of the dot indicator",
        "Affichez la fine barre rouge d'enregistrement classique de Hex au lieu de l'indicateur à points",
    ),
    ("Show recording time", "Afficher la durée d'enregistrement"),
    (
        "A clock beside the recording indicator counts up while you dictate",
        "Un chronomètre à côté de l'indicateur d'enregistrement compte pendant que vous dictez",
    ),
    (
        "Show live transcript",
        "Afficher la transcription en direct",
    ),
    (
        "The last few lines of what you're saying, beside the recording indicator",
        "Les dernières lignes de ce que vous dites, à côté de l'indicateur d'enregistrement",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Classic indicator", "Indicador clássico"),
    (
        "Show Hex's classic slim red recording bar instead of the dot indicator",
        "Mostre a clássica barra vermelha fina de gravação do Hex em vez do indicador de pontos",
    ),
    ("Show recording time", "Mostrar tempo de gravação"),
    (
        "A clock beside the recording indicator counts up while you dictate",
        "Um relógio ao lado do indicador de gravação conta enquanto você dita",
    ),
    ("Show live transcript", "Mostrar transcrição ao vivo"),
    (
        "The last few lines of what you're saying, beside the recording indicator",
        "As últimas linhas do que você está dizendo, ao lado do indicador de gravação",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Classic indicator", "Классический индикатор"),
    (
        "Show Hex's classic slim red recording bar instead of the dot indicator",
        "Показывать классическую узкую красную полоску записи Hex вместо точечного индикатора",
    ),
    ("Show recording time", "Показывать время записи"),
    (
        "A clock beside the recording indicator counts up while you dictate",
        "Часы рядом с индикатором записи считают время, пока вы диктуете",
    ),
    (
        "Show live transcript",
        "Показывать расшифровку в реальном времени",
    ),
    (
        "The last few lines of what you're saying, beside the recording indicator",
        "Последние несколько строк того, что вы говорите, рядом с индикатором записи",
    ),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Classic indicator", "Klasszikus jelző"),
    (
        "Show Hex's classic slim red recording bar instead of the dot indicator",
        "A pontjelző helyett a Hex klasszikus keskeny piros felvételi sávját jeleníti meg",
    ),
    ("Show recording time", "Felvételi idő mutatása"),
    (
        "A clock beside the recording indicator counts up while you dictate",
        "A felvételjelző melletti óra számol, amíg diktál",
    ),
    ("Show live transcript", "Élő átirat mutatása"),
    (
        "The last few lines of what you're saying, beside the recording indicator",
        "Az elmondottak utolsó néhány sora a felvételjelző mellett",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Classic indicator", "Klasik gösterge"),
    (
        "Show Hex's classic slim red recording bar instead of the dot indicator",
        "Nokta göstergesi yerine Hex'in klasik ince kırmızı kayıt çubuğunu gösterin",
    ),
    ("Show recording time", "Kayıt süresini göster"),
    (
        "A clock beside the recording indicator counts up while you dictate",
        "Dikte ederken kayıt göstergesinin yanındaki saat ilerler",
    ),
    ("Show live transcript", "Canlı dökümü göster"),
    (
        "The last few lines of what you're saying, beside the recording indicator",
        "Söylediklerinizin son birkaç satırı, kayıt göstergesinin yanında",
    ),
];
