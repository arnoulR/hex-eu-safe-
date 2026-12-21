//! Statistics pane: its header switch, numbers, and charts.
//! The German strings follow the original statistics draft.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Statistics", ["Statystyki", "统计", "統計", "Statistik", "Estadísticas", "Статистика"]),
    ("Week", ["Tydzień", "周", "週", "Woche", "Semana", "Тиждень"]),
    ("Month", ["Miesiąc", "月", "月", "Monat", "Mes", "Місяць"]),
    ("All time", ["Cały okres", "全部", "全期間", "Gesamt", "Todo", "Весь час"]),
    ("Period", ["Okres", "时间范围", "期間", "Zeitraum", "Periodo", "Період"]),
    ("Last 7 days, including today", ["Ostatnie 7 dni, łącznie z dzisiaj", "最近 7 天（含今天）", "今日を含む過去 7 日間", "Letzte 7 Tage, einschließlich heute", "Últimos 7 días, incluido hoy", "Останні 7 днів, включно з сьогодні"]),
    ("Last 30 days, including today", ["Ostatnie 30 dni, łącznie z dzisiaj", "最近 30 天（含今天）", "今日を含む過去 30 日間", "Letzte 30 Tage, einschließlich heute", "Últimos 30 días, incluido hoy", "Останні 30 днів, включно з сьогодні"]),
    ("All recorded activity", ["Cała zapisana aktywność", "全部记录的活动", "記録されたすべてのアクティビティ", "Gesamte erfasste Aktivität", "Toda la actividad registrada", "Уся записана активність"]),
    ("No dictations yet", ["Jeszcze brak dyktowań", "还没有听写", "まだ音声入力がありません", "Noch keine Diktate", "Aún no hay dictados", "Ще немає диктувань"]),
    ("Each dictation History keeps adds to your statistics", ["Każde dyktowanie zachowane w Historii trafia do statystyk", "历史记录保留的每次听写都会计入统计", "履歴に残る音声入力はすべて統計に加わります", "Jedes Diktat, das der Verlauf behält, fließt in deine Statistik ein", "Cada dictado que guarda el historial se suma a tus estadísticas", "Кожне диктування, яке зберігає Історія, додається до статистики"]),
    ("Dictations by hour", ["Dyktowania według godziny", "按小时听写", "時間帯別の音声入力", "Diktate je Stunde", "Dictados por hora", "Диктування за годиною"]),
    ("{} vs. previous 7 days", ["{} wobec poprzednich 7 dni", "{}（对比前 7 天）", "{}（前の 7 日間比）", "{} ggü. den 7 Tagen davor", "{} frente a los 7 días anteriores", "{} порівняно з попередніми 7 днями"]),
    ("{} vs. previous 30 days", ["{} wobec poprzednich 30 dni", "{}（对比前 30 天）", "{}（前の 30 日間比）", "{} ggü. den 30 Tagen davor", "{} frente a los 30 días anteriores", "{} порівняно з попередніми 30 днями"]),
    ("Dictate today to keep your streak", ["Dyktuj dziś, aby utrzymać serię", "今天听写以保持连续天数", "今日音声入力して連続記録を守りましょう", "Heute diktieren, um die Serie zu halten", "Dicta hoy para mantener la racha", "Диктуйте сьогодні, щоб зберегти серію"]),
    ("Longest streak", ["Najdłuższa seria", "最长连续天数", "最長連続日数", "Längste Serie", "Racha más larga", "Найдовша серія"]),
    ("Time saved compares dictating with typing at this speed", ["Zaoszczędzony czas porównuje dyktowanie z pisaniem w tym tempie", "节省的时间按以此速度打字来比较", "節約できた時間は、この速度でのタイピングと比べて計算します", "Gesparte Zeit vergleicht Diktieren mit Tippen in diesem Tempo", "El tiempo ahorrado compara dictar con escribir a esta velocidad", "Зекономлений час порівнює диктування з друком на цій швидкості"]),
    ("Words per day", ["Słowa na dzień", "每天字词", "1日あたりの単語数", "Wörter pro Tag", "Palabras por día", "Слів на день"]),
    ("Words per week", ["Słowa na tydzień", "每周字词", "1週間あたりの単語数", "Wörter pro Woche", "Palabras por semana", "Слів на тиждень"]),
    ("Words per month", ["Słowa na miesiąc", "每月字词", "1か月あたりの単語数", "Wörter pro Monat", "Palabras por mes", "Слів на місяць"]),
    ("Words per day: {today} today, {best} on the best day", ["Słowa na dzień: dziś {today}, {best} w najlepszym dniu", "每天字词：今天 {today}，最多一天 {best}", "1日あたりの単語数: 今日 {today}、最も多い日は {best}", "Wörter pro Tag: heute {today}, {best} am besten Tag", "Palabras por día: hoy {today}, {best} el mejor día", "Слів на день: сьогодні {today}, {best} у найкращий день"]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Statistics", "Statistiques"),
    ("Week", "Semaine"),
    ("Month", "Mois"),
    ("All time", "Depuis le début"),
    ("Period", "Période"),
    ("Last 7 days, including today", "7 derniers jours, aujourd’hui inclus"),
    ("Last 30 days, including today", "30 derniers jours, aujourd’hui inclus"),
    ("All recorded activity", "Toute l’activité enregistrée"),
    ("No dictations yet", "Aucune dictée pour l’instant"),
    ("Each dictation History keeps adds to your statistics", "Chaque dictée conservée dans l’historique s’ajoute à vos statistiques"),
    ("Dictations by hour", "Dictées par heure"),
    ("{} vs. previous 7 days", "{} par rapport aux 7 jours précédents"),
    ("{} vs. previous 30 days", "{} par rapport aux 30 jours précédents"),
    ("Dictate today to keep your streak", "Dictez aujourd’hui pour garder votre série"),
    ("Longest streak", "Plus longue série"),
    ("Time saved compares dictating with typing at this speed", "Le temps gagné compare la dictée à la saisie à cette vitesse"),
    ("Words per day", "Mots par jour"),
    ("Words per week", "Mots par semaine"),
    ("Words per month", "Mots par mois"),
    ("Words per day: {today} today, {best} on the best day", "Mots par jour : {today} aujourd’hui, {best} le meilleur jour"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Statistics", "Estatísticas"),
    ("Week", "Semana"),
    ("Month", "Mês"),
    ("All time", "Todo o período"),
    ("Period", "Período"),
    ("Last 7 days, including today", "Últimos 7 dias, incluindo hoje"),
    ("Last 30 days, including today", "Últimos 30 dias, incluindo hoje"),
    ("All recorded activity", "Toda a atividade registrada"),
    ("No dictations yet", "Nenhum ditado ainda"),
    ("Each dictation History keeps adds to your statistics", "Cada ditado mantido no histórico entra nas suas estatísticas"),
    ("Dictations by hour", "Ditados por hora"),
    ("{} vs. previous 7 days", "{} em relação aos 7 dias anteriores"),
    ("{} vs. previous 30 days", "{} em relação aos 30 dias anteriores"),
    ("Dictate today to keep your streak", "Dite hoje para manter sua sequência"),
    ("Longest streak", "Maior sequência"),
    ("Time saved compares dictating with typing at this speed", "O tempo economizado compara ditar com digitar nesta velocidade"),
    ("Words per day", "Palavras por dia"),
    ("Words per week", "Palavras por semana"),
    ("Words per month", "Palavras por mês"),
    ("Words per day: {today} today, {best} on the best day", "Palavras por dia: {today} hoje, {best} no melhor dia"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Statistics", "Статистика"),
    ("Week", "Неделя"),
    ("Month", "Месяц"),
    ("All time", "Всё время"),
    ("Period", "Период"),
    ("Last 7 days, including today", "Последние 7 дней, включая сегодня"),
    ("Last 30 days, including today", "Последние 30 дней, включая сегодня"),
    ("All recorded activity", "Вся записанная активность"),
    ("No dictations yet", "Пока нет диктовок"),
    ("Each dictation History keeps adds to your statistics", "Каждая диктовка, сохранённая в истории, попадает в статистику"),
    ("Dictations by hour", "Диктовки по часам"),
    ("{} vs. previous 7 days", "{} по сравнению с предыдущими 7 днями"),
    ("{} vs. previous 30 days", "{} по сравнению с предыдущими 30 днями"),
    ("Dictate today to keep your streak", "Продиктуйте сегодня, чтобы сохранить серию"),
    ("Longest streak", "Самая длинная серия"),
    ("Time saved compares dictating with typing at this speed", "Сэкономленное время сравнивает диктовку с набором на этой скорости"),
    ("Words per day", "Слов в день"),
    ("Words per week", "Слов в неделю"),
    ("Words per month", "Слов в месяц"),
    ("Words per day: {today} today, {best} on the best day", "Слов в день: сегодня {today}, {best} в лучший день"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Statistics", "Statisztika"),
    ("Week", "Hét"),
    ("Month", "Hónap"),
    ("All time", "Teljes"),
    ("Period", "Időszak"),
    ("Last 7 days, including today", "Az utolsó 7 nap, a mait is beleértve"),
    ("Last 30 days, including today", "Az utolsó 30 nap, a mait is beleértve"),
    ("All recorded activity", "Az összes rögzített tevékenység"),
    ("No dictations yet", "Még nincs diktálás"),
    ("Each dictation History keeps adds to your statistics", "Minden diktálás, amelyet az Előzmények megőriz, bekerül a statisztikába"),
    ("Dictations by hour", "Diktálások óránként"),
    ("{} vs. previous 7 days", "{} az előző 7 naphoz képest"),
    ("{} vs. previous 30 days", "{} az előző 30 naphoz képest"),
    ("Dictate today to keep your streak", "Diktálj ma, hogy megmaradjon a sorozat"),
    ("Longest streak", "Leghosszabb sorozat"),
    ("Time saved compares dictating with typing at this speed", "A megtakarított idő a diktálást az ilyen tempójú gépeléssel veti össze"),
    ("Words per day", "Szavak naponta"),
    ("Words per week", "Szavak hetente"),
    ("Words per month", "Szavak havonta"),
    ("Words per day: {today} today, {best} on the best day", "Szavak naponta: ma {today}, a legjobb napon {best}"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Statistics", "İstatistikler"),
    ("Week", "Hafta"),
    ("Month", "Ay"),
    ("All time", "Tüm zamanlar"),
    ("Period", "Dönem"),
    ("Last 7 days, including today", "Bugün dahil son 7 gün"),
    ("Last 30 days, including today", "Bugün dahil son 30 gün"),
    ("All recorded activity", "Kaydedilen tüm etkinlik"),
    ("No dictations yet", "Henüz dikte yok"),
    ("Each dictation History keeps adds to your statistics", "Geçmiş'in sakladığı her dikte istatistiklerinize eklenir"),
    ("Dictations by hour", "Saate göre dikteler"),
    ("{} vs. previous 7 days", "Önceki 7 güne göre {}"),
    ("{} vs. previous 30 days", "Önceki 30 güne göre {}"),
    ("Dictate today to keep your streak", "Serinizi korumak için bugün dikte edin"),
    ("Longest streak", "En uzun seri"),
    ("Time saved compares dictating with typing at this speed", "Kazanılan zaman, dikteyi bu hızda yazmakla karşılaştırır"),
    ("Words per day", "Günlük sözcük"),
    ("Words per week", "Haftalık sözcük"),
    ("Words per month", "Aylık sözcük"),
    ("Words per day: {today} today, {best} on the best day", "Günlük sözcük: bugün {today}, en iyi günde {best}"),
];
