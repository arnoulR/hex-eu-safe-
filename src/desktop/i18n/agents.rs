//! The Annotate pane's Agents section and its lab, kept in their own table
//! so the main, French, Portuguese, Russian, and Hungarian tables stay under
//! the source cap.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Agents", ["Agenci", "助手", "エージェント", "Agenten", "Agentes", "Агенти"]),
    ("Not found", ["Nie znaleziono", "未找到", "見つかりません", "Nicht gefunden", "No encontrado", "Не знайдено"]),
    ("Installed", ["Zainstalowano", "已安装", "インストール済み", "Installiert", "Instalado", "Встановлено"]),
    ("Update available", ["Dostępna aktualizacja", "有可用更新", "更新があります", "Aktualisierung verfügbar", "Actualización disponible", "Доступне оновлення"]),
    ("Managed elsewhere", ["Zarządzane gdzie indziej", "在其他位置管理", "別の場所で管理", "Anderswo verwaltet", "Gestionado en otro lugar", "Керується в іншому місці"]),
    ("Command-line tool", ["Narzędzie wiersza poleceń", "命令行工具", "コマンドラインツール", "Befehlszeilenwerkzeug", "Herramienta de línea de comandos", "Інструмент командного рядка"]),
    ("Installed at {}", ["Zainstalowano w {}", "已安装到 {}", "{} にインストール済み", "Installiert unter {}", "Instalado en {}", "Встановлено в {}"]),
    ("Owned by another program", ["Należy do innego programu", "属于另一个程序", "別のプログラムが所有", "Gehört zu einem anderen Programm", "Pertenece a otro programa", "Належить іншій програмі"]),
    ("{} isn't on your PATH", ["{} nie ma w PATH", "{} 不在你的 PATH 中", "{} が PATH にありません", "{} ist nicht in deinem PATH", "{} no está en tu PATH", "{} немає у вашому PATH"]),
    ("Move Hex to Applications first", ["Najpierw przenieś Hex do Aplikacji", "请先把 Hex 移到“应用程序”", "先に Hex をアプリケーションに移動してください", "Verschiebe Hex zuerst in den Ordner „Programme“", "Mueve Hex a Aplicaciones primero", "Спершу перемістіть Hex до «Програм»"]),
    ("Couldn't install the skill: {}", ["Nie udało się zainstalować umiejętności: {}", "无法安装技能：{}", "スキルをインストールできませんでした: {}", "Der Skill konnte nicht installiert werden: {}", "No se pudo instalar la habilidad: {}", "Не вдалося встановити навичку: {}"]),
    ("Couldn't link the command-line tool: {}", ["Nie udało się dodać narzędzia wiersza poleceń: {}", "无法链接命令行工具：{}", "コマンドラインツールをリンクできませんでした: {}", "Das Befehlszeilenwerkzeug konnte nicht verlinkt werden: {}", "No se pudo enlazar la herramienta de línea de comandos: {}", "Не вдалося додати інструмент командного рядка: {}"]),
];

/// Brazilian Portuguese, for the strings above.
#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Agents", "Agentes"),
    ("Not found", "Não encontrado"),
    ("Installed", "Instalado"),
    ("Update available", "Atualização disponível"),
    ("Managed elsewhere", "Gerenciado em outro lugar"),
    ("Command-line tool", "Ferramenta de linha de comando"),
    ("Installed at {}", "Instalado em {}"),
    ("Owned by another program", "Pertence a outro programa"),
    ("{} isn't on your PATH", "{} não está no seu PATH"),
    ("Move Hex to Applications first", "Mova o Hex para Aplicativos primeiro"),
    ("Couldn't install the skill: {}", "Não foi possível instalar a habilidade: {}"),
    ("Couldn't link the command-line tool: {}", "Não foi possível vincular a ferramenta de linha de comando: {}"),
];

/// French, for the strings above.
#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Agents", "Agents"),
    ("Not found", "Introuvable"),
    ("Installed", "Installé"),
    ("Update available", "Mise à jour disponible"),
    ("Managed elsewhere", "Géré ailleurs"),
    ("Command-line tool", "Outil en ligne de commande"),
    ("Installed at {}", "Installé dans {}"),
    ("Owned by another program", "Appartient à un autre programme"),
    ("{} isn't on your PATH", "{} n'est pas dans votre PATH"),
    ("Move Hex to Applications first", "Déplacez d'abord Hex dans Applications"),
    ("Couldn't install the skill: {}", "Impossible d'installer la compétence : {}"),
    ("Couldn't link the command-line tool: {}", "Impossible de lier l'outil en ligne de commande : {}"),
];

/// Russian, for the strings above.
#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Agents", "Агенты"),
    ("Not found", "Не найден"),
    ("Installed", "Установлено"),
    ("Update available", "Доступно обновление"),
    ("Managed elsewhere", "Управляется в другом месте"),
    ("Command-line tool", "Инструмент командной строки"),
    ("Installed at {}", "Установлено в {}"),
    ("Owned by another program", "Принадлежит другой программе"),
    ("{} isn't on your PATH", "{} нет в вашем PATH"),
    ("Move Hex to Applications first", "Сначала переместите Hex в «Программы»"),
    ("Couldn't install the skill: {}", "Не удалось установить навык: {}"),
    ("Couldn't link the command-line tool: {}", "Не удалось связать инструмент командной строки: {}"),
];

/// Hungarian, for the strings above.
#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Agents", "Ügynökök"),
    ("Not found", "Nem található"),
    ("Installed", "Telepítve"),
    ("Update available", "Frissítés érhető el"),
    ("Managed elsewhere", "Máshol kezelve"),
    ("Command-line tool", "Parancssori eszköz"),
    ("Installed at {}", "Telepítve: {}"),
    ("Owned by another program", "Egy másik program tulajdona"),
    ("{} isn't on your PATH", "{} nincs benne a PATH-ban"),
    ("Move Hex to Applications first", "Először helyezze át a Hexet az Alkalmazások mappába"),
    ("Couldn't install the skill: {}", "Nem sikerült telepíteni a készséget: {}"),
    ("Couldn't link the command-line tool: {}", "Nem sikerült összekapcsolni a parancssori eszközt: {}"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Agents", "Ajanlar"),
    ("Not found", "Bulunamadı"),
    ("Installed", "Yüklü"),
    ("Update available", "Güncelleme var"),
    ("Managed elsewhere", "Başka yerden yönetiliyor"),
    ("Command-line tool", "Komut satırı aracı"),
    ("Installed at {}", "Yüklendiği yer: {}"),
    ("Owned by another program", "Başka bir programa ait"),
    ("{} isn't on your PATH", "PATH'te yok: {}"),
    ("Move Hex to Applications first", "Önce Hex'i Uygulamalar klasörüne taşıyın"),
    ("Couldn't install the skill: {}", "Beceri yüklenemedi: {}"),
    ("Couldn't link the command-line tool: {}", "Komut satırı aracı bağlanamadı: {}"),
];
