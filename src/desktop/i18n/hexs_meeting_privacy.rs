//! HexS: the recording capsule's consent rows and notices, the chat and
//! invitation notices, and the retention choices and hint (see
//! `docs/hexs-eu-privacy.md`).
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Everyone agreed", ["Wszyscy się zgodzili", "所有人已同意", "全員が同意しました", "Alle haben zugestimmt", "Todos están de acuerdo", "Усі погодилися"]),
    ("Someone objects", ["Ktoś się sprzeciwia", "有人反对", "反対する人がいます", "Jemand widerspricht", "Alguien se opone", "Хтось заперечує"]),
    ("Copy notice for the chat", ["Kopiuj komunikat do czatu", "复制聊天提示", "チャット用の案内をコピー", "Hinweis für den Chat kopieren", "Copiar aviso para el chat", "Копіювати повідомлення для чату"]),
    ("Only your voice until everyone agrees", ["Tylko twój głos, dopóki wszyscy się nie zgodzą", "在所有人同意前仅录入你的声音", "全員が同意するまで自分の声のみ", "Nur deine Stimme, bis alle zustimmen", "Solo tu voz hasta que todos estén de acuerdo", "Лише ваш голос, доки всі не погодяться"]),
    ("Announced in the invite · ask everyone", ["Zapowiedziane w zaproszeniu · zapytaj wszystkich", "已在邀请中告知 · 请询问所有人", "招待で告知済み · 全員に確認", "In der Einladung angekündigt · alle fragen", "Anunciado en la invitación · pregunta a todos", "Оголошено в запрошенні · запитайте всіх"]),
    ("Others left out after an objection", ["Inni pominięci po sprzeciwie", "有人反对后已排除其他人", "反対があったため他の参加者を除外", "Andere nach Widerspruch ausgelassen", "Los demás quedan fuera tras una objeción", "Інших вилучено після заперечення"]),
    ("Note: I'm transcribing this meeting locally with HexS. Only the text is kept, for {} at most, and nobody else is recorded unless everyone agrees. Please say if you don't.", ["Uwaga: transkrybuję to spotkanie lokalnie za pomocą HexS. Zachowywany jest tylko tekst, najwyżej przez {}, i nikt inny nie jest nagrywany bez zgody wszystkich. Daj znać, jeśli się nie zgadzasz.", "提示：我正在用 HexS 在本地转写本次会议。只保留文字，最多 {}，除非所有人同意，否则不会录入其他人。如不同意请告诉我。", "お知らせ：この会議は HexS でローカルに文字起こししています。保存するのは文字だけで、最長 {} です。全員が同意しない限り他の人は記録されません。同意しない場合はお知らせください。", "Hinweis: Ich transkribiere dieses Meeting lokal mit HexS. Gespeichert wird nur der Text, höchstens {}, und niemand sonst wird aufgenommen, solange nicht alle zustimmen. Bitte sagt Bescheid, wenn ihr nicht einverstanden seid.", "Aviso: estoy transcribiendo esta reunión localmente con HexS. Solo se guarda el texto, como máximo {}, y no se graba a nadie más salvo que todos estén de acuerdo. Dilo si no lo estás.", "Увага: я локально транскрибую цю зустріч за допомогою HexS. Зберігається лише текст, не довше ніж {}, і нікого іншого не записують без згоди всіх. Скажіть, якщо ви не згодні."]),
    ("I'd like to transcribe this meeting locally with HexS. Only the text is kept, for {} at most. If you don't agree, please tell me before or at the start.", ["Chciałbym transkrybować to spotkanie lokalnie za pomocą HexS. Zachowywany jest tylko tekst, najwyżej przez {}. Jeśli się nie zgadzasz, powiedz mi przed spotkaniem lub na jego początku.", "我想用 HexS 在本地转写本次会议。只保留文字，最多 {}。如不同意，请在会前或开始时告诉我。", "この会議を HexS でローカルに文字起こししたいと思います。保存するのは文字だけで、最長 {} です。同意しない場合は、事前または開始時にお知らせください。", "Ich möchte dieses Meeting lokal mit HexS transkribieren. Gespeichert wird nur der Text, höchstens {}. Wenn du nicht einverstanden bist, sag mir bitte vorher oder zu Beginn Bescheid.", "Me gustaría transcribir esta reunión localmente con HexS. Solo se guarda el texto, como máximo {}. Si no estás de acuerdo, dímelo antes o al comienzo.", "Я хотів би локально транскрибувати цю зустріч за допомогою HexS. Зберігається лише текст, не довше ніж {}. Якщо ви не згодні, скажіть мені заздалегідь або на початку."]),
    ("Invitation notice", ["Informacja w zaproszeniu", "邀请提示", "招待の案内", "Hinweis für Einladungen", "Aviso para invitaciones", "Повідомлення для запрошень"]),
    ("Paste it into invitations so everyone knows beforehand. HexS notices the [HexS] marker.", ["Wklej do zaproszeń, aby wszyscy wiedzieli wcześniej. HexS rozpoznaje znacznik [HexS].", "粘贴到邀请中，让所有人提前知道。HexS 会识别 [HexS] 标记。", "招待に貼り付けて全員に事前に知らせます。HexS は [HexS] の印を認識します。", "In Einladungen einfügen, damit alle es vorher wissen. HexS erkennt die Markierung [HexS].", "Pégalo en las invitaciones para que todos lo sepan de antemano. HexS reconoce la marca [HexS].", "Вставте в запрошення, щоб усі знали заздалегідь. HexS розпізнає позначку [HexS]."]),
    ("Deletes meetings and their exported Markdown for good. Audio is deleted once the transcript is done.", ["Trwale usuwa spotkania i ich wyeksportowany Markdown. Dźwięk jest usuwany po ukończeniu transkrypcji.", "永久删除会议及其导出的 Markdown。转写完成后即删除音频。", "会議とエクスポートした Markdown を完全に削除します。音声は文字起こしの完了後に削除されます。", "Löscht Meetings samt exportiertem Markdown endgültig. Audio wird gelöscht, sobald das Transkript fertig ist.", "Elimina definitivamente las reuniones y su Markdown exportado. El audio se elimina cuando termina la transcripción.", "Остаточно видаляє зустрічі та їхній експортований Markdown. Аудіо видаляється, щойно транскрипцію завершено."]),
    ("90 days", ["90 dni", "90 天", "90 日間", "90 Tage", "90 días", "90 днів"]),
    ("180 days", ["180 dni", "180 天", "180 日間", "180 Tage", "180 días", "180 днів"]),
    ("365 days", ["365 dni", "365 天", "365 日間", "365 Tage", "365 días", "365 днів"]),
];

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Everyone agreed", "Tout le monde a accepté"),
    ("Someone objects", "Quelqu’un s’y oppose"),
    ("Copy notice for the chat", "Copier l’avis pour le chat"),
    (
        "Only your voice until everyone agrees",
        "Seulement votre voix jusqu’à l’accord de tous",
    ),
    (
        "Announced in the invite · ask everyone",
        "Annoncé dans l’invitation · demandez à tous",
    ),
    (
        "Others left out after an objection",
        "Les autres exclus après une opposition",
    ),
    (
        "Note: I'm transcribing this meeting locally with HexS. Only the text is kept, for {} at most, and nobody else is recorded unless everyone agrees. Please say if you don't.",
        "Info : je transcris cette réunion en local avec HexS. Seul le texte est conservé, {} au plus, et personne d’autre n’est enregistré sans l’accord de tous. Dites-le si vous n’êtes pas d’accord.",
    ),
    (
        "I'd like to transcribe this meeting locally with HexS. Only the text is kept, for {} at most. If you don't agree, please tell me before or at the start.",
        "J’aimerais transcrire cette réunion en local avec HexS. Seul le texte est conservé, {} au plus. Si vous n’êtes pas d’accord, dites-le-moi avant ou au début.",
    ),
    ("Invitation notice", "Avis pour les invitations"),
    (
        "Paste it into invitations so everyone knows beforehand. HexS notices the [HexS] marker.",
        "Collez-le dans les invitations pour prévenir tout le monde. HexS reconnaît la marque [HexS].",
    ),
    (
        "Deletes meetings and their exported Markdown for good. Audio is deleted once the transcript is done.",
        "Supprime définitivement les réunions et leur Markdown exporté. L’audio est supprimé dès la fin de la transcription.",
    ),
    ("90 days", "90 jours"),
    ("180 days", "180 jours"),
    ("365 days", "365 jours"),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Everyone agreed", "Todos concordaram"),
    ("Someone objects", "Alguém se opõe"),
    ("Copy notice for the chat", "Copiar aviso para o chat"),
    (
        "Only your voice until everyone agrees",
        "Só a sua voz até todos concordarem",
    ),
    (
        "Announced in the invite · ask everyone",
        "Anunciado no convite · pergunte a todos",
    ),
    (
        "Others left out after an objection",
        "Outros excluídos após uma objeção",
    ),
    (
        "Note: I'm transcribing this meeting locally with HexS. Only the text is kept, for {} at most, and nobody else is recorded unless everyone agrees. Please say if you don't.",
        "Aviso: estou transcrevendo esta reunião localmente com o HexS. Só o texto é guardado, por no máximo {}, e ninguém mais é gravado sem que todos concordem. Avise se não concordar.",
    ),
    (
        "I'd like to transcribe this meeting locally with HexS. Only the text is kept, for {} at most. If you don't agree, please tell me before or at the start.",
        "Gostaria de transcrever esta reunião localmente com o HexS. Só o texto é guardado, por no máximo {}. Se não concordar, avise antes ou no início.",
    ),
    ("Invitation notice", "Aviso para convites"),
    (
        "Paste it into invitations so everyone knows beforehand. HexS notices the [HexS] marker.",
        "Cole nos convites para que todos saibam antes. O HexS reconhece a marca [HexS].",
    ),
    (
        "Deletes meetings and their exported Markdown for good. Audio is deleted once the transcript is done.",
        "Exclui definitivamente as reuniões e o Markdown exportado. O áudio é excluído quando a transcrição termina.",
    ),
    ("90 days", "90 dias"),
    ("180 days", "180 dias"),
    ("365 days", "365 dias"),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Everyone agreed", "Все согласились"),
    ("Someone objects", "Кто-то возражает"),
    (
        "Copy notice for the chat",
        "Копировать уведомление для чата",
    ),
    (
        "Only your voice until everyone agrees",
        "Только ваш голос, пока все не согласятся",
    ),
    (
        "Announced in the invite · ask everyone",
        "Объявлено в приглашении · спросите всех",
    ),
    (
        "Others left out after an objection",
        "Остальные исключены после возражения",
    ),
    (
        "Note: I'm transcribing this meeting locally with HexS. Only the text is kept, for {} at most, and nobody else is recorded unless everyone agrees. Please say if you don't.",
        "Внимание: я локально транскрибирую эту встречу с помощью HexS. Сохраняется только текст, не дольше {}, и никто другой не записывается без согласия всех. Скажите, если вы не согласны.",
    ),
    (
        "I'd like to transcribe this meeting locally with HexS. Only the text is kept, for {} at most. If you don't agree, please tell me before or at the start.",
        "Я хотел бы локально транскрибировать эту встречу с помощью HexS. Сохраняется только текст, не дольше {}. Если вы не согласны, скажите мне заранее или в начале.",
    ),
    ("Invitation notice", "Уведомление для приглашений"),
    (
        "Paste it into invitations so everyone knows beforehand. HexS notices the [HexS] marker.",
        "Вставьте в приглашения, чтобы все знали заранее. HexS распознаёт метку [HexS].",
    ),
    (
        "Deletes meetings and their exported Markdown for good. Audio is deleted once the transcript is done.",
        "Окончательно удаляет встречи и их экспортированный Markdown. Аудио удаляется после завершения транскрипции.",
    ),
    ("90 days", "90 дней"),
    ("180 days", "180 дней"),
    ("365 days", "365 дней"),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Everyone agreed", "Mindenki beleegyezett"),
    ("Someone objects", "Valaki tiltakozik"),
    ("Copy notice for the chat", "Értesítés másolása a csevegőbe"),
    (
        "Only your voice until everyone agrees",
        "Csak a te hangod, amíg mindenki bele nem egyezik",
    ),
    (
        "Announced in the invite · ask everyone",
        "A meghívóban jelezve · kérdezz meg mindenkit",
    ),
    (
        "Others left out after an objection",
        "Tiltakozás után a többiek kihagyva",
    ),
    (
        "Note: I'm transcribing this meeting locally with HexS. Only the text is kept, for {} at most, and nobody else is recorded unless everyone agrees. Please say if you don't.",
        "Megjegyzés: ezt a megbeszélést helyben átírom a HexS-szel. Csak a szöveg marad meg, legfeljebb {}, és senki mást nem rögzítek, hacsak mindenki bele nem egyezik. Szólj, ha nem értesz egyet.",
    ),
    (
        "I'd like to transcribe this meeting locally with HexS. Only the text is kept, for {} at most. If you don't agree, please tell me before or at the start.",
        "Szeretném ezt a megbeszélést helyben átírni a HexS-szel. Csak a szöveg marad meg, legfeljebb {}. Ha nem értesz egyet, szólj előtte vagy az elején.",
    ),
    ("Invitation notice", "Értesítés meghívókhoz"),
    (
        "Paste it into invitations so everyone knows beforehand. HexS notices the [HexS] marker.",
        "Illeszd be a meghívókba, hogy mindenki előre tudjon róla. A HexS felismeri a [HexS] jelölést.",
    ),
    (
        "Deletes meetings and their exported Markdown for good. Audio is deleted once the transcript is done.",
        "Véglegesen törli a megbeszéléseket és az exportált Markdownt. A hang az átirat elkészülte után törlődik.",
    ),
    ("90 days", "90 nap"),
    ("180 days", "180 nap"),
    ("365 days", "365 nap"),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Everyone agreed", "Herkes kabul etti"),
    ("Someone objects", "Biri itiraz ediyor"),
    ("Copy notice for the chat", "Sohbet için bildirimi kopyala"),
    (
        "Only your voice until everyone agrees",
        "Herkes kabul edene kadar yalnızca senin sesin",
    ),
    (
        "Announced in the invite · ask everyone",
        "Davette duyuruldu · herkese sor",
    ),
    (
        "Others left out after an objection",
        "İtirazdan sonra diğerleri dışarıda",
    ),
    (
        "Note: I'm transcribing this meeting locally with HexS. Only the text is kept, for {} at most, and nobody else is recorded unless everyone agrees. Please say if you don't.",
        "Not: Bu toplantıyı HexS ile yerel olarak yazıya döküyorum. Yalnızca metin saklanır, en fazla {}, ve herkes kabul etmedikçe başka kimse kaydedilmez. Kabul etmiyorsan lütfen söyle.",
    ),
    (
        "I'd like to transcribe this meeting locally with HexS. Only the text is kept, for {} at most. If you don't agree, please tell me before or at the start.",
        "Bu toplantıyı HexS ile yerel olarak yazıya dökmek istiyorum. Yalnızca metin saklanır, en fazla {}. Kabul etmiyorsan lütfen önceden veya başta söyle.",
    ),
    ("Invitation notice", "Davet bildirimi"),
    (
        "Paste it into invitations so everyone knows beforehand. HexS notices the [HexS] marker.",
        "Herkes önceden bilsin diye davetlere yapıştır. HexS [HexS] işaretini tanır.",
    ),
    (
        "Deletes meetings and their exported Markdown for good. Audio is deleted once the transcript is done.",
        "Toplantıları ve dışa aktarılan Markdown'u kalıcı olarak siler. Ses, döküm bitince silinir.",
    ),
    ("90 days", "90 gün"),
    ("180 days", "180 gün"),
    ("365 days", "365 gün"),
];
