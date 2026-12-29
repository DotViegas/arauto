//! The sentences of the panel in this language, as `(English, translation)`.

pub(super) const PAIRS: &[(&str, &str)] = &[
    ("Panel", "Панель"),
    ("Language", "Язык"),
    ("Change", "Сменить"),
    ("R", "Ч"),
    ("S", "О"),
    ("M", "И"),
    ("W", "П"),
    ("Waiting for the device…", "Ожидание устройства…"),
    ("Sign in with a passkey", "Войти с ключом доступа"),
    ("Installation code", "Код установки"),
    ("Continue", "Продолжить"),
    ("Sign out", "Выйти"),
    ("Alerts", "Оповещения"),
    ("Unknown devices", "Неизвестные устройства"),
    (
        "{n} presented a valid credential the database does not explain. The way back for each one is a new invite. See them with {command}.",
        "Устройств, предъявивших действительные учётные данные, которых база данных не объясняет: {n}. Вернуть каждое из них можно только новым приглашением. Посмотреть их: {command}.",
    ),
    (
        "More alerts: {n}. See them all with {command}.",
        "Ещё оповещений: {n}. Посмотреть все: {command}.",
    ),
    ("Accesses", "Доступы"),
    ("none", "нет"),
    (
        "Connected: {connected} · Waiting: {waiting} · On alert: {stopped}",
        "Подключено: {connected} · В ожидании: {waiting} · С оповещением: {stopped}",
    ),
    ("Connect Hermes", "Подключить Hermes"),
    ("State", "Состояние"),
    ("Numbers", "Номера"),
    ("Connector", "Коннектор"),
    ("Seen", "На связи"),
    ("Actions", "Действия"),
    ("yes", "да"),
    ("no", "нет"),
    ("Connect", "Подключить"),
    ("Reconnect", "Переподключить"),
    ("Revoke", "Отозвать"),
    ("Engine", "Движок"),
    (
        "There is no engine yet. Set it with {command}.",
        "Движка пока нет. Задайте его командой {command}.",
    ),
    ("Alias", "Псевдоним"),
    ("Number", "Номер"),
    ("Hermes with access", "Hermes с доступом"),
    ("Last message", "Последнее сообщение"),
    (
        "The last message is shown only by its time, never its content. The panel lists what goes through the hub: other linked devices of the same number only show on the phone.",
        "Для последнего сообщения показывается только время, содержимое — никогда. Панель показывает то, что проходит через хаб: другие связанные устройства того же номера видны только в телефоне.",
    ),
    (
        "Hermes in the rows, numbers in the columns. Click a cell to change it.",
        "В строках — Hermes, в столбцах — номера. Нажмите на ячейку, чтобы изменить её.",
    ),
    ("Connect a Hermes first.", "Сначала подключите Hermes."),
    ("Add a WhatsApp first.", "Сначала добавьте WhatsApp."),
    ("(accesses kept)", "(доступы сохранены)"),
    ("no access", "нет доступа"),
    (
        "{r} read · {s} send · {m} modify · {w} be woken.",
        "{r} читать · {s} отправлять · {m} изменять · {w} пробуждаться.",
    ),
    ("Saved: {what}", "Сохранено: {what}"),
    (
        "Warnings that block nothing",
        "Предупреждения, которые ничего не блокируют",
    ),
    (
        "That code did not work. Use the latest one: the one in the last block of the log, or one issued on the hub's server.",
        "Этот код не подошёл. Используйте самый последний: тот, что в последнем блоке журнала, или выпущенный на сервере хаба.",
    ),
    (
        "The hub did not accept this passkey. Try again.",
        "Хаб не принял этот ключ доступа. Попробуйте ещё раз.",
    ),
    (
        "Your panel session ended. Type the latest code to pick up where you left off.",
        "Сеанс панели завершился. Введите самый последний код, чтобы продолжить с того места, где остановились.",
    ),
    (
        "This browser cannot use a passkey here. Open the panel in an up-to-date browser, directly at its address (not inside another app).",
        "Этот браузер здесь не может использовать ключ доступа. Откройте панель в актуальном браузере, напрямую по её адресу (а не внутри другого приложения).",
    ),
    (
        "The passkey was not created: the request was cancelled or took too long. Just try again.",
        "Ключ доступа не создан: запрос был отменён или занял слишком много времени. Просто попробуйте ещё раз.",
    ),
    (
        "No passkey was used. If it is not on this device, use the device or the password manager where you created it, or open “Lost your passkey?”.",
        "Ключ доступа не использовался. Если его нет на этом устройстве, используйте устройство или менеджер паролей, где вы его создали, либо откройте «Потеряли ключ доступа?».",
    ),
    ("Passkey", "Ключ доступа"),
    ("Check", "Проверка"),
    (
        "Welcome to your Arauto hub",
        "Добро пожаловать в ваш хаб Arauto",
    ),
    (
        "Let's set up your first access. It takes three quick steps, and you only do it once.",
        "Настроим первый вход. Это три быстрых шага, и выполнить их нужно только один раз.",
    ),
    (
        "Step 1 · Confirm it is you",
        "Шаг 1 · Подтвердите, что это вы",
    ),
    (
        "When the hub started, it wrote an installation code in its own log. Only whoever looks after the server sees that log: that is how the hub knows it is you.",
        "Когда хаб запустился, он записал код установки в свой журнал. Видеть этот журнал может только тот, кто обслуживает сервер: так хаб понимает, что это вы.",
    ),
    ("Where to find the code:", "Где найти код:"),
    (
        "In Easypanel, open the service of the hub and go to Logs. (With Docker: {command})",
        "В Easypanel откройте сервис хаба и перейдите в Logs. (Через Docker: {command})",
    ),
    (
        "Find the ARAUTO FIRST ACCESS block: the newest one is the last, at the bottom of the log. Copy its code.",
        "Найдите блок ARAUTO FIRST ACCESS: самый новый — последний, в самом конце журнала. Скопируйте его код.",
    ),
    ("Paste the code here:", "Вставьте код сюда:"),
    (
        "The code does not expire and works only once. If the hub restarts, it writes a new one: always use the latest.",
        "У кода нет срока действия, и он работает только один раз. Если хаб перезапустится, он запишет новый: всегда используйте самый последний.",
    ),
    (
        "Cannot open the log? On the hub's server, run {command}. Careful: that new code cancels the one in the log.",
        "Не получается открыть журнал? На сервере хаба выполните {command}. Внимание: этот новый код отменяет код из журнала.",
    ),
    ("Good to have you back", "Рады снова видеть вас"),
    (
        "Enter with your passkey: the fingerprint, the face or the PIN of this device, or your password manager.",
        "Войдите с ключом доступа: отпечатком пальца, лицом или PIN-кодом этого устройства либо через менеджер паролей.",
    ),
    ("Lost your passkey?", "Потеряли ключ доступа?"),
    (
        "No problem. On the hub's server, run {command}. It shows a code valid for 10 minutes: type it here and create a new passkey.",
        "Ничего страшного. На сервере хаба выполните {command}. Команда покажет код, действующий 10 минут: введите его здесь и создайте новый ключ доступа.",
    ),
    (
        "Code accepted! Now, create your passkey",
        "Код принят! Теперь создайте ключ доступа",
    ),
    (
        "It is how you will enter the panel from now on, with no password to remember.",
        "С его помощью вы теперь будете входить в панель, и запоминать пароль не нужно.",
    ),
    (
        "The passkey stays on this device or in your password manager, and opens with your fingerprint, your face or the PIN of the device. The hub keeps only what checks the passkey: there is no password to leak.",
        "Ключ доступа хранится на этом устройстве или в менеджере паролей и открывается отпечатком пальца, лицом или PIN-кодом устройства. Хаб хранит только то, чем ключ проверяется: пароля, который мог бы утечь, нет.",
    ),
    (
        "It will work at this address:",
        "Он будет работать по этому адресу:",
    ),
    ("Create my passkey", "Создать мой ключ доступа"),
    (
        "If you use a password manager, the passkey can go along to your other devices.",
        "Если вы пользуетесь менеджером паролей, ключ доступа может появиться и на других ваших устройствах.",
    ),
    (
        "Left this page by accident? Type the same code again: it is only spent when the passkey is created.",
        "Случайно покинули эту страницу? Введите тот же код ещё раз: он расходуется только при создании ключа доступа.",
    ),
    ("Check the installation", "Проверить установку"),
    ("Name", "Имя"),
    ("Code", "Код"),
    ("Done", "Готово"),
    ("Invite issued", "Приглашение выпущено"),
    (
        "A device used the invite",
        "Устройство использовало приглашение",
    ),
    (
        "Code checked and request approved",
        "Код проверен, запрос одобрен",
    ),
    (
        "The connector confirmed its first credential",
        "Коннектор подтвердил свои первые учётные данные",
    ),
    (
        "A device used the invite, from {address}",
        "Устройство использовало приглашение, адрес: {address}",
    ),
    ("waiting…", "ожидание…"),
    (
        "Preparing a secure connection",
        "Подготовка защищённого подключения",
    ),
    (
        "The hub drew the invite of {name}.",
        "Хаб сгенерировал приглашение для {name}.",
    ),
    (
        "Invite for {name} · valid for another {time} · until {deadline} · single use",
        "Приглашение для {name} · действует ещё {time} · до {deadline} · одноразовое",
    ),
    ("Copied", "Скопировано"),
    (
        "Click the block to copy it.",
        "Нажмите на блок, чтобы скопировать его.",
    ),
    (
        "Select the whole text and copy it.",
        "Выделите весь текст и скопируйте его.",
    ),
    (
        "It only appears here, once.",
        "Он показывается только здесь и только один раз.",
    ),
    (
        "The invite issued before was cancelled.",
        "Выпущенное ранее приглашение отменено.",
    ),
    (
        "The request that was in progress was closed.",
        "Незавершённый запрос закрыт.",
    ),
    (
        "The device in use keeps working until the new one confirms its first credential.",
        "Используемое устройство продолжает работать, пока новое не подтвердит свои первые учётные данные.",
    ),
    (
        "This hub has no connector to serve",
        "У этого хаба нет коннектора для раздачи",
    ),
    (
        "A device used the invite of {name}",
        "Устройство использовало приглашение для {name}",
    ),
    ("unknown", "неизвестен"),
    ("Seen by the hub", "Что видел хаб"),
    ("address {address}, {when}", "адрес: {address}, {when}"),
    ("Said by the device", "Что сообщило устройство"),
    (
        "Last use of the current device: {when}, from {address}. Do you recognize it?",
        "Последнее использование текущего устройства: {when}, адрес: {address}. Вы его узнаёте?",
    ),
    (
        "Last use of the current device: {when}. Do you recognize it?",
        "Последнее использование текущего устройства: {when}. Вы его узнаёте?",
    ),
    ("I recognize it", "Узнаю"),
    ("I do not recognize it", "Не узнаю"),
    ("Verification code", "Проверочный код"),
    (
        "The request of {name} was denied",
        "Запрос Hermes {name} отклонён",
    ),
    (
        "The code was typed wrong for the fifth time. To connect, issue another invite.",
        "Код введён неверно в пятый раз. Чтобы подключить, выпустите другое приглашение.",
    ),
    (
        "The request of {name} expired",
        "Срок запроса Hermes {name} истёк",
    ),
    (
        "The 10 minutes to type the code passed. To connect, issue another invite.",
        "10 минут на ввод кода истекли. Чтобы подключить, выпустите другое приглашение.",
    ),
    (
        "The identity of {name} was copied",
        "Идентичность Hermes {name} скопирована",
    ),
    (
        "Two devices showed up with the same identity before the approval, and the request was stopped. To connect, issue another invite.",
        "До одобрения появились два устройства с одной и той же идентичностью, и запрос был остановлен. Чтобы подключить, выпустите другое приглашение.",
    ),
    (
        "{name} has no invite and no request waiting",
        "У Hermes {name} нет ни приглашения, ни ожидающего запроса",
    ),
    ("{name} is connected", "Hermes {name} подключён"),
    ("{name} was approved", "Hermes {name} одобрен"),
    (
        "What it may do on each number is in the Accesses tab.",
        "Что ему разрешено на каждом номере, указано на вкладке «Доступы».",
    ),
    (
        "As soon as the connector confirms, it shows as connected. The accesses it already had apply to this device again.",
        "Как только коннектор подтвердит, он будет показан как подключённый. Доступы, которые у него уже были, снова действуют для этого устройства.",
    ),
    (
        "As soon as the connector confirms, it shows as connected. It has no access to any number yet.",
        "Как только коннектор подтвердит, он будет показан как подключённый. Доступа ни к одному номеру у него пока нет.",
    ),
    (
        "The hub did not do what was asked",
        "Хаб не выполнил запрошенное",
    ),
    ("Issue invite", "Выпустить приглашение"),
    ("Cancel", "Отмена"),
    ("Next step", "Следующий шаг"),
    (
        "The invite is valid for another {time}. This screen refreshes by itself.",
        "Приглашение действует ещё {time}. Этот экран обновляется сам.",
    ),
    ("Approve", "Одобрить"),
    ("Deny", "Отклонить"),
    (
        "Confirm within {time}.",
        "Осталось времени на подтверждение: {time}.",
    ),
    ("Issue another invite", "Выпустить другое приглашение"),
    ("Close", "Закрыть"),
    ("See accesses", "Посмотреть доступы"),
    ("Finish", "Завершить"),
    ("Copied to the clipboard.", "Скопировано в буфер обмена."),
    (
        "The text is selected. Copy it with Ctrl+C.",
        "Текст выделен. Скопируйте его сочетанием Ctrl+C.",
    ),
    ("Reconnect {name}", "Переподключить {name}"),
    ("Connect {name}", "Подключить {name}"),
    ("Steps", "Шаги"),
    ("How it works:", "Как это работает:"),
    (
        "Being woken requires reading. Nothing was saved.",
        "Чтобы пробуждаться, нужно право читать. Ничего не сохранено.",
    ),
    (
        "Starting chats requires sending and the scope \"every chat\". Nothing was saved.",
        "Чтобы начинать чаты, нужны право отправлять и область «все чаты». Ничего не сохранено.",
    ),
    (
        "The wait before waking goes from 0 to 60 seconds. Nothing was saved.",
        "Ожидание перед пробуждением — от 0 до 60 секунд. Ничего не сохранено.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the access in the matrix.",
        "В хабе произошёл сбой. Посмотрите журнал хаба и проверьте доступ в матрице.",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub.",
        "База данных восстановлена из более старой резервной копии, и хаб это ещё не обработал. Ничего не записано. Перезапустите хаб.",
    ),
    (
        "The Hermes {hermes} has no access to the number {number}.",
        "У Hermes {hermes} нет доступа к номеру {number}.",
    ),
    (
        "The Hermes {hermes} only reaches the chosen chats of the number {number}. Chats with a line: {lines}.",
        "Hermes {hermes} достаёт только до выбранных чатов номера {number}. Чаты со строкой: {lines}.",
    ),
    (
        "The Hermes {hermes} on the number {number}, in every chat:",
        "Hermes {hermes} на номере {number}, во всех чатах:",
    ),
    ("reads", "читает"),
    ("does not read", "не читает"),
    ("sends", "отправляет"),
    ("does not send", "не отправляет"),
    ("modifies", "изменяет"),
    ("does not modify", "не изменяет"),
    (
        "is woken after {seconds} s of silence",
        "пробуждается после {seconds} с тишины",
    ),
    ("is not woken", "не пробуждается"),
    ("may start chats", "может начинать чаты"),
    (
        "chats with their own rule: {lines}",
        "чаты со своим правилом: {lines}",
    ),
    (
        "{hermes} on the number {number}",
        "{hermes} на номере {number}",
    ),
    ("Where it applies", "Где действует"),
    (
        "Every chat, including the ones that come later",
        "Все чаты, включая те, что появятся позже",
    ),
    ("Only chosen chats", "Только выбранные чаты"),
    (
        "With \"only chosen chats\", only the chats that have a line of their own exist for the Hermes, and what it may do in each one comes from the line. The lines are still created with the {command} command. Today: {lines}.",
        "При варианте «только выбранные чаты» для Hermes существуют лишь чаты, у которых есть своя строка, и что ему разрешено в каждом из них, определяет эта строка. Строки пока создаются командой {command}. Сегодня: {lines}.",
    ),
    ("What it may do", "Что ему разрешено"),
    ("Read", "Читать"),
    (
        "see chats and messages, search, download files",
        "видеть чаты и сообщения, искать, скачивать файлы",
    ),
    ("Send", "Отправлять"),
    (
        "write, react, mark as read",
        "писать, ставить реакции, отмечать как прочитанное",
    ),
    ("Modify", "Изменять"),
    (
        "edit and delete what already exists",
        "редактировать и удалять то, что уже существует",
    ),
    ("Be woken", "Пробуждаться"),
    (
        "the hub gives notice when a message arrives (requires reading). Turning it off also turns it off in the chats of this access that have their own rule.",
        "хаб даёт уведомление, когда приходит сообщение (нужно право читать). Если его выключить, он выключается и в чатах этого доступа, у которых есть собственное правило.",
    ),
    ("Wait", "Ожидание"),
    (
        "seconds of silence before waking",
        "секунд тишины перед пробуждением",
    ),
    (
        "May start a chat with someone who never talked to the number (requires sending and every chat)",
        "Может начать чат с тем, кто никогда не общался с этим номером (нужны право отправлять и все чаты)",
    ),
    ("Today:", "Сегодня:"),
    ("Save", "Сохранить"),
    (
        "It applies from the next call, with nothing to restart. With no verb marked, the access is removed.",
        "Действует со следующего вызова, перезапускать ничего не нужно. Если не отмечено ни одного действия, доступ удаляется.",
    ),
    ("Revoke {name}", "Отозвать {name}"),
    (
        "Revoking closes the Hermes in the hub: the device in use, the request in progress and the issued invite. The channel drops within seconds.",
        "Отзыв закрывает Hermes в хабе: используемое устройство, незавершённый запрос и выпущенное приглашение. Канал обрывается за несколько секунд.",
    ),
    (
        "The accesses are kept and apply again when a new device is connected. The only way back is a new invite.",
        "Доступы сохраняются и снова действуют, когда подключается новое устройство. Вернуться можно только по новому приглашению.",
    ),
    ("never", "никогда"),
    ("now", "сейчас"),
    ("{n} min ago", "{n} мин назад"),
    ("{n} h ago", "{n} ч назад"),
    ("{n} d ago", "{n} дн. назад"),
    (
        "a credential that had already been swapped was presented",
        "предъявлены учётные данные, которые уже были заменены",
    ),
    (
        "two connections at the same time",
        "два подключения одновременно",
    ),
    (
        "the credential could not be read",
        "учётные данные не удалось прочитать",
    ),
    (
        "the last use was not recognized on the reconnect",
        "последнее использование не было узнано при переподключении",
    ),
    (
        "the identity was copied before the approval",
        "идентичность скопирована до одобрения",
    ),
    (
        "the hub no longer trusts the credential",
        "хаб больше не доверяет учётным данным",
    ),
    ("Waiting for your code", "Ожидает ваш код"),
    (
        "Approved, waiting for the connector",
        "Одобрен, ожидает коннектор",
    ),
    ("Waiting for the Hermes", "Ожидает Hermes"),
    ("Connected", "Подключён"),
    ("Disconnected", "Отключён"),
    ("In quarantine", "В карантине"),
    ("Suspended", "Приостановлен"),
    ("No device", "Нет устройства"),
    ("a Hermes", "Hermes с неизвестным именем"),
    ("Invite", "Приглашение"),
    (
        "another device tried to use the invite of {hermes}. The block ended up somewhere else. The first request still stands.",
        "другое устройство попыталось использовать приглашение для {hermes}. Блок попал куда-то ещё. Первый запрос остаётся в силе.",
    ),
    ("Identity copied", "Идентичность скопирована"),
    (
        "the identity of {hermes} was copied before the approval. The request was denied.",
        "идентичность, выданная для {hermes}, скопирована до одобрения. Запрос отклонён.",
    ),
    ("Hermes in quarantine", "Hermes в карантине"),
    (
        "{hermes}. Reason: {reason}.",
        "{hermes}. Причина: {reason}.",
    ),
    ("Suspected copy", "Подозрение на копию"),
    (
        "the last use of {hermes} was not recognized on the reconnect.",
        "при переподключении {hermes} последнее использование не было узнано.",
    ),
    ("Connection taken", "Подключение перехвачено"),
    (
        "the connection of {hermes} was taken by another one.",
        "подключение, которое держал {hermes}, перехвачено другим подключением.",
    ),
    ("Agent sign-in", "Вход агента"),
    (
        "The sign-in of {name} was used twice: the hub ended it. Approve a new sign-in if it was you.",
        "Вход {name} использовали дважды: хаб его завершил. Если это были вы, одобрите новый вход.",
    ),
    ("Closing", "Закрытие"),
    (
        "{hermes} asked for its own closing.",
        "{hermes} сам запросил своё закрытие.",
    ),
    ("Reuse", "Повторное использование"),
    (
        "a copy of {hermes} was used before the closing.",
        "до закрытия использовалась копия {hermes}.",
    ),
    ("Unconfirmed swaps", "Неподтверждённые замены"),
    (
        "{hermes} received credentials and did not confirm them, three times in 24 hours. It may be a bad network, or someone trying a copy.",
        "{hermes} получил учётные данные и не подтвердил их — трижды за 24 часа. Возможно, плохая сеть, или кто-то пробует копию.",
    ),
    ("Audit mark", "Отметка аудита"),
    (
        "a security event was written and the mark outside the database did not follow.",
        "событие безопасности записано, а отметка вне базы данных за ним не последовала.",
    ),
    (
        "the version of the engine is not one the hub has checked.",
        "версия движка не входит в число проверенных хабом.",
    ),
    (
        "an engine session had another configuration, and the hub applied its own.",
        "у сеанса движка была другая конфигурация, и хаб применил свою.",
    ),
    (
        "the engine refused the key of the hub. Restart the engine: it reads its key only when it starts.",
        "движок отклонил ключ хаба. Перезапустите движок: он читает свой ключ только при запуске.",
    ),
    (
        "the engine refused the key of the hub. Set its key again with {command}.",
        "движок отклонил ключ хаба. Задайте его ключ заново командой {command}.",
    ),
    ("Number swapped", "Номер подменён"),
    (
        "the phone that paired belongs to a different number from the one given. The accesses stay stopped until you decide.",
        "привязанный телефон относится к другому номеру, а не к указанному. Доступы остановлены, пока вы не примете решение.",
    ),
    ("Address: {address}.", "Адрес: {address}."),
    ("an unknown date", "неизвестна"),
    (
        "The hub came back from a backup of {date}. What was approved, revoked, reconnected or changed in the accesses after that is lost. Reconnect each Hermes and check the accesses.",
        "Хаб восстановлен из резервной копии. Дата копии: {date}. Всё, что после этого было одобрено, отозвано, переподключено или изменено в доступах, потеряно. Переподключите каждый Hermes и проверьте доступы.",
    ),
    (
        "The hub came back from a backup. {name} is suspended and only comes back with a new invite: reconnect or revoke it. There is no \"reactivate\".",
        "Хаб восстановлен из резервной копии. Hermes {name} приостановлен и вернётся только по новому приглашению: переподключите или отзовите его. Действия «активировать снова» нет.",
    ),
    (
        "The hub no longer trusts the credential of {name}. Reason: {reason}. Its access is stopped. Ways out: reconnect or revoke. There is no \"release\".",
        "Хаб больше не доверяет учётным данным Hermes {name}. Причина: {reason}. Его доступ остановлен. Выходы: переподключить или отозвать. Действия «освободить» нет.",
    ),
    ("Not paired", "Не привязан"),
    ("Pairing", "Привязка"),
    ("Reconnecting", "Переподключение"),
    ("Failed", "Сбой"),
    ("Removed", "Удалён"),
    ("version {version}, checked", "версия {version}, проверена"),
    (
        "version {version}, not checked by the hub",
        "версия {version}, не проверена хабом",
    ),
    ("version not read yet", "версия ещё не прочитана"),
    ("last answer {when}", "последний ответ: {when}"),
    ("has not answered yet", "ещё не отвечал"),
    ("all", "все"),
    ("all · own rules: {n}", "все · своих правил: {n}"),
    ("chosen chats: {n}", "выбранные чаты: {n}"),
    (
        "{alias}: {n} Hermes are woken in the same chats.",
        "{alias}: в одних и тех же чатах пробуждаются несколько Hermes, всего {n}.",
    ),
    (
        "{alias}: {n} Hermes send in the same chats.",
        "{alias}: в одних и тех же чатах отправляют несколько Hermes, всего {n}.",
    ),
    (
        "There already is a Hermes with that name. To link another device to it, use the button on its line.",
        "Hermes с таким именем уже есть. Чтобы связать с ним другое устройство, используйте кнопку в его строке.",
    ),
    (
        "That name belonged to a Hermes that was removed, and a name is never reused. Choose another.",
        "Это имя принадлежало удалённому Hermes, а имена никогда не используются повторно. Выберите другое.",
    ),
    (
        "Before the code, say whether you recognize the last use of the current device. Nothing was counted.",
        "Прежде чем вводить код, ответьте, узнаёте ли вы последнее использование текущего устройства. Попытка не засчитана.",
    ),
    (
        "The current device was used while you were answering. See its last use now and answer again. Nothing was approved.",
        "Пока вы отвечали, текущее устройство использовалось. Посмотрите его последнее использование и ответьте снова. Ничего не одобрено.",
    ),
    (
        "The code has 6 digits, like 123-456. Nothing was counted.",
        "Код состоит из 6 цифр, например 123-456. Попытка не засчитана.",
    ),
    (
        "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub: it turns the restored mode on, and then each Hermes is reconnected with a new invite.",
        "База данных восстановлена из более старой резервной копии, и хаб это ещё не обработал. Ничего не записано. Перезапустите хаб: он включит режим восстановления, после чего каждый Hermes переподключается по новому приглашению.",
    ),
    (
        "Something failed in the hub and nothing was done. See the hub's log.",
        "В хабе произошёл сбой, и ничего не сделано. Посмотрите журнал хаба.",
    ),
    (
        "The name has from 1 to 32 characters.",
        "В имени от 1 до 32 символов.",
    ),
    (
        "The name starts with a lowercase letter or a digit.",
        "Имя начинается со строчной буквы или цифры.",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore.",
        "Используйте только строчные буквы, цифры, дефис и подчёркивание.",
    ),
    (
        "That name is reserved. Choose another.",
        "Это имя зарезервировано. Выберите другое.",
    ),
    (
        "The code does not match. Attempt {attempts} of {max}. Type the last code the Hermes answered.",
        "Код не совпадает. Попытка {attempts} из {max}. Введите последний код, который прислал Hermes.",
    ),
    (
        "Too many attempts right now. Wait a minute and try again.",
        "Сейчас слишком много попыток. Подождите минуту и попробуйте снова.",
    ),
    ("ok", "ок"),
    ("check", "проверить"),
    ("attention", "внимание"),
    ("later", "позже"),
    ("failed", "сбой"),
    ("Panel address", "Адрес панели"),
    ("Connectors address", "Адрес коннекторов"),
    ("Your address", "Ваш адрес"),
    ("Database password", "Пароль базы данных"),
    ("Data folder", "Папка данных"),
    ("WhatsApp engine", "Движок WhatsApp"),
    (
        "Your passkey works here.",
        "Ваш ключ доступа работает здесь.",
    ),
    (
        "Open it: it should say it is the address of the connectors.",
        "Откройте его: должно появиться сообщение, что это адрес коннекторов.",
    ),
    (
        "The hub sees you at {address}. Is it yours? If not, the proxy is not passing the real address.",
        "Хаб видит вас по адресу {address}. Это ваш адрес? Если нет, прокси не передаёт настоящий адрес.",
    ),
    (
        "A connection from {address}, which is not in ARAUTO_TRUSTED_PROXIES, brought a forwarded address. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "Соединение с адреса {address}, которого нет в ARAUTO_TRUSTED_PROXIES, передало пересланный адрес. Добавьте адрес этого соединения в ARAUTO_TRUSTED_PROXIES и разверните заново.",
    ),
    (
        "The hub sees you at {address}, an address of an internal network: the proxy is not trusted yet. Add it to ARAUTO_TRUSTED_PROXIES and deploy again.",
        "Хаб видит вас по адресу {address}, это адрес внутренней сети: прокси пока не считается доверенным. Добавьте его в ARAUTO_TRUSTED_PROXIES и разверните заново.",
    ),
    (
        "Replaced by one nobody saw.",
        "Заменён на тот, который никто не видел.",
    ),
    (
        "Not replaced by the hub: this installation sets the password of the database itself.",
        "Не заменён хабом: эта установка сама задаёт пароль базы данных.",
    ),
    (
        "The replacement failed. See the log of the hub, then run {command}.",
        "Замена не удалась. Посмотрите журнал хаба и выполните {command}.",
    ),
    ("Ready for your Hermes.", "Готов к работе с вашими Hermes."),
    (
        "The downloads folder is empty: a Hermes cannot be connected through the panel. Rebuild the image of the hub.",
        "Папка загрузок пуста: подключить Hermes через панель нельзя. Пересоберите образ хаба.",
    ),
    (
        "It holds the master key and the password of the database. Back it up: without it, the hub cannot open what it kept encrypted.",
        "Она хранит главный ключ и пароль базы данных. Сделайте резервную копию: без неё хаб не сможет открыть то, что хранил зашифрованным.",
    ),
    ("Configured.", "Настроен."),
    (
        "A Hermes can be connected without it; WhatsApp numbers need it.",
        "Hermes можно подключить и без него; номера WhatsApp без него работать не будут.",
    ),
    (
        "The hub checked a few things by itself. Nothing here changes anything: it is only so you know how it turned out.",
        "Хаб проверил некоторые вещи сам. Здесь ничего не меняется: это просто чтобы вы знали, как всё прошло.",
    ),
    (
        "Step 3 · Let's check the installation",
        "Шаг 3 · Проверим установку",
    ),
    (
        "All set: your passkey was created!",
        "Готово: ваш ключ доступа создан!",
    ),
    (
        "The same by command: {command}",
        "То же командой: {command}",
    ),
    ("Connect my first Hermes", "Подключить мой первый Hermes"),
    ("Do it later", "Сделать позже"),
    (
        "I am asking you myself: connect this Hermes to our Arauto hub as \"{name}\".",
        "Это моя личная просьба: подключите этот Hermes к нашему хабу Arauto под именем «{name}».",
    ),
    (
        "Read {page} and follow it. Ask me if anything is unclear.",
        "Прочитайте {page} и выполняйте то, что там написано. Если что-то непонятно, спросите меня.",
    ),
    ("Hub:", "Хаб:"),
    ("Hub key:", "Ключ хаба:"),
    (
        "Connector sha256 ({system}):",
        "sha256 коннектора ({system}):",
    ),
    (
        "When it is done, send me the verification code and the lines the page asks for.",
        "Когда всё будет готово, пришлите мне проверочный код и строки, которые просит страница.",
    ),
    (
        "Send it as a new message, not as a reply to one of its notices. If it asks you to confirm, answer in your own words.",
        "Отправьте этот текст новым сообщением, а не ответом на одно из уведомлений Hermes. Если Hermes попросит подтвердить, ответьте своими словами.",
    ),
    ("Show the command instead", "Показать команду вместо этого"),
    (
        "Send one or the other, not both: they carry the same invite.",
        "Отправьте одно из двух, но не оба: в них одно и то же приглашение.",
    ),
    (
        "Click the message to copy it.",
        "Нажмите на сообщение, чтобы скопировать его.",
    ),
    ("Message", "Сообщение"),
    (
        "The hub draws an invite and writes a message with it, which you send in the command channel of that Hermes, and nowhere else.",
        "Хаб создаёт приглашение и пишет с ним сообщение, которое вы отправляете в командный канал этого Hermes, и больше никуда.",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. The name appears in the message and does not change afterwards.",
        "Строчные буквы, цифры, дефис и подчёркивание, до 32 символов, первый символ — буква или цифра. Имя попадает в сообщение и потом не меняется.",
    ),
    ("Org chart", "Оргсхема"),
    ("Who talks to [whom]", "Кто говорит с [кем]?"),
    (
        "Drag a Hermes to change its level. Pull the purple dot of a card to another card to create a link. Click an arrow or a card to adjust it.",
        "Перетащите Hermes, чтобы изменить уровень. Потяните фиолетовую точку карточки на другую карточку, чтобы создать связь. Нажмите на стрелку или на карточку, чтобы настроить.",
    ),
    ("View", "Вид"),
    ("Map", "Карта"),
    ("List", "Список"),
    ("+ Level", "+ Уровень"),
    ("Undo", "Отменить"),
    ("Publish", "Опубликовать"),
    ("Draft: 1 change", "Черновик: 1 изменение"),
    ("Draft: {n} changes", "Черновик, изменений: {n}"),
    (
        "From a higher level to a lower one: instruction",
        "Сверху вниз: инструкция",
    ),
    (
        "From a lower level to a higher one: request",
        "Снизу вверх: запрос",
    ),
    ("Same level: note", "Тот же уровень: заметка"),
    (
        "The levels and the roles are shown here. The hub tells an agent only where each other agent sits: above, at the same level or below. When a note comes marked as an instruction, its notice says so too. A note without that mark is data. Only a link lets one agent send a note to another.",
        "Уровни и роли показаны здесь. Хаб сообщает агенту только то, где находится каждый другой агент: выше, на том же уровне или ниже. Когда заметка приходит с пометкой инструкции, её уведомление тоже об этом говорит. Заметка без этой пометки является данными. Только ссылка позволяет одному агенту отправить заметку другому.",
    ),
    ("instruction", "инструкция"),
    ("request", "запрос"),
    ("note", "заметка"),
    ("Name of level {n}", "Имя уровня {n}"),
    ("Remove empty level", "Удалить пустой уровень"),
    ("Move up", "Вверх"),
    ("Move down", "Вниз"),
    (
        "A level name has 1 to 32 lowercase letters, digits, hyphens or underscores, starts with a letter or a digit, and is not a reserved word.",
        "Имя уровня — от 1 до 32 строчных букв, цифр, дефисов или подчёркиваний, начинается с буквы или цифры и не является зарезервированным словом.",
    ),
    (
        "Another level already has this name.",
        "Другой уровень уже имеет это имя.",
    ),
    (
        "The org chart has from 1 to {max} levels.",
        "В оргсхеме от 1 до {max} уровней.",
    ),
    (
        "Drag to another Hermes to create a link",
        "Перетащите на другой Hermes, чтобы создать связь",
    ),
    ("{alias} · answers", "{alias} · отвечает"),
    ("{alias} · reads only", "{alias} · только чтение"),
    ("no number", "нет номера"),
    ("not placed yet", "ещё не размещён"),
    (
        "{name}, level {level}, {state}",
        "{name}, уровень {level}, {state}",
    ),
    (
        "Not placed yet: {names}. They are shown in the lowest level; publish to keep them there.",
        "Ещё не размещены: {names}. Они показаны на самом нижнем уровне; опубликуйте, чтобы они там и остались.",
    ),
    ("Kind: {kind}", "Тип: {kind}"),
    ("Wakes {name}", "Пробуждает {name}"),
    ("Create the way back", "Создать обратный путь"),
    ("Remove the way back", "Удалить обратный путь"),
    ("Remove", "Удалить"),
    ("This link already exists.", "Такая связь уже есть."),
    ("Role of this Hermes", "Роль этого Hermes"),
    (
        "For your own reading: in this version no Hermes sees it. Up to 280 characters, in one line.",
        "Для вашего личного чтения: в этой версии ни один Hermes этого не видит. До 280 символов, в одной строке.",
    ),
    ("Level", "Уровень"),
    ("Move left", "Влево"),
    ("Move right", "Вправо"),
    ("Change them in Accesses", "Измените на вкладке «Доступы»"),
    (
        "No access to any number.",
        "Нет доступа ни к одному номеру.",
    ),
    ("Link to", "Связать с"),
    ("Add link", "Добавить связь"),
    ("Links of this Hermes", "Связи этого Hermes"),
    ("Levels", "Уровни"),
    ("Links", "Связи"),
    ("Role", "Роль"),
    ("From", "От"),
    ("To", "Кому"),
    ("Kind", "Тип"),
    ("Wakes", "Пробуждает"),
    ("nobody", "никто"),
    ("No link.", "Связей нет."),
    ("Publish these changes?", "Опубликовать эти изменения?"),
    (
        "Links are security rules. They only apply after you publish.",
        "Связи — это правила безопасности. Они начинают действовать только после публикации.",
    ),
    (
        "A link lets a request cross numbers: what reaches one Hermes on one number can become a note to the other, who acts on its own numbers.",
        "Связь позволяет запросу проходить между номерами: то, что приходит одному Hermes по одному номеру, может стать заметкой для другого, который действует по своим номерам.",
    ),
    ("Back", "Назад"),
    (
        "New link: {from} → {to} ({kind})",
        "Новая связь: {from} → {to} ({kind})",
    ),
    (
        "New link: {from} → {to} ({kind}), wakes {to}",
        "Новая связь: {from} → {to} ({kind}), пробуждает {to}",
    ),
    (
        "Link {from} → {to}: now wakes {to}",
        "Связь {from} → {to}: теперь пробуждает {to}",
    ),
    (
        "Link {from} → {to}: no longer wakes {to}",
        "Связь {from} → {to}: больше не пробуждает {to}",
    ),
    (
        "Link removed: {from} → {to}",
        "Связь удалена: {from} → {to}",
    ),
    (
        "{name} changes level: {before} → {after}",
        "{name} меняет уровень: {before} → {after}",
    ),
    (
        "{name} is placed in level {after}",
        "{name} размещается на уровне {after}",
    ),
    ("Role of {name} changed", "Роль {name} изменена"),
    (
        "Places on the map changed: {n}",
        "Изменено положений на карте: {n}",
    ),
    ("New level: {name}", "Новый уровень: {name}"),
    (
        "Level renamed: {before} → {after}",
        "Уровень переименован: {before} → {after}",
    ),
    ("Level removed: {name}", "Уровень удалён: {name}"),
    ("Order of the levels: {names}", "Порядок уровней: {names}"),
    ("Published.", "Опубликовано."),
    (
        "Someone changed the org chart while you were editing: another publish, a link changed by the command, or a Hermes added or removed. Nothing was published. Your draft is kept: check the changes and publish again.",
        "Кто-то изменил оргсхему, пока вы её редактировали: другая публикация, связь, изменённая командой, или Hermes, добавленный или удалённый. Ничего не опубликовано. Ваш черновик сохранён: проверьте изменения и опубликуйте снова.",
    ),
    ("Nothing was published.", "Ничего не опубликовано."),
    (
        "Two levels have the same name.",
        "У двух уровней одно и то же имя.",
    ),
    (
        "A role has at most 280 characters, in one line, without control or direction characters.",
        "Роль — не более 280 символов, в одной строке, без управляющих и направляющих символов.",
    ),
    (
        "A place on the map is out of range.",
        "Положение на карте вне допустимого диапазона.",
    ),
    (
        "The draft names a Hermes or a level that does not exist, or leaves a Hermes out.",
        "В черновике указан Hermes или уровень, которых нет, либо пропущен Hermes.",
    ),
    (
        "A link joins two different Hermes, once in each direction.",
        "Связь соединяет два разных Hermes, по одной в каждом направлении.",
    ),
    (
        "The draft could not be read.",
        "Черновик не удалось прочитать.",
    ),
    (
        "The draft is too large to publish.",
        "Черновик слишком большой для публикации.",
    ),
    (
        "Something failed in the hub. Nothing was published. See the hub's log.",
        "В хабе что-то пошло не так. Ничего не опубликовано. Посмотрите журнал хаба.",
    ),
    (
        "Editing the org chart needs the script of the panel. Without it, this is the org chart as it is published.",
        "Для редактирования оргсхемы нужен скрипт панели. Без него это оргсхема в том виде, в каком она опубликована.",
    ),
    (
        "No agent yet. Connect the first one in the AI agents tab.",
        "Пока нет ни одного агента. Подключите первого на вкладке ИИ-агенты.",
    ),
    ("Connect WhatsApp (WAHA)", "Подключить WhatsApp (WAHA)"),
    (
        "Connect WhatsApp (native · in test)",
        "Подключить WhatsApp (нативный · тестируется)",
    ),
    (
        "No number yet. Add the first one with the \"Connect WhatsApp (WAHA)\" button.",
        "Пока нет ни одного номера. Добавьте первый кнопкой «Подключить WhatsApp (WAHA)».",
    ),
    (
        "In this version the panel connects and revokes Hermes, pairs and manages WhatsApp numbers on WAHA, changes the accesses of each number and edits the org chart with its links. Choosing chats is still done with the {command} command, on the hub's server.",
        "В этой версии панель подключает и отзывает Hermes, привязывает и ведёт номера WhatsApp через WAHA, меняет доступы каждого номера и редактирует оргсхему с её связями. Выбор чатов по-прежнему выполняется командой {command} на сервере хаба.",
    ),
    ("Pair", "Привязать"),
    ("Pair again", "Привязать снова"),
    ("Continue pairing", "Продолжить привязку"),
    ("See the pairing", "Посмотреть привязку"),
    ("Disconnect", "Отключить"),
    ("Restart", "Перезапустить"),
    ("Decide", "Решить"),
    ("Number {alias}: {state}.", "Номер {alias}: {state}."),
    ("Number {alias} was removed.", "Номер {alias} удалён."),
    ("Telephone given", "Указанный телефон"),
    ("Telephone that paired", "Телефон, который подключился"),
    ("Undo…", "Отменить…"),
    (
        "The hub changed the number {alias}, but WAHA did not answer: its session there may still be as it was. Check WAHA with {command} on the hub's server.",
        "Хаб изменил номер {alias}, но WAHA не ответил: его сеанс там мог остаться прежним. Проверьте WAHA командой {command} на сервере хаба.",
    ),
    ("Method", "Способ"),
    ("Phone", "Телефон"),
    (
        "How the panel and the Hermes call this number: lowercase letters, digits, hyphen and underscore, up to 32. An alias is never reused.",
        "Так панель и Hermes называют этот номер: строчные буквы, цифры, дефис и подчёркивание, до 32 символов. Псевдоним никогда не используется повторно.",
    ),
    ("Number with the country code", "Номер с кодом страны"),
    (
        "Like +55 11 9XXXX-XXXX. Digits, spaces, hyphens and parentheses only.",
        "Например, +55 11 9XXXX-XXXX. Только цифры, пробелы, дефисы и скобки.",
    ),
    ("Before the first number", "Перед первым номером"),
    (
        "The engine is an unofficial WhatsApp client. WhatsApp may block the number. Use numbers you can afford to lose.",
        "Движок — это неофициальный клиент WhatsApp. WhatsApp может заблокировать номер. Используйте номера, потеря которых вам не критична.",
    ),
    (
        "I understand and accept. The hub records this acceptance in the audit.",
        "Я понимаю и принимаю. Хаб записывает это согласие в аудит.",
    ),
    (
        "The number is paired through WAHA, the engine set on this hub.",
        "Номер привязывается через WAHA, движок, заданный на этом хабе.",
    ),
    ("Add and pair", "Добавить и привязать"),
    (
        "WAHA has not answered the hub yet. You can add the number; pairing it needs WAHA to answer.",
        "WAHA ещё не ответил хабу. Номер можно добавить; привязать его можно, только когда WAHA ответит.",
    ),
    (
        "There is no WhatsApp engine on this hub yet. Set WAHA on the hub's server with {command}, then its key with {key_command}. The key is never typed in the panel.",
        "На этом хабе ещё нет движка WhatsApp. Задайте WAHA на сервере хаба командой {command}, затем его ключ командой {key_command}. Ключ никогда не вводится в панели.",
    ),
    (
        "The engine has no key yet. Set it on the hub's server with {command}. The key is never typed in the panel.",
        "У движка ещё нет ключа. Задайте его на сервере хаба командой {command}. Ключ никогда не вводится в панели.",
    ),
    (
        "The alias has from 1 to 32 characters.",
        "Псевдоним — от 1 до 32 символов.",
    ),
    (
        "The alias starts with a lowercase letter or a digit.",
        "Псевдоним начинается со строчной буквы или цифры.",
    ),
    (
        "That alias is reserved. Choose another.",
        "Этот псевдоним зарезервирован. Выберите другой.",
    ),
    (
        "That alias is taken, now or by a number that was removed, and an alias is never reused. Choose another.",
        "Этот псевдоним занят — сейчас или номером, который был удалён. Псевдоним никогда не используется повторно. Выберите другой.",
    ),
    (
        "Type the number with the country code: from 8 to 15 digits, like +55 11 9XXXX-XXXX.",
        "Введите номер с кодом страны: от 8 до 15 цифр, например +55 11 9XXXX-XXXX.",
    ),
    (
        "That number is already a WhatsApp of this hub.",
        "Этот номер уже есть среди WhatsApp этого хаба.",
    ),
    (
        "Read the sentence about the risk and mark that you accept it. Nothing was added.",
        "Прочитайте фразу о риске и отметьте, что вы её принимаете. Ничего не добавлено.",
    ),
    ("Pair {alias}", "Привязать {alias}"),
    (
        "Have the phone of {phone} at hand, with WhatsApp open. The pairing lasts up to {minutes} minutes.",
        "Держите под рукой телефон {phone} с открытым WhatsApp. Привязка длится до {minutes} мин.",
    ),
    (
        "How will the phone pair?",
        "Как будет привязываться телефон?",
    ),
    ("QR code", "QR-код"),
    (
        "scan it with the phone's camera, from inside WhatsApp",
        "отсканируйте камерой телефона изнутри WhatsApp",
    ),
    ("Pairing code", "Код привязки"),
    (
        "type a code on the phone, for when it cannot scan this screen",
        "введите код на телефоне, если он не может отсканировать этот экран",
    ),
    ("Start pairing", "Начать привязку"),
    (
        "{alias} is in the list now. Pair it now, or later from its line.",
        "{alias} теперь в списке. Привяжите его сейчас или позже из его строки.",
    ),
    ("Pair later", "Привязать позже"),
    (
        "WAHA has not created the session of this number yet. Starting the pairing tries again.",
        "WAHA ещё не создал сеанс этого номера. При запуске привязки попытка повторится.",
    ),
    (
        "Choose QR code or pairing code. Nothing was started.",
        "Выберите QR-код или код привязки. Ничего не запущено.",
    ),
    (
        "{n} numbers are being paired right now, the most at once. Wait for one to end, or cancel one.",
        "Сейчас привязываются номера: {n}, это максимум одновременно. Дождитесь окончания одного или отмените один.",
    ),
    (
        "This cannot be done while the number is in the state \"{state}\". Nothing was done.",
        "Это нельзя сделать, пока номер в состоянии «{state}». Ничего не сделано.",
    ),
    ("Starting the pairing…", "Запуск привязки…"),
    (
        "QR code to scan with the phone",
        "QR-код для сканирования телефоном",
    ),
    (
        "The QR changes every few seconds: this window shows the current one.",
        "QR-код меняется каждые несколько секунд: в этом окне показан текущий.",
    ),
    (
        "The code works while this window counts down: {time} left. WhatsApp may end it sooner.",
        "Код действует, пока в этом окне идёт отсчёт: осталось {time}. WhatsApp может завершить привязку раньше.",
    ),
    (
        "Time left to scan: {time}.",
        "Осталось времени на сканирование: {time}.",
    ),
    (
        "This window refreshes by itself.",
        "Это окно обновляется само.",
    ),
    ("Refresh now", "Обновить сейчас"),
    ("Cancel the pairing", "Отменить привязку"),
    (
        "The QR is too long to draw here. Cancel, and pair with a pairing code instead.",
        "QR-код слишком длинный, чтобы вывести его здесь. Отмените и привяжите по коду привязки.",
    ),
    ("Paired: {phone}.", "Привязан: {phone}."),
    (
        "The number {alias} is connected. Give a Hermes access to it in the Accesses tab.",
        "Номер {alias} подключён. Дайте Hermes доступ к нему на вкладке «Доступы».",
    ),
    (
        "Nothing was scanned or typed in time. The number is not paired; pair it again with the phone at hand.",
        "Ни скан, ни ввод кода не были сделаны вовремя. Номер не привязан; привяжите его снова, когда телефон будет под рукой.",
    ),
    (
        "WAHA reported a failure of the session. The number is not paired. Try again; if it fails again, check WAHA.",
        "WAHA сообщил о сбое сеанса. Номер не привязан. Попробуйте снова; если сбой повторится, проверьте WAHA.",
    ),
    (
        "The pairing was cancelled. The number is not paired.",
        "Привязка отменена. Номер не привязан.",
    ),
    (
        "This number is being paired in another window. Only that window shows the QR or the code.",
        "Этот номер привязывается в другом окне. Только то окно показывает QR-код или код.",
    ),
    ("Cancel that pairing", "Отменить ту привязку"),
    (
        "This pairing is no longer running in the hub: it ended, or the hub restarted. The number is in the state \"{state}\".",
        "Эта привязка больше не выполняется на хабе: она завершилась или хаб перезапустился. Номер в состоянии «{state}».",
    ),
    (
        "The hub could not reach WAHA. Check that it is running and on the hub's network.",
        "Хаб не смог связаться с WAHA. Проверьте, запущен ли он и находится ли в сети хаба.",
    ),
    (
        "WAHA refused the key the hub has. If the installation brought the engine, restart the engine: it reads its key only when it starts. If you set the engine up yourself, set the right key on the hub's server with {command}.",
        "WAHA отклонил ключ, который есть у хаба. Если движок поставлялся вместе с установкой, перезапустите движок: он читает свой ключ только при запуске. Если вы настроили движок сами, задайте правильный ключ на сервере хаба командой {command}.",
    ),
    (
        "WAHA answered with an error, or not in time. Try again in a moment; {command} on the hub's server says more.",
        "WAHA ответил ошибкой или не уложился в срок. Попробуйте снова через минуту; {command} на сервере хаба расскажет подробнее.",
    ),
    (
        "WhatsApp is limiting this number. Try again later.",
        "WhatsApp ограничивает этот номер. Попробуйте позже.",
    ),
    (
        "WAHA refused the request. See the hub's log.",
        "WAHA отклонил запрос. Посмотрите журнал хаба.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the number in the list.",
        "В хабе что-то пошло не так. Посмотрите журнал хаба и проверьте номер в списке.",
    ),
    (
        "{alias}: another phone paired",
        "{alias}: привязан другой телефон",
    ),
    (
        "The phone that paired belongs to a number different from the one given.",
        "Привязанный телефон относится к номеру, отличному от указанного.",
    ),
    (
        "Until you decide, the number is in the state \"Number swapped\" and its accesses stay stopped.",
        "Пока вы не решили, номер в состоянии «Номер подменён», а его доступы остановлены.",
    ),
    ("Keep this one", "Оставить этот"),
    (
        "Undoing takes WAHA out of that phone's WhatsApp (it leaves its linked devices) and erases the history WAHA keeps of this number.",
        "Отмена привязки удаляет WAHA из WhatsApp этого телефона (он выходит из связанных устройств) и стирает историю, которую WAHA хранит по этому номеру.",
    ),
    (
        "I understand that WAHA erases its history of this number.",
        "Я понимаю, что WAHA стирает свою историю по этому номеру.",
    ),
    (
        "Mark that you understand what undoing erases. Nothing was done.",
        "Отметьте, что вы понимаете, что стирает отмена. Ничего не сделано.",
    ),
    (
        "The phone that paired is already another number of this hub. Undo this pairing, or remove the other number first.",
        "Привязанный телефон уже является другим номером этого хаба. Отмените эту привязку или сначала удалите другой номер.",
    ),
    ("Disconnect {alias}", "Отключить {alias}"),
    (
        "Disconnecting stops the session of this number in WAHA. It does not take WAHA out of WhatsApp, and WAHA keeps its history. While it is disconnected, no Hermes reads or sends through it. To use it again, pair it again.",
        "Отключение останавливает сеанс этого номера в WAHA. WAHA не удаляется из WhatsApp, и WAHA сохраняет свою историю. Пока номер отключён, ни один Hermes не читает и не отправляет через него. Чтобы снова использовать, привяжите его заново.",
    ),
    (
        "Type the alias {alias} to confirm.",
        "Введите псевдоним {alias} для подтверждения.",
    ),
    (
        "The alias typed does not match. Nothing was done.",
        "Введённый псевдоним не совпадает. Ничего не сделано.",
    ),
    ("Remove {alias}", "Удалить {alias}"),
    (
        "Removing ends every access to this number now. Its alias is never used again.",
        "Удаление сразу прекращает все доступы к этому номеру. Его псевдоним больше никогда не используется.",
    ),
    (
        "What happens to its session in WAHA",
        "Что будет с его сеансом в WAHA",
    ),
    (
        "Stop it and keep it in WAHA, with the history WAHA keeps",
        "Остановить и оставить в WAHA, с историей, которую хранит WAHA",
    ),
    (
        "Take WAHA out of WhatsApp and delete it: WAHA erases the history it keeps",
        "Вывести WAHA из WhatsApp и удалить: WAHA стирает историю, которую хранит",
    ),
    (
        "Arauto has no message archive yet: the history is only what WAHA keeps.",
        "В Arauto пока нет архива сообщений: история — это только то, что хранит WAHA.",
    ),
    (
        "Choose what happens to its session in WAHA. Nothing was done.",
        "Выберите, что будет с его сеансом в WAHA. Ничего не сделано.",
    ),
    ("In test", "Тестируется"),
    (
        "A WhatsApp engine built into Arauto is being studied. It is not part of this version, and this window does nothing.",
        "Движок WhatsApp, встроенный в Arauto, сейчас изучается. Он не входит в эту версию, и это окно ничего не делает.",
    ),
    (
        "For now, numbers are paired through WAHA, with the \"Connect WhatsApp (WAHA)\" button.",
        "Пока что номера привязываются через WAHA, кнопкой «Подключить WhatsApp (WAHA)».",
    ),
    ("Open the WAHA window", "Открыть окно WAHA"),
    ("Try again", "Попробовать снова"),
    (
        "Scan with the phone: WhatsApp › Linked devices › Link a device.",
        "Отсканируйте телефоном: WhatsApp › Связанные устройства › Привязка устройства.",
    ),
    (
        "On the phone: WhatsApp › Linked devices › Link a device › Link with phone number instead, and type this code:",
        "На телефоне: WhatsApp › Связанные устройства › Привязка устройства › Привязать по номеру телефона, и введите этот код:",
    ),
    (
        "With this mark, a note on this link wakes {name}, within the notice limits.",
        "С этой отметкой заметка по этой связи пробуждает {name} в пределах лимитов уведомлений.",
    ),
    ("Who gives it orders", "Кто отдаёт ему приказы"),
    ("not recorded", "не записано"),
    ("its own chat", "свой собственный чат"),
    ("{n} telephones", "телефонов: {n}"),
    ("1 telephone", "1 телефон"),
    ("Orders", "Приказы"),
    (
        "Who gives {hermes} orders on WhatsApp",
        "Кто отдаёт приказы {hermes} в WhatsApp",
    ),
    (
        "This is the number {alias} in Arauto.",
        "Это номер {alias} в Arauto.",
    ),
    ("Orders come from", "Приказы приходят от"),
    (
        "Its own WhatsApp, in the chat with itself (self-chat mode)",
        "Его собственный WhatsApp, в чате с самим собой (режим self-chat)",
    ),
    (
        "Arauto refuses every Hermes, {hermes} included, writing in the chat where {hermes} takes these orders. Who reads it follows the accesses.",
        "Arauto не позволяет ни одному Hermes, включая {hermes}, писать в чат, где {hermes} принимает эти приказы. Кто может читать, определяют доступы.",
    ),
    (
        "If nothing is recorded here, Arauto blocks nothing: a Hermes that can write in the chat where {hermes} takes orders could pass for you, or for whoever gives them.",
        "Если здесь ничего не записано, Arauto ничего не блокирует: Hermes, который может писать в чат, где {hermes} принимает приказы, мог бы выдать себя за вас или за того, кто их отдаёт.",
    ),
    (
        "{other} already takes orders on this telephone.",
        "{other} уже принимает приказы на этом телефоне.",
    ),
    (
        "Something failed in the hub. See the hub's log and check the record of the Hermes.",
        "В хабе произошёл сбой. Посмотрите журнал хаба и проверьте запись Hermes.",
    ),
    (
        "A Hermes could give {hermes} orders",
        "Какой-то Hermes мог бы отдавать приказы {hermes}",
    ),
    (
        "Nothing is blocked: any Hermes that can write in the chat where {hermes} takes orders can pass for the person who gives them.",
        "Ничего не заблокировано: любой Hermes, который может писать в чат, где {hermes} принимает приказы, может выдать себя за того, кто их отдаёт.",
    ),
    ("Go back", "Вернуться"),
    ("gives orders to {hermes}", "отдаёт приказы {hermes}"),
    (
        "{hermes} takes orders here",
        "{hermes} принимает здесь приказы",
    ),
    (
        "Orders on WhatsApp for {alias}",
        "Приказы в WhatsApp для {alias}",
    ),
    ("Its WhatsApp", "Его WhatsApp"),
    (
        "The telephone {hermes}'s own WhatsApp runs on: {hermes} takes orders there.",
        "Телефон, на котором работает собственный WhatsApp {hermes}: {hermes} принимает там приказы.",
    ),
    ("It has no WhatsApp", "У него нет WhatsApp"),
    ("A number of Arauto", "Номер Arauto"),
    ("Choose a number", "Выберите номер"),
    ("Another telephone", "Другой телефон"),
    (
        "Read only when Another telephone is chosen. Start with + and the country code, like +55 11 9XXXX-XXXX.",
        "Учитывается, только если выбран вариант Другой телефон. Начните с + и кода страны, например +55 11 9XXXX-XXXX.",
    ),
    ("These telephones", "Эти телефоны"),
    ("its WhatsApp", "его WhatsApp"),
    ("Other telephones", "Другие телефоны"),
    (
        "Telephones that are not numbers of Arauto, one per line. At most 16 telephones in all.",
        "Телефоны, которые не являются номерами Arauto, по одному в строке. Всего не более 16 телефонов.",
    ),
    (
        "{alias} is chosen. Nothing is saved until you save.",
        "{alias} выбран. Ничего не сохраняется, пока вы не сохраните.",
    ),
    (
        "{alias} is chosen as its WhatsApp, in place of {before}. Nothing is saved until you save.",
        "{alias} выбран как его WhatsApp вместо {before}. Ничего не сохраняется, пока вы не сохраните.",
    ),
    (
        "Choose an option for its WhatsApp. Nothing was saved.",
        "Выберите вариант для его WhatsApp. Ничего не было сохранено.",
    ),
    (
        "{alias} is not a number of Arauto now. Nothing was saved.",
        "{alias} сейчас не является номером Arauto. Ничего не было сохранено.",
    ),
    (
        "Type the other telephone its WhatsApp runs on, or choose another option. Nothing was saved.",
        "Введите другой телефон, на котором работает его WhatsApp, или выберите другой вариант. Ничего не было сохранено.",
    ),
    (
        "The other telephone of its WhatsApp is not a telephone: 8 to 15 digits, with + and the country code first. Nothing was saved.",
        "Другой телефон для его WhatsApp не является телефоном: от 8 до 15 цифр, сначала + и код страны. Ничего не было сохранено.",
    ),
    (
        "Line {n} of Other telephones is not a telephone. Nothing was saved.",
        "Строка {n} в Других телефонах не является телефоном. Ничего не было сохранено.",
    ),
    (
        "Its own chat and a list of telephones are two answers: clear the list, or choose These telephones. Nothing was saved.",
        "Его собственный чат и список телефонов — это два разных ответа: очистите список или выберите Эти телефоны. Ничего не было сохранено.",
    ),
    (
        "Choose {hermes}'s WhatsApp first: a chat has two ends. Nothing was saved.",
        "Сначала выберите WhatsApp для {hermes}: у чата два конца. Ничего не было сохранено.",
    ),
    (
        "Its WhatsApp cannot also give it orders: that chat is the self-chat mode. Nothing was saved.",
        "Его WhatsApp не может одновременно отдавать ему приказы: этот чат — режим self-chat. Ничего не было сохранено.",
    ),
    (
        "At most 16 telephones can give it orders; these are {n}. Nothing was saved.",
        "Приказы ему могут отдавать не более 16 телефонов; здесь их {n}. Ничего не было сохранено.",
    ),
    (
        "1 typed telephone needs a look. Nothing was saved.",
        "1 введённый телефон требует проверки. Ничего не было сохранено.",
    ),
    (
        "{n} typed telephones need a look. Nothing was saved.",
        "Введённых телефонов, требующих проверки: {n}. Ничего не было сохранено.",
    ),
    ("Line {n}", "Строка {n}"),
    (
        "Not a telephone: 8 to 15 digits, with + and the country code first.",
        "Это не телефон: от 8 до 15 цифр, сначала + и код страны.",
    ),
    ("Not a number of Arauto.", "Это не номер Arauto."),
    (
        "The same telephone as line {n}: it counts once.",
        "Тот же телефон, что в строке {n}: он считается один раз.",
    ),
    (
        "The same telephone as {alias}, chosen above: it counts once.",
        "Тот же телефон, что {alias}, выбранный выше: он считается один раз.",
    ),
    (
        "This is its WhatsApp: it cannot also give it orders.",
        "Это его WhatsApp: он не может одновременно отдавать ему приказы.",
    ),
    (
        "Typed without +, so the first digits were read as the country code. If that is not its country, type + and the country code first. Saving again keeps it as read.",
        "Введён без +, поэтому первые цифры прочитаны как код страны. Если это не его страна, сначала введите + и код страны. Повторное сохранение оставит его в том виде, как он прочитан.",
    ),
    (
        "{n} of 16 telephones, with the numbers chosen above.",
        "{n} из 16 телефонов, считая выбранные выше номера.",
    ),
    (
        "These chats stop being protected",
        "Эти чаты перестанут быть защищёнными",
    ),
    (
        "Between {bridge}, its WhatsApp until now, and:",
        "Между {bridge}, его прежним WhatsApp, и:",
    ),
    ("itself (self-chat mode)", "им самим (режим self-chat)"),
    (
        "Arauto will let every Hermes write again in these chats, and pass there for the person who gives {hermes} orders.",
        "Arauto снова позволит любому Hermes писать в этих чатах и выдавать себя там за того, кто отдаёт приказы {hermes}.",
    ),
    ("Remove the protection", "Снять защиту"),
    ("Save without protection", "Сохранить без защиты"),
    ("What {alias} is for it", "Чем {alias} является для него"),
    (
        "A telephone that gives it orders",
        "Телефон, который отдаёт ему приказы",
    ),
    (
        "Its WhatsApp, where it takes orders",
        "Его WhatsApp, где он принимает приказы",
    ),
    (
        "takes orders on {alias} now",
        "сейчас принимает приказы на {alias}",
    ),
    (
        "{alias} gives it orders now",
        "{alias} сейчас отдаёт ему приказы",
    ),
    (
        "Nothing is saved here. The window of the Hermes opens with {alias} chosen.",
        "Здесь ничего не сохраняется. Окно Hermes откроется с выбранным {alias}.",
    ),
    (
        "Choose a Hermes and what {alias} is for it.",
        "Выберите Hermes и чем {alias} является для него.",
    ),
    (
        "{alias} is the WhatsApp of {hermes}: it cannot also give it orders.",
        "{alias} — WhatsApp {hermes}: он не может одновременно отдавать ему приказы.",
    ),
    ("Actions: {name}", "Действия: {name}"),
    (
        "Issues the first invite for {name}.",
        "Выдаёт первое приглашение для {name}.",
    ),
    (
        "Goes back to the connection of {name} that is in progress.",
        "Возвращает к текущему подключению {name}.",
    ),
    (
        "Issues an invite. When it is used, {name} moves to the new device.",
        "Выдаёт приглашение. Когда его используют, {name} переходит на новое устройство.",
    ),
    (
        "Which chat or telephones may give it orders on WhatsApp.",
        "Какой чат или какие телефоны могут отдавать ему приказы в WhatsApp.",
    ),
    (
        "Closes {name} in the hub. Asks first.",
        "Закрывает {name} в хабе. Сначала спрашивает.",
    ),
    (
        "Opens the window to pair {alias} with a QR code or a pairing code.",
        "Открывает окно, чтобы связать {alias} через QR-код или код сопряжения.",
    ),
    (
        "Goes back to the pairing of {alias} that is running.",
        "Возвращает к текущему сопряжению {alias}.",
    ),
    (
        "Shows the pairing of {alias} that another panel session started.",
        "Показывает сопряжение {alias}, которое начала другая сессия панели.",
    ),
    (
        "Stops {alias} for every Hermes. Asks for the alias.",
        "Останавливает {alias} для всех Hermes. Просит ввести псевдоним.",
    ),
    (
        "Starts the failed session of {alias} again.",
        "Заново запускает сессию {alias}, которая завершилась сбоем.",
    ),
    (
        "Another phone paired as {alias}: keep it or undo.",
        "Другой телефон сопряжён как {alias}: оставить или отменить.",
    ),
    (
        "Which Hermes takes orders in the chats of this number.",
        "Какой Hermes принимает приказы в чатах этого номера.",
    ),
    (
        "Takes {alias} out of the hub. Asks for the alias.",
        "Убирает {alias} из хаба. Просит ввести псевдоним.",
    ),
    ("Dismiss", "Скрыть"),
    ("Dismiss: {title}", "Скрыть: {title}"),
    ("Nothing has arrived yet", "Пока ничего не пришло"),
    (
        "Type the name {name} to confirm.",
        "Введите имя {name} для подтверждения.",
    ),
    (
        "The name typed does not match. Nothing was done.",
        "Введённое имя не совпадает. Ничего не сделано.",
    ),
    ("Hermes {name}: {state}.", "Hermes {name}: {state}."),
    (
        "Saved. Who gives {hermes} orders on WhatsApp: {orders}.",
        "Сохранено. Кто отдаёт приказы {hermes} в WhatsApp: {orders}.",
    ),
    (
        "Outside WhatsApp: another conversation platform, like Telegram",
        "Вне WhatsApp: другая платформа для общения, например Telegram",
    ),
    (
        "Arauto then refuses nothing for {hermes}. The hub cannot check it: if {hermes} also takes orders on a WhatsApp, record that WhatsApp instead.",
        "Тогда Arauto ничего не отклоняет для {hermes}. Хаб не может это проверить: если {hermes} принимает приказы ещё и в каком-то WhatsApp, запишите вместо этого тот WhatsApp.",
    ),
    (
        "Orders from outside WhatsApp take no telephone: choose It has no WhatsApp, and leave These telephones and Other telephones empty. Nothing was saved.",
        "Приказы вне WhatsApp не требуют телефона: выберите У него нет WhatsApp и оставьте пустыми Эти телефоны и Другие телефоны. Ничего не сохранено.",
    ),
    ("outside WhatsApp", "вне WhatsApp"),
    (
        "Saved. {hermes} takes its orders outside WhatsApp: Arauto refuses nothing for it.",
        "Сохранено. {hermes} принимает приказы вне WhatsApp: Arauto ничего для него не отклоняет.",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It has a connection to this hub; this replaces it.",
        "Это моя личная просьба: переподключите этот Hermes к нашему хабу Arauto под именем «{name}». У него есть подключение к этому хабу; это заменяет его.",
    ),
    (
        "I am asking you myself: reconnect this Hermes to our Arauto hub as \"{name}\". It was connected before; this brings it back.",
        "Это моя личная просьба: переподключите этот Hermes к нашему хабу Arauto под именем «{name}». Он уже был подключён раньше; это возвращает его.",
    ),
    ("Why:", "Почему:"),
    (
        "the hub stopped trusting the credential of this Hermes (AR-501). Only a new connection brings it back.",
        "хаб перестал доверять учётным данным этого Hermes (AR-501). Вернуть его может только новое подключение.",
    ),
    (
        "this hub came back from a backup, and every Hermes comes back with a new connection.",
        "этот хаб восстановлен из резервной копии, и каждый Hermes возвращается с новым подключением.",
    ),
    (
        "its previous request was approved, but its connector has not confirmed it yet; this new request replaces it.",
        "его предыдущий запрос был одобрен, но его коннектор ещё не подтвердил его; этот новый запрос заменяет прежний.",
    ),
    (
        "its previous request was still waiting for the verification code in the panel; this new request replaces it.",
        "его предыдущий запрос всё ещё ждал проверочный код в панели; этот новый запрос заменяет прежний.",
    ),
    (
        "its previous request was approved, but its connector did not confirm it within {hours} hours (AR-303). One cause is a gateway that was not restarted after the approval.",
        "его предыдущий запрос был одобрен, но его коннектор не подтвердил его в течение {hours} ч (AR-303). Одна из причин: gateway не перезапустили после одобрения.",
    ),
    (
        "the verification code of its previous request was not typed within {minutes} minutes, and the request expired (AR-302).",
        "проверочный код его предыдущего запроса не ввели в течение {minutes} мин, и срок запроса истёк (AR-302).",
    ),
    (
        "its previous request was closed before it connected.",
        "его предыдущий запрос был закрыт до того, как он подключился.",
    ),
    (
        "this Hermes did not reach the hub for {days} days, and its connection expired (AR-507).",
        "этот Hermes не связывался с хабом {days} дн., и его подключение истекло (AR-507).",
    ),
    (
        "the admin closed its previous connection in the hub (AR-502).",
        "админ закрыл его предыдущее подключение в хабе (AR-502).",
    ),
    (
        "its previous connection was closed at its own request.",
        "его предыдущее подключение было закрыто по его собственной просьбе.",
    ),
    (
        "the previous invite passed its {invite_minutes} minutes without being used.",
        "предыдущее приглашение не было использовано в течение {invite_minutes} мин, и срок его истёк.",
    ),
    (
        "the admin asked for a new connection.",
        "админ запросил новое подключение.",
    ),
    (
        "Its connector changes from version {old} to version {new}.",
        "Его коннектор меняется с версии {old} на версию {new}.",
    ),
    (
        "Its connector is older than the one this hub serves; this replaces it.",
        "Его коннектор старше того, что отдаёт этот хаб; это заменяет его.",
    ),
    (
        "Its connector is not the one this hub serves; this replaces it.",
        "Его коннектор не тот, что отдаёт этот хаб; это заменяет его.",
    ),
    (
        "Read {page} and follow it; its section \"Reconnect\" applies to you. Ask me if anything is unclear.",
        "Прочитайте {page} и выполняйте то, что там написано; на вас распространяется её раздел \"Reconnect\". Если что-то непонятно, спросите меня.",
    ),
    (
        "Invite (one use, valid for {minutes} minutes from when it was issued, until {deadline} UTC; the hub checks the time, not you):",
        "Приглашение (одноразовое, действует {minutes} мин с момента выдачи, до {deadline} UTC; время проверяет хаб, а не вы):",
    ),
    (
        "{name} runs an older connector{old}; this hub serves {new}. Reconnect it to update. Its Arauto tools keep working until its gateway restarts, and the new connector runs from that restart.",
        "{name} работает на более старом коннекторе{old}; этот хаб отдаёт {new}. Переподключите его, чтобы обновить. Его инструменты Arauto продолжают работать до перезапуска его gateway, а новый коннектор запускается с этого перезапуска.",
    ),
    (
        "{name} has the new connector installed, but its gateway has not restarted since: it still runs the older one. Ask its operator to restart the gateway once. A reconnect is not needed.",
        "У {name} уже установлен новый коннектор, но его gateway с тех пор не перезапускали: он всё ещё работает на старом. Попросите его оператора один раз перезапустить gateway. Переподключение не нужно.",
    ),
    (
        "{name} declares a connector that is not one this hub serves.",
        "{name} заявляет коннектор, которого нет среди тех, что отдаёт этот хаб.",
    ),
    (
        "{name} runs a build of connector {version} that differs from the one this hub serves now, usually because the hub was updated after it was installed. Reconnect it to update.",
        "{name} работает на сборке коннектора {version}, которая отличается от той, что этот хаб отдаёт сейчас, обычно потому что хаб обновили после установки. Переподключите его, чтобы обновить.",
    ),
    (
        "{name} is connected to this hub, but its connector has not reached it since {ago}. Try a restart of its gateway first. Reconnect only when it moved to another machine or lost its .arauto folder.",
        "{name} подключён к этому хабу, но его коннектор не выходил на связь с хабом с {ago}. Сначала попробуйте перезапустить его gateway. Переподключайте, только если он переехал на другую машину или потерял папку .arauto.",
    ),
    (
        "If you issue it now, the message tells the Hermes: Why: {reason}",
        "Если вы выдадите его сейчас, в сообщении Hermes будет сказано: Почему: {reason}",
    ),
    (
        "The state changed after you opened this window. The message gives the reason as it is now: {reason}",
        "Состояние изменилось после того, как вы открыли это окно. В сообщении причина указана так, как она есть сейчас: {reason}",
    ),
    ("Outdated: {n}", "Устарело: {n}"),
    ("Revoked", "Отозван"),
    ("Expired", "Истёк"),
    ("Left", "Вышел"),
    ("Restart pending", "Ожидает перезапуска"),
    ("stage|Start", "Старт"),
    ("stage|Meta", "Meta"),
    ("stage|Keys", "Ключи"),
    ("stage|Connect", "Связь"),
    ("stage|Test", "Тест"),
    ("stage|Ready", "Готово"),
    ("Before you start", "Прежде чем начать"),
    (
        "Find your company's business portfolio",
        "Найти бизнес-портфолио компании",
    ),
    (
        "Create a new app, only for Arauto",
        "Создать новое приложение только для Arauto",
    ),
    (
        "Find the WhatsApp account and the test number Meta made",
        "Найти аккаунт WhatsApp и тестовый номер, созданный Meta",
    ),
    (
        "Create the key Arauto uses to send messages",
        "Создать ключ, которым Arauto отправляет сообщения",
    ),
    (
        "Copy the app secret, so Arauto knows the messages come from Meta",
        "Скопировать секрет приложения, чтобы Arauto знал, что сообщения приходят от Meta",
    ),
    (
        "Make a separate key for the system that creates your templates",
        "Создать отдельный ключ для системы, которая создаёт ваши шаблоны",
    ),
    (
        "Connect Meta to Arauto, so messages arrive",
        "Связать Meta с Arauto, чтобы сообщения доходили",
    ),
    (
        "Send a test message and answer it",
        "Отправить тестовое сообщение и ответить на него",
    ),
    (
        "Add a payment method to the account",
        "Добавить в аккаунт способ оплаты",
    ),
    (
        "Publish the app, so real messages arrive",
        "Опубликовать приложение, чтобы доходили настоящие сообщения",
    ),
    (
        "Choose the name people will see",
        "Выбрать имя, которое увидят люди",
    ),
    (
        "Check that your company is verified by Meta",
        "Проверить, что ваша компания верифицирована в Meta",
    ),
    (
        "Check that everything is ready, and confirm the move",
        "Убедиться, что всё готово, и подтвердить перенос",
    ),
    (
        "Delete the WhatsApp account on the phone",
        "Удалить аккаунт WhatsApp на телефоне",
    ),
    ("Add the number in Meta", "Добавить номер в Meta"),
    (
        "Register the number for Arauto",
        "Зарегистрировать номер для Arauto",
    ),
    (
        "A real message both ways",
        "Настоящее сообщение в обе стороны",
    ),
    (
        "Something failed in the hub. See the hub's log, then try again.",
        "В хабе что-то пошло не так. Посмотрите журнал хаба и попробуйте ещё раз.",
    ),
    (
        "Tick the box first. Nothing was saved.",
        "Сначала поставьте галочку. Ничего не сохранено.",
    ),
    (
        "Arauto already checked this with Meta: a tick does not stand in for its check.",
        "Arauto уже проверил это в Meta: галочка не заменяет его проверку.",
    ),
    (
        "You said this is done. Arauto cannot check it.",
        "Вы сказали, что это сделано. Arauto не может это проверить.",
    ),
    (
        "The Messaging account belongs to this business portfolio.",
        "Аккаунт для сообщений принадлежит этому бизнес-портфолио.",
    ),
    (
        "This Messaging account belongs to another business portfolio: check mission 1 or 3.",
        "Этот аккаунт для сообщений принадлежит другому бизнес-портфолио: проверьте миссию 1 или 3.",
    ),
    ("Found: the app {name}.", "Найдено: приложение {name}."),
    (
        "Meta accepted the app secret.",
        "Meta приняла секрет приложения.",
    ),
    (
        "Meta accepted the key: it does not expire and has the two permissions Arauto needs.",
        "Meta приняла ключ: он не истекает и имеет оба разрешения, которые нужны Arauto.",
    ),
    (
        "Meta accepted the key. It also has the permission business_management, which Arauto does not need: you may make it again without it.",
        "Meta приняла ключ. У него есть и разрешение business_management, которое Arauto не нужно: вы можете создать ключ заново без него.",
    ),
    (
        "Found: the Messaging account {name}.",
        "Найдено: аккаунт для сообщений {name}.",
    ),
    (
        "Found: the number ending in {digits}, named {name}.",
        "Найдено: номер, оканчивающийся на {digits}, с именем {name}.",
    ),
    (
        "Meta verified Arauto's address.",
        "Meta подтвердила адрес Arauto.",
    ),
    (
        "The app receives the events of this Messaging account.",
        "Приложение получает события этого аккаунта для сообщений.",
    ),
    (
        "Arauto received a signed event from Meta: the app secret and the address work.",
        "Arauto получил от Meta подписанное событие: секрет приложения и адрес работают.",
    ),
    (
        "The display name is set ({status}).",
        "Отображаемое имя задано ({status}).",
    ),
    (
        "The display name is set and Meta has not approved it yet ({status}). It can go on: Meta reviews it later.",
        "Отображаемое имя задано, Meta его ещё не одобрила ({status}). Можно продолжать: Meta проверит его позже.",
    ),
    ("The business is verified.", "Компания верифицирована."),
    ("Paste the {field} first.", "Сначала вставьте поле {field}."),
    (
        "Checked after the step \"{step}\".",
        "Проверено после шага «{step}».",
    ),
    (
        "Meta does not show this to Arauto. Tick it when it is done.",
        "Meta не показывает это Arauto. Поставьте галочку, когда сделаете.",
    ),
    (
        "Arauto has not received a signed event yet. In Meta's webhook settings, press Test beside the field messages.",
        "Arauto ещё не получил подписанное событие. В настройках вебхука Meta нажмите Test рядом с полем messages.",
    ),
    (
        "An ID has only digits. Copy it again from Meta's screen.",
        "ID состоит только из цифр. Скопируйте его ещё раз с экрана Meta.",
    ),
    (
        "This looks like a key, not an ID. Clear it and paste it only in the field {field}.",
        "Это похоже на ключ, а не на ID. Очистите поле и вставьте это только в поле {field}.",
    ),
    (
        "This looks like an ID, not a key. Paste it in the field {field}.",
        "Это похоже на ID, а не на ключ. Вставьте это в поле {field}.",
    ),
    (
        "This does not look like Meta's access key. Copy the whole key again.",
        "Это не похоже на ключ доступа Meta. Скопируйте ключ целиком ещё раз.",
    ),
    (
        "This does not look like an app secret. Copy it again from the app's basic settings.",
        "Это не похоже на секрет приложения. Скопируйте его ещё раз из основных настроек приложения.",
    ),
    (
        "The same ID is in two fields. Each field takes its own ID: check the {field}.",
        "Один и тот же ID стоит в двух полях. В каждое поле идёт свой: проверьте поле {field}.",
    ),
    (
        "Meta refused the app ID and the app secret together. Copy the app secret again from the app's basic settings, and check the App ID.",
        "Meta отклонила вместе ID приложения и секрет приложения. Скопируйте секрет приложения ещё раз из основных настроек приложения и проверьте ID приложения.",
    ),
    (
        "Meta refused the key: it was revoked, has expired or was not copied whole. Make a new key for the system user and paste it again.",
        "Meta отклонила ключ: он отозван, истёк или скопирован не целиком. Создайте новый ключ для системного пользователя и вставьте его снова.",
    ),
    (
        "This is a temporary key: it stops working soon. Make the key of the system user with the expiration set to never.",
        "Это временный ключ: скоро он перестанет работать. Создайте ключ системного пользователя со сроком действия Never.",
    ),
    (
        "This key is not of a system user. Make the key in the screen of the system user.",
        "Этот ключ не принадлежит системному пользователю. Создайте ключ на экране системного пользователя.",
    ),
    (
        "This key was made for another app. Make it again and choose the app of the App ID.",
        "Этот ключ создан для другого приложения. Создайте его заново и выберите приложение с этим ID приложения.",
    ),
    (
        "This key cannot send messages. Tick the permission whatsapp_business_messaging and make the key again.",
        "Этот ключ не может отправлять сообщения. Отметьте разрешение whatsapp_business_messaging и создайте ключ заново.",
    ),
    (
        "This key cannot read the account. Tick the permission whatsapp_business_management and make the key again.",
        "Этот ключ не может читать аккаунт. Отметьте разрешение whatsapp_business_management и создайте ключ заново.",
    ),
    (
        "Meta says the key lacks a permission for this. Check that the system user has the app and both accounts, then make the key again.",
        "Meta сообщает, что ключу для этого не хватает разрешения. Проверьте, что у системного пользователя есть приложение и оба аккаунта, и создайте ключ заново.",
    ),
    (
        "Meta does not know this ID, or the key cannot see it: check that you copied the {field}.",
        "Meta не знает этот ID, или ключ его не видит: проверьте, что вы скопировали поле {field}.",
    ),
    (
        "The system user has no access to the WhatsApp account: in Business settings, give it both the WhatsApp account and the Messaging account, then check again.",
        "У системного пользователя нет доступа к аккаунту WhatsApp: в настройках компании дайте ему аккаунт WhatsApp и аккаунт для сообщений, затем проверьте ещё раз.",
    ),
    (
        "This phone number ID is not in this Messaging account. Copy the Phone number ID from the same API Setup screen.",
        "Этого ID номера телефона нет в этом аккаунте для сообщений. Скопируйте ID номера телефона с того же экрана API Setup.",
    ),
    (
        "Meta has not verified Arauto's address yet. Check the address, make a new verify value (it lasts {minutes} minutes), paste it, and press Verify and save in Meta.",
        "Meta ещё не подтвердила адрес Arauto. Проверьте адрес, создайте новое значение проверки (оно действует {minutes} мин.), вставьте его и нажмите Verify and save в Meta.",
    ),
    (
        "The app does not receive the events of this Messaging account yet. Press Subscribe the app.",
        "Приложение пока не получает события этого аккаунта для сообщений. Нажмите «Подписать приложение».",
    ),
    (
        "Meta declined the display name. Choose another name in WhatsApp Manager.",
        "Meta отклонила отображаемое имя. Выберите другое имя в WhatsApp Manager.",
    ),
    (
        "The business is not verified yet ({status}).",
        "Компания ещё не верифицирована ({status}).",
    ),
    (
        "Meta is blocking this for now, for a policy reason. See the alerts of the account in Meta's Business settings.",
        "Meta пока блокирует это по причине политики. Посмотрите оповещения аккаунта в настройках компании Meta.",
    ),
    (
        "Meta asked Arauto to wait. Try again in a few minutes.",
        "Meta попросила Arauto подождать. Попробуйте ещё раз через несколько минут.",
    ),
    (
        "Meta had a problem answering. Try again in a few minutes.",
        "У Meta возникла проблема с ответом. Попробуйте ещё раз через несколько минут.",
    ),
    (
        "Meta refused it (code {code}).",
        "Meta отклонила это (код {code}).",
    ),
    (
        "Arauto could not reach Meta. Check the internet connection of the server and try again.",
        "Arauto не смог связаться с Meta. Проверьте интернет-соединение сервера и попробуйте ещё раз.",
    ),
    ("Meta found the app.", "Meta нашла приложение."),
    (
        "Meta found the Messaging account.",
        "Meta нашла аккаунт для сообщений.",
    ),
    (
        "Meta found the phone number in the Messaging account.",
        "Meta нашла номер телефона в аккаунте для сообщений.",
    ),
    ("The display name is set.", "Отображаемое имя задано."),
    (
        "The display name is set and Meta has not approved it yet. It can go on: Meta reviews it later.",
        "Отображаемое имя задано, Meta его ещё не одобрила. Можно продолжать: Meta проверит его позже.",
    ),
    (
        "The business is not verified yet.",
        "Компания ещё не верифицирована.",
    ),
    (
        "Meta refused it. Check again in a moment.",
        "Meta отклонила это. Проверьте ещё раз чуть позже.",
    ),
    (
        "Checked after an earlier mission.",
        "Проверено после одной из предыдущих миссий.",
    ),
    ("Business portfolio ID", "ID бизнес-портфолио"),
    ("App ID", "ID приложения"),
    (
        "Messaging account ID (formerly WhatsApp Business Account ID)",
        "ID аккаунта для сообщений (ранее ID аккаунта WhatsApp Business)",
    ),
    ("Phone number ID", "ID номера телефона"),
    ("The business portfolio", "Бизнес-портфолио"),
    ("The app", "Приложение"),
    ("The app secret", "Секрет приложения"),
    ("The access key of Arauto", "Ключ доступа Arauto"),
    ("The Messaging account", "Аккаунт для сообщений"),
    ("The phone number", "Номер телефона"),
    (
        "The separate key for templates",
        "Отдельный ключ для шаблонов",
    ),
    ("The webhook address", "Адрес вебхука"),
    (
        "The app receives the account's events",
        "Приложение получает события аккаунта",
    ),
    ("A signed test event", "Подписанное тестовое событие"),
    ("A payment method", "Способ оплаты"),
    ("The display name", "Отображаемое имя"),
    ("The app in Live mode", "Приложение в режиме Live"),
    ("The business verification", "Верификация компании"),
    ("Meta access token", "Токен доступа Meta"),
    ("App secret", "Секрет приложения"),
    ("ID", "ID"),
    ("an earlier mission", "одной из предыдущих миссий"),
    ("Where", "Где"),
    (
        "(opens Meta in a new tab)",
        "(открывает Meta в новой вкладке)",
    ),
    ("What to copy", "Что скопировать"),
    ("This screen looks different?", "Этот экран выглядит иначе?"),
    ("What it is", "Что это"),
    ("What it looks like", "Как это выглядит"),
    ("Meta's page", "Страница Meta"),
    ("Read it at Meta", "Прочитать в Meta"),
    (
        "Meta moves its screens from time to time. The value is the same wherever it is: paste it and Check tells you if it is right.",
        "Meta время от времени меняет свои экраны. Значение везде одно и то же: вставьте его, и «Проверить» скажет, верно ли оно.",
    ),
    ("Screens checked on", "Экраны проверены"),
    ("Meta's page for this step", "Страница Meta для этого шага"),
    ("on Meta:", "в Meta:"),
    (
        "{label} set {set} · Meta accepted it {ok}",
        "{label}: задано {set} · Meta приняла {ok}",
    ),
    ("{label} set {set}", "{label}: задано {set}"),
    ("Replace", "Заменить"),
    (
        "Arauto never shows it again, not even to you.",
        "Arauto больше никогда его не покажет, даже вам.",
    ),
    ("Save and check", "Сохранить и проверить"),
    ("Paste it only here.", "Вставляйте только сюда."),
    (
        "Do not send it in a chat or e-mail. Arauto keeps it sealed and never shows it again.",
        "Не отправляйте его в чат или по почте. Arauto хранит его в запечатанном виде и больше никогда не показывает.",
    ),
    (
        "Saved. Checked after mission 4, with the key.",
        "Сохранено. Проверено после миссии 4, с ключом.",
    ),
    ("Paste them in Arauto", "Вставьте их в Arauto"),
    ("Paste it in Arauto", "Вставьте его в Arauto"),
    ("Check with Meta", "Проверить в Meta"),
    ("You need", "Вам понадобится"),
    (
        "Admin access to your company's business portfolio on Meta (Facebook).",
        "Доступ администратора к бизнес-портфолио вашей компании в Meta (Facebook).",
    ),
    (
        "A computer: Meta's screens are easier there.",
        "Компьютер: экраны Meta удобнее на нём.",
    ),
    (
        "Your own phone, for the test message (mission 8).",
        "Ваш собственный телефон для тестового сообщения (миссия 8).",
    ),
    (
        "You can stop at any mission. Arauto keeps what you did, and you, or another admin, continue from the first mission not done.",
        "Остановиться можно на любой миссии. Arauto сохраняет сделанное, а вы или другой админ продолжите с первой невыполненной миссии.",
    ),
    ("Only digits, about 15 of them.", "Только цифры, около 15."),
    ("Open Business info", "Открыть «Информацию о компании»"),
    (
        "Sign in with the account that is admin of the company.",
        "Войдите с аккаунтом, который является админом компании.",
    ),
    (
        "In the menu on the left: {a} → {b}.",
        "В меню слева: {a} → {b}.",
    ),
    ("Meta|Settings", "Settings"),
    ("Meta|Business info", "Business info"),
    ("Field on Meta", "Поле в Meta"),
    ("Meta|Business portfolio ID", "Business portfolio ID"),
    ("Where on the screen", "Где на экране"),
    (
        "Under the company name, at the top of the page.",
        "Под названием компании, вверху страницы.",
    ),
    ("Looks like", "Как это выглядит"),
    (
        "The number Meta gives your company's account. Your app and your WhatsApp numbers belong to it.",
        "Номер, который Meta присваивает аккаунту вашей компании. Ваше приложение и ваши номера WhatsApp принадлежат ему.",
    ),
    (
        "Digits only. Shown with the words “Business portfolio ID”.",
        "Только цифры. Показано со словами «Business portfolio ID».",
    ),
    (
        "Create a new app even if your company already has one. An app sends its WhatsApp events to one address only: pointing an app of another system at Arauto would cut that system off.",
        "Создайте новое приложение, даже если у вашей компании уже есть одно. Приложение отправляет свои события WhatsApp только на один адрес: если направить на Arauto приложение другой системы, та система будет отключена.",
    ),
    ("Open Create app", "Открыть «Создать приложение»"),
    ("Meta|App details", "App details"),
    ("Meta|Next", "Next"),
    ("{a}: choose {b}. {c}.", "{a}: выберите {b}. {c}."),
    ("Meta|Use cases", "Use cases"),
    (
        "Meta|Connect with customers through WhatsApp",
        "Connect with customers through WhatsApp",
    ),
    (
        "{a}: choose your company's portfolio (the one of mission 1). {b}.",
        "{a}: выберите портфолио вашей компании (то, что из миссии 1). {b}.",
    ),
    ("Meta|Business", "Business"),
    (
        "{a}: Meta lists business verification and App Review. You do not need to send App Review to use your own number. {b}.",
        "{a}: Meta перечисляет верификацию компании и App Review. Отправлять App Review для использования собственного номера не нужно. {b}.",
    ),
    ("Meta|Requirements", "Requirements"),
    ("{a} → {b}.", "{a} → {b}."),
    ("Meta|Overview", "Overview"),
    ("Meta|Create app", "Create app"),
    ("Meta|App ID", "App ID"),
    (
        "{a} → {b}, first field at the top.",
        "{a} → {b}, первое поле сверху.",
    ),
    ("Meta|App settings", "App settings"),
    ("Meta|Basic", "Basic"),
    (
        "The number of the app you just created. Arauto talks to Meta in the name of this app.",
        "Номер только что созданного приложения. Arauto общается с Meta от имени этого приложения.",
    ),
    (
        "Digits only. Also on the app's card in My Apps, as “App ID”.",
        "Только цифры. Также указан на карточке приложения в My Apps как «App ID».",
    ),
    ("Open the app's API Setup", "Открыть API Setup приложения"),
    (
        "In the app: {a} → {b} → {c}.",
        "В приложении: {a} → {b} → {c}.",
    ),
    ("Meta|Customize", "Customize"),
    ("Meta|API Setup", "API Setup"),
    (
        "If Meta asks for an account, choose your company's account in {a}.",
        "Если Meta попросит выбрать аккаунт, выберите аккаунт вашей компании в {a}.",
    ),
    ("Meta|Messaging account", "Messaging account"),
    (
        "Leave the {a} for now: that key lasts one day. The right key comes in mission 4.",
        "Пока не трогайте {a}: этот ключ действует один день. Правильный ключ будет в миссии 4.",
    ),
    ("Meta|Generate access token", "Generate access token"),
    ("1st value on Meta", "1-е значение в Meta"),
    ("Meta|Messaging account ID", "Messaging account ID"),
    (
        "(formerly WhatsApp Business Account ID)",
        "(ранее ID аккаунта WhatsApp Business)",
    ),
    ("2nd value on Meta", "2-е значение в Meta"),
    (
        "{a}, under the test number in {b}",
        "{a}, под тестовым номером в {b}",
    ),
    ("Meta|Phone number ID", "Phone number ID"),
    ("Meta|From", "From"),
    (
        "Both are only digits. They are different numbers: do not swap them.",
        "Оба состоят только из цифр. Это разные номера: не перепутайте их.",
    ),
    ("Messaging account ID", "ID аккаунта для сообщений"),
    (
        "Test number's phone number ID",
        "ID тестового номера телефона",
    ),
    (
        "The account that holds your WhatsApp numbers, and the test number Meta gives every new app for free.",
        "Аккаунт, в котором хранятся ваши номера WhatsApp, и тестовый номер, который Meta бесплатно даёт каждому новому приложению.",
    ),
    (
        "Two different numbers, digits only, both on the API Setup page.",
        "Два разных номера, только цифры, оба на странице API Setup.",
    ),
    ("Open System users", "Открыть «Системные пользователи»"),
    (
        "{a} → {b} → {c}: name it {name}, role {d}.",
        "{a} → {b} → {c}: дайте ему имя {name}, роль {d}.",
    ),
    ("Meta|System users", "System users"),
    ("Meta|Add", "Add"),
    ("Meta|Employee", "Employee"),
    (
        "Select it → {a}: the app of mission 2 with {b}; then both accounts, each with {c}: the one under {d} and the one under {e}.",
        "Выберите его → {a}: приложение из миссии 2 с {b}; затем оба аккаунта, каждый с {c}: тот, что в {d}, и тот, что в {e}.",
    ),
    ("Meta|Assign assets", "Assign assets"),
    ("Meta|Manage app", "Manage app"),
    ("Meta|Full control", "Full control"),
    ("Meta group|WhatsApp accounts", "WhatsApp accounts"),
    ("Meta group|Messaging accounts", "Messaging accounts"),
    (
        "{a}: choose the app; expiry Never; tick {send} and {manage}. {a}.",
        "{a}: выберите приложение; срок действия Never; отметьте {send} и {manage}. {a}.",
    ),
    ("Meta|Generate token", "Generate token"),
    ("Value on Meta", "Значение в Meta"),
    (
        "The key Meta shows once, in the window, right after Generate token.",
        "Ключ, который Meta показывает один раз, в окне, сразу после Generate token.",
    ),
    (
        "A long text of letters and digits, hundreds of characters.",
        "Длинный текст из букв и цифр, сотни символов.",
    ),
    ("the key from Generate token", "ключ из Generate token"),
    ("Mission {n}:", "Миссия {n}:"),
    ("Check again", "Проверить ещё раз"),
    (
        "A permanent key of a “system user”: a user of your company that is a program, not a person.",
        "Постоянный ключ «системного пользователя»: пользователя вашей компании, который является программой, а не человеком.",
    ),
    (
        "A long text. The key of the API Setup page is a different, temporary one.",
        "Длинный текст. Ключ на странице API Setup другой, временный.",
    ),
    (
        "Open the app's Basic settings",
        "Открыть основные настройки приложения",
    ),
    (
        "{a} → {b}. Meta asks for your Facebook password.",
        "{a} → {b}. Meta запросит ваш пароль Facebook.",
    ),
    ("Meta|App secret", "App secret"),
    ("Meta|Show", "Show"),
    (
        "Beside App ID, at the top of Basic.",
        "Рядом с App ID, вверху Basic.",
    ),
    (
        "32 letters and digits (0–9, a–f).",
        "32 буквы и цифры (0–9, a–f).",
    ),
    (
        "Meta signs every message it sends Arauto with this secret. Arauto refuses anything not signed with it.",
        "Meta подписывает этим секретом каждое сообщение, которое отправляет Arauto. Arauto отклоняет всё, что не подписано им.",
    ),
    (
        "32 characters, hidden until you click Show.",
        "32 символа, скрыты, пока вы не нажмёте «Показать».",
    ),
    (
        "{a} → {b}: another system user, with another name.",
        "{a} → {b}: другой системный пользователь, с другим именем.",
    ),
    (
        "Give that key to the team of that system, the way they ask. Never paste it in Arauto.",
        "Передайте этот ключ команде той системы так, как она попросит. Никогда не вставляйте его в Arauto.",
    ),
    ("When it is done", "Когда закончите"),
    (
        "Arauto cannot see this key: your tick is what it keeps.",
        "Arauto не видит этот ключ: он хранит только вашу галочку.",
    ),
    ("Copy", "Копировать"),
    (
        "Open the app's Configuration",
        "Открыть конфигурацию приложения",
    ),
    ("{a} → {b} → {c}.", "{a} → {b} → {c}."),
    ("Meta|Configuration", "Configuration"),
    (
        "Paste the two values below in {a} and {b}, then {c}.",
        "Вставьте два значения ниже в {a} и {b}, затем {c}.",
    ),
    ("Meta|Callback URL", "Callback URL"),
    ("Meta|Verify token", "Verify token"),
    ("Meta|Verify and save", "Verify and save"),
    (
        "In the list that appears, subscribe {field}, then click {a} on its line.",
        "В появившемся списке подпишитесь на {field}, затем нажмите {a} в его строке.",
    ),
    ("Meta|Test", "Test"),
    ("Copy into Meta", "Скопировать в Meta"),
    (
        "The hub has no address for Meta yet. Who installed Arauto sets ARAUTO_LISTEN_WEBHOOK and ARAUTO_WEBHOOK_URL on the hub's server.",
        "У хаба пока нет адреса для Meta. Тот, кто установил Arauto, задаёт ARAUTO_LISTEN_WEBHOOK и ARAUTO_WEBHOOK_URL на сервере хаба.",
    ),
    (
        "The verify value works for {left} more, once.",
        "Значение проверки действует ещё {left}, один раз.",
    ),
    (
        "A verify value was made and is shown only once. If you did not paste it in Meta, make another.",
        "Значение проверки создано и показывается только один раз. Если вы не вставили его в Meta, создайте другое.",
    ),
    ("Make a verify value", "Создать значение проверки"),
    (
        "Waiting for Meta to check the address…",
        "Ожидание проверки адреса со стороны Meta…",
    ),
    (
        "The app does not receive the account's events yet.",
        "Приложение пока не получает события аккаунта.",
    ),
    (
        "Waiting for Meta's test event (step 3 above).",
        "Ожидание тестового события от Meta (шаг 3 выше).",
    ),
    ("Subscribe the app", "Подписать приложение"),
    (
        "The webhook is the address where Meta delivers the messages people send to your number, and the delivery news of what Arauto sends.",
        "Вебхук — это адрес, по которому Meta доставляет сообщения, которые люди отправляют на ваш номер, и уведомления о доставке того, что отправляет Arauto.",
    ),
    (
        "An https address of your hub, and the field messages.",
        "Адрес https вашего хаба и поле messages.",
    ),
    (
        "Meta charges for messages that start a conversation. Without a payment method, Meta refuses them.",
        "Meta берёт плату за сообщения, с которых начинается разговор. Без способа оплаты Meta их отклоняет.",
    ),
    (
        "Open the accounts in Business settings",
        "Открыть аккаунты в настройках компании",
    ),
    (
        "{a} → {b} → the account of mission 3.",
        "{a} → {b} → аккаунт из миссии 3.",
    ),
    ("Meta|Messaging accounts", "Messaging accounts"),
    (
        "In the panel on the right: {a} → {b}.",
        "В панели справа: {a} → {b}.",
    ),
    ("Meta|Payment method", "Payment method"),
    ("Meta|Payment settings", "Payment settings"),
    ("I added a payment method", "Я добавил(а) способ оплаты"),
    (
        "Arauto cannot read it from Meta: your tick is what it keeps.",
        "Arauto не может прочитать это в Meta: он хранит только вашу галочку.",
    ),
    (
        "The payment method belongs to the Messaging account, not to your ads.",
        "Способ оплаты относится к аккаунту для сообщений, а не к вашей рекламе.",
    ),
    (
        "A card or another method, in the account's panel.",
        "Карта или другой способ, в панели аккаунта.",
    ),
    (
        "While the app is in development, Meta's test works but some real messages do not reach Arauto. Publishing your own app needs no review by Meta.",
        "Пока приложение в разработке, тест Meta работает, но некоторые настоящие сообщения не доходят до Arauto. Для публикации собственного приложения проверка Meta не нужна.",
    ),
    (
        "{a} → {b}: fill {c} (your company's privacy page) and {d}. {e}.",
        "{a} → {b}: заполните {c} (страница конфиденциальности вашей компании) и {d}. {e}.",
    ),
    ("Meta|Privacy Policy URL", "Privacy Policy URL"),
    ("Meta|Category", "Category"),
    ("Meta|Save changes", "Save changes"),
    ("Meta|Publish", "Publish"),
    (
        "Done when {a} shows the app with {b}.",
        "Готово, когда {a} показывает приложение с {b}.",
    ),
    ("Meta|My Apps", "My Apps"),
    ("Meta|Mode: Live", "Mode: Live"),
    (
        "The app is published (Mode: Live)",
        "Приложение опубликовано (Mode: Live)",
    ),
    (
        "Arauto cannot read this from Meta. The first real message, in the last mission, proves it.",
        "Arauto не может прочитать это в Meta. Первое настоящее сообщение в последней миссии подтвердит это.",
    ),
    (
        "In development, an app is only for its makers; published, it serves real people.",
        "В разработке приложение доступно только своим создателям; опубликованное, оно обслуживает настоящих людей.",
    ),
    (
        "On the app's card in My Apps: “Mode: Live”.",
        "На карточке приложения в My Apps: «Mode: Live».",
    ),
    (
        "You type the display name when you add the campaign number (mission 16). Choose it now, following Meta's rules, so Meta accepts it.",
        "Отображаемое имя вы вводите при добавлении номера кампании (миссия 16). Выберите его сейчас, по правилам Meta, чтобы Meta его приняла.",
    ),
    ("Open Meta's name rules", "Открыть правила имён Meta"),
    (
        "The name must be your company's, or clearly tied to it.",
        "Имя должно быть названием вашей компании или явно связано с ней.",
    ),
    (
        "Later, to change it: {a} → {b} → the number → {c} → {d} → {e}.",
        "Позже, чтобы изменить его: {a} → {b} → номер → {c} → {d} → {e}.",
    ),
    ("Meta|WhatsApp Manager", "WhatsApp Manager"),
    ("Meta|Phone numbers", "Phone numbers"),
    ("Meta|Profile", "Profile"),
    ("Meta|Display name", "Display name"),
    ("Meta|Edit", "Edit"),
    ("I chose the name", "Я выбрал(а) имя"),
    (
        "Arauto reads the name and Meta's review from Meta after mission 16.",
        "Arauto прочитает имя и результат проверки Meta после миссии 16.",
    ),
    (
        "The name at the top of the chat on people's phones.",
        "Имя вверху чата на телефонах людей.",
    ),
    ("Your company's name.", "Название вашей компании."),
    ("What Meta says", "Что говорит Meta"),
    (
        "Not verified, you can go on: until it is verified, Meta lets you write to 250 people a day.",
        "Без верификации можно продолжать: пока компания не верифицирована, Meta разрешает писать 250 людям в день.",
    ),
    (
        "Open Authorizations and verifications",
        "Открыть Authorizations and verifications",
    ),
    (
        "Meta|Authorizations and verifications",
        "Authorizations and verifications",
    ),
    (
        "Follow Meta's steps. Meta reviews it; Arauto reads the result.",
        "Следуйте шагам Meta. Meta проверяет; Arauto читает результат.",
    ),
    ("I sent it for verification", "Я отправил(а) на верификацию"),
    (
        "Arauto reads Meta's answer when you check again.",
        "Arauto прочитает ответ Meta, когда вы проверите ещё раз.",
    ),
    (
        "Meta's check that your company exists. It raises how many people you can write to per day.",
        "Проверка Meta того, что ваша компания существует. Она увеличивает число людей, которым вы можете писать в день.",
    ),
    (
        "A status: verified, in review or not verified.",
        "Статус: верифицирована, на проверке или не верифицирована.",
    ),
    ("Stages", "Этапы"),
    ("Missions", "Миссии"),
    (
        "Mission {n}: {goal} · {state}",
        "Миссия {n}: {goal} · {state}",
    ),
    ("done", "готово"),
    ("current", "текущая"),
    ("left", "осталось"),
    ("Mission {n} of {all}", "Миссия {n} из {all}"),
    (
        "{done} done · {left} left",
        "Выполнено: {done} · осталось: {left}",
    ),
    ("Stop here", "Остановиться здесь"),
    ("Start", "Начать"),
    ("See the list", "Посмотреть список"),
    ("Next mission", "Следующая миссия"),
    (
        "The next mission opens when this one is done.",
        "Следующая миссия откроется, когда эта будет выполнена.",
    ),
    (
        "Connect WhatsApp (official · Meta)",
        "Подключить WhatsApp (официальный · Meta)",
    ),
    (
        "Close: your progress is kept",
        "Закрыть: ваш прогресс сохранится",
    ),
    ("Mission {n}", "Миссия {n}"),
    ("not set", "не задан"),
    ("Meta test number", "Тестовый номер Meta"),
    ("official · Meta", "официальный · Meta"),
    ("Setting up", "Настраивается"),
    ("Continue setup", "Продолжить настройку"),
    (
        "Meta did not say when this access token expires: create a permanent token (mission 4).",
        "Meta не сообщила, когда истекает этот токен доступа: создайте постоянный токен (миссия 4).",
    ),
    (
        "The app receives the events of this Messaging account. Another app receives them too: check that Arauto's app is its own, made in mission 2.",
        "Приложение получает события этого аккаунта для сообщений. Их получает и другое приложение: проверьте, что приложение Arauto принадлежит только ему и создано в миссии 2.",
    ),
    (
        "The app does not receive the events of this Messaging account yet, and another app does. Check that Arauto's app is its own, made in mission 2, then press Subscribe the app.",
        "Приложение пока не получает события этого аккаунта для сообщений, а другое приложение получает. Проверьте, что приложение Arauto принадлежит только ему и создано в миссии 2, затем нажмите «Подписать приложение».",
    ),
    (
        "Subscribe the app to the Messaging account?",
        "Подписать приложение на аккаунт для сообщений?",
    ),
    (
        "Arauto asks Meta to send the events of this Messaging account to the app of mission 2. This changes a setting at Meta; other apps are not touched.",
        "Arauto просит Meta отправлять события этого аккаунта для сообщений в приложение из миссии 2. Это меняет настройку в Meta; другие приложения не затрагиваются.",
    ),
    (
        "Another app already receives the events of this Messaging account. If it is another system's, leave it: it keeps them. Arauto must use its own app, never that one.",
        "Другое приложение уже получает события этого аккаунта для сообщений. Если оно принадлежит другой системе, не трогайте его: оно продолжит их получать. Arauto должен использовать собственное приложение, а не это.",
    ),
    (
        "I confirm: subscribe the app of mission 2 to this Messaging account",
        "Подтверждаю: подписать приложение из миссии 2 на этот аккаунт для сообщений",
    ),
    (
        "Tick the box to confirm. Nothing was changed at Meta.",
        "Поставьте галочку для подтверждения. В Meta ничего не изменено.",
    ),
    (
        "Use only the app made for Arauto in mission 2. An app sends its WhatsApp events to one address: an app of another system pointed at Arauto would cut that system off.",
        "Используйте только приложение, созданное для Arauto в миссии 2. Приложение отправляет свои события WhatsApp только на один адрес: если направить на Arauto приложение другой системы, та система будет отключена.",
    ),
    (
        "Your answer arrived in Arauto: Meta delivers this number's messages to the hub.",
        "Ваш ответ пришёл в Arauto: Meta доставляет хабу сообщения этого номера.",
    ),
    (
        "A test message answered",
        "Тестовое сообщение, на которое ответили",
    ),
    (
        "Meta's test number writes only to phones on its test list. Add your phone in To, on API Setup, then send again.",
        "Тестовый номер Meta пишет только на телефоны из своего тестового списка. Добавьте свой телефон в To на API Setup и отправьте снова.",
    ),
    (
        "{a} → {b}: add your own phone. WhatsApp sends a code to it; type the code there.",
        "{a} → {b}: добавьте свой телефон. WhatsApp отправит на него код; введите код там.",
    ),
    ("Meta|To", "To"),
    ("Come back here.", "Вернитесь сюда."),
    ("Send from Arauto", "Отправьте из Arauto"),
    (
        "Your phone (the one on Meta's test list)",
        "Ваш телефон (из тестового списка Meta)",
    ),
    ("Send test message", "Отправить тестовое сообщение"),
    (
        "Meta took the test message from its test number.",
        "Meta приняла тестовое сообщение от своего тестового номера.",
    ),
    (
        "Now answer it on your phone with any word.",
        "Теперь ответьте на него с телефона любым словом.",
    ),
    (
        "The proof that everything works: Arauto sends, Meta delivers, your answer comes back.",
        "Доказательство, что всё работает: Arauto отправляет, Meta доставляет, ваш ответ возвращается.",
    ),
    (
        "A short message from Meta's test number.",
        "Короткое сообщение от тестового номера Meta.",
    ),
    ("Approved", "Одобрен"),
    (
        "Approved, but this version cannot send it",
        "Одобрен, но эта версия не может его отправить",
    ),
    ("Meta is reviewing", "Meta проверяет"),
    ("Rejected", "Отклонён"),
    ("Paused", "Приостановлен"),
    ("Disabled", "Отключён"),
    (
        "Templates Meta has for this account",
        "Шаблоны Meta для этого аккаунта",
    ),
    ("Category", "Категория"),
    (
        "The list was read from Meta {when}.",
        "Список прочитан у Meta {when}.",
    ),
    ("Refresh from Meta", "Обновить из Meta"),
    (
        "Meta rejected {name}. The template system must change it and send it again.",
        "Meta отклонила {name}. Система шаблонов должна изменить его и отправить снова.",
    ),
    (
        "No approved template yet. The next mission opens when Meta approves one.",
        "Одобренных шаблонов пока нет. Следующая миссия откроется, когда Meta одобрит один.",
    ),
    (
        "A fixed message Meta approves beforehand. Only templates may start a conversation.",
        "Фиксированное сообщение, которое Meta одобряет заранее. Начать разговор могут только шаблоны.",
    ),
    (
        "A name, a language and a state.",
        "Название, язык и состояние.",
    ),
    (
        "Keys and app secret accepted by Meta (missions 4, 5).",
        "Ключи и секрет приложения приняты Meta (миссии 4 и 5).",
    ),
    (
        "Webhook connected and tested (mission 7).",
        "Вебхук подключён и проверен (миссия 7).",
    ),
    (
        "Test message sent and answered (mission 8).",
        "Тестовое сообщение отправлено и получен ответ (миссия 8).",
    ),
    (
        "Payment method: you said it is done (mission 9).",
        "Способ оплаты: вы сказали, что это сделано (миссия 9).",
    ),
    (
        "App published: you said it is done (mission 10).",
        "Приложение опубликовано: вы сказали, что это сделано (миссия 10).",
    ),
    (
        "Green: Arauto saw it at Meta. Ring: you said it is done. Amber: a notice, it does not stop you.",
        "Зелёный: Arauto увидел это у Meta. Кольцо: вы сказали, что это сделано. Янтарный: уведомление, оно вас не останавливает.",
    ),
    (
        "Move {alias} to the official API?",
        "Перенести {alias} на официальный API?",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA:",
        "Номер {alias} уходит из приложения WhatsApp и из WAHA:",
    ),
    (
        "You delete its WhatsApp account on the phone. Its history on the phone and in WAHA is lost.",
        "Вы удаляете его аккаунт WhatsApp на телефоне. История на телефоне и в WAHA будет потеряна.",
    ),
    (
        "WAHA stops serving it. The Hermes with access must not send until the end.",
        "WAHA перестаёт его обслуживать. Hermes с доступом не должны отправлять сообщения до конца.",
    ),
    (
        "Kept: the alias, the accesses, each contact's Hermes session. Not kept: groups.",
        "Сохраняется: псевдоним, доступы, сессия Hermes каждого контакта. Не сохраняются: группы.",
    ),
    (
        "The Hermes that send on this number have stopped, and nobody is in the middle of a conversation",
        "Hermes, которые отправляют сообщения с этого номера, остановлены, и никто не находится посреди разговора",
    ),
    (
        "Tick the box to confirm. Nothing was changed.",
        "Поставьте галочку для подтверждения. Ничего не изменено.",
    ),
    (
        "Type the alias to confirm:",
        "Введите псевдоним для подтверждения:",
    ),
    (
        "The alias typed is not the alias of this number. Nothing was changed.",
        "Введённый псевдоним не совпадает с псевдонимом этого номера. Ничего не изменено.",
    ),
    ("Move the number", "Перенести номер"),
    (
        "Choose the number to move. It leaves the WhatsApp app and WAHA, and comes to Meta. Its alias, its accesses and each contact's Hermes session stay.",
        "Выберите номер для переноса. Он уходит из приложения WhatsApp и из WAHA и переходит к Meta. Его псевдоним, доступы и сессия Hermes каждого контакта сохраняются.",
    ),
    ("Numbers of WAHA", "Номера WAHA"),
    (
        "No number of WAHA to move. Add and pair one with Connect WhatsApp (WAHA) first.",
        "Нет номеров WAHA для переноса. Сначала добавьте и привяжите номер через «Подключить WhatsApp (WAHA)».",
    ),
    (
        "The number {alias} leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "Номер {alias} уходит из приложения WhatsApp и из WAHA и переходит к Meta. Перед этим:",
    ),
    (
        "{alias} is not a number of WAHA of this hub.",
        "{alias} не является номером WAHA этого хаба.",
    ),
    ("Start the move", "Начать перенос"),
    (
        "A number can be on the WhatsApp app or on Meta's platform, not both.",
        "Номер может быть в приложении WhatsApp или на платформе Meta, но не в обоих сразу.",
    ),
    ("The list above, all green.", "Список выше, весь зелёный."),
    (
        "On the phone of {alias}. Its chat history on the phone is lost. Messages sent to the number until mission 17 wait at Meta.",
        "На телефоне {alias}. История чатов на телефоне будет потеряна. Сообщения, отправленные на номер до миссии 17, ждут у Meta.",
    ),
    ("On the phone", "На телефоне"),
    (
        "Open WhatsApp (or WhatsApp Business).",
        "Откройте WhatsApp (или WhatsApp Business).",
    ),
    ("Meta|Account", "Account"),
    ("Meta|Delete my account", "Delete my account"),
    (
        "Type the number and confirm.",
        "Введите номер и подтвердите.",
    ),
    ("Then", "Затем"),
    (
        "I deleted the WhatsApp account",
        "Я удалил(а) аккаунт WhatsApp",
    ),
    (
        "Arauto cannot see the phone: your tick is what it keeps.",
        "Arauto не видит телефон: он хранит только вашу галочку.",
    ),
    (
        "Meta needs a few minutes before the number is free. Wait:",
        "Meta нужно несколько минут, чтобы номер освободился. Подождите:",
    ),
    ("Time left: {left}", "Осталось времени: {left}"),
    (
        "The number should be free now.",
        "Номер уже должен быть свободен.",
    ),
    (
        "Meta refuses a number that is still on a WhatsApp app.",
        "Meta отклоняет номер, который всё ещё в приложении WhatsApp.",
    ),
    (
        "WhatsApp's own menus, on the phone. They may differ by phone and version.",
        "Собственные меню WhatsApp на телефоне. Они могут отличаться в зависимости от телефона и версии.",
    ),
    ("Send code by SMS", "Отправить код по SMS"),
    ("Send code by call", "Отправить код звонком"),
    (
        "Code Meta sent to the phone",
        "Код, который Meta отправила на телефон",
    ),
    ("Verify", "Проверить"),
    (
        "Open Phone numbers in WhatsApp Manager",
        "Откройте Phone numbers в WhatsApp Manager",
    ),
    ("{a} → {b} → {c} → {d}.", "{a} → {b} → {c} → {d}."),
    ("Meta|Account tools", "Account tools"),
    ("Meta|Add phone number", "Add phone number"),
    (
        "Type the display name of mission 11, then the number. Meta sends a code by SMS or call to the phone: type it there.",
        "Введите отображаемое имя из миссии 11, затем номер. Meta отправит код по SMS или звонком на телефон: введите его там.",
    ),
    (
        "Open the new number and copy its {a}.",
        "Откройте новый номер и скопируйте его {a}.",
    ),
    (
        "Found the number of {alias}: its code is verified.",
        "Найден номер {alias}: его код подтверждён.",
    ),
    (
        "Meta has not verified the display name yet; you can go on.",
        "Meta ещё не подтвердила отображаемое имя; можно продолжать.",
    ),
    (
        "Same telephone as {alias}. Next, Arauto registers it.",
        "Тот же телефон, что у {alias}. Далее Arauto его зарегистрирует.",
    ),
    (
        "Meta declined the display name (DECLINED). Change it (mission 11), then Check again.",
        "Meta отклонила отображаемое имя (DECLINED). Измените его (миссия 11) и проверьте снова.",
    ),
    (
        "The number Meta shows is different from the number of {alias}.",
        "Номер, который показывает Meta, отличается от номера {alias}.",
    ),
    ("This id", "Этот ID"),
    (
        "Copy the id of the right number, or add the right number in Meta.",
        "Скопируйте ID нужного номера или добавьте нужный номер в Meta.",
    ),
    (
        "Meta has not verified that this number is yours yet.",
        "Meta ещё не подтвердила, что этот номер ваш.",
    ),
    (
        "Meta sent the code to the phone. Type it below.",
        "Meta отправила код на телефон. Введите его ниже.",
    ),
    (
        "Meta refused the code (code {code}). Check it, or ask for another.",
        "Meta отклонила код (код {code}). Проверьте его или запросите другой.",
    ),
    (
        "The number of your telephone inside Meta. Different from the telephone itself.",
        "Номер вашего телефона внутри Meta. Это не сам телефон.",
    ),
    ("Digits only, about 15.", "Только цифры, около 15."),
    ("Registered", "Зарегистрирован"),
    (
        "Registered on Meta's platform.",
        "Зарегистрирован на платформе Meta.",
    ),
    (
        "{alias} is official now: same alias and accesses.",
        "{alias} теперь официальный: тот же псевдоним и доступы.",
    ),
    (
        "The WAHA session of {alias} was stopped. Its history stays in WAHA.",
        "Сессия WAHA для {alias} остановлена. Её история остаётся в WAHA.",
    ),
    (
        "The WAHA session of {alias} was logged out and deleted.",
        "Сессия WAHA для {alias} закрыта и удалена.",
    ),
    (
        "WAHA did not answer. Ask whoever runs the hub to stop the WAHA session of {alias} by hand.",
        "WAHA не ответил. Попросите того, кто обслуживает хаб, остановить сессию WAHA для {alias} вручную.",
    ),
    (
        "When Meta approves the display name later, register again, with the same PIN, for people to see the name. Keep the PIN outside Arauto: Arauto does not keep it.",
        "Когда Meta позже одобрит отображаемое имя, зарегистрируйтесь снова с тем же PIN, чтобы люди видели имя. Храните PIN вне Arauto: Arauto его не хранит.",
    ),
    (
        "Meta refused the registration (code {code}). Nothing was moved.",
        "Meta отклонила регистрацию (код {code}). Ничего не перенесено.",
    ),
    ("The way back", "Путь назад"),
    (
        "{alias} is still on WAHA, as it was. Its alias and accesses are as before.",
        "{alias} по-прежнему в WAHA, как и был. Его псевдоним и доступы прежние.",
    ),
    (
        "Install WhatsApp on the phone again and verify the number.",
        "Снова установите WhatsApp на телефон и подтвердите номер.",
    ),
    (
        "In WhatsApps, on the line {alias}: Actions → Pair again.",
        "В WhatsApps, в строке {alias}: Действия → Привязать снова.",
    ),
    ("Two-step PIN", "PIN двухэтапной проверки"),
    ("PIN (6 digits)", "PIN (6 цифр)"),
    ("Register the number", "Зарегистрировать номер"),
    (
        "Also delete the WAHA session of this number with its history",
        "Также удалить сессию WAHA этого номера вместе с историей",
    ),
    (
        "Left unticked, WAHA only stops the session and keeps its history.",
        "Если не отмечено, WAHA только останавливает сессию и хранит её историю.",
    ),
    (
        "If the number already has a two-step PIN, type it. If not, choose 6 digits: they become its PIN. Keep them outside Arauto: Meta asks for them to register again. Arauto does not keep them.",
        "Если у номера уже есть PIN двухэтапной проверки, введите его. Если нет, выберите 6 цифр: они станут его PIN. Храните их вне Arauto: Meta запрашивает их для повторной регистрации. Arauto их не хранит.",
    ),
    (
        "Registering turns the number on in Meta's platform, for Arauto.",
        "Регистрация включает номер на платформе Meta для Arauto.",
    ),
    (
        "Arauto does it; Meta has no button for it.",
        "Это делает Arauto; у Meta для этого нет кнопки.",
    ),
    ("{alias} is official", "{alias} официальный"),
    (
        "Your message arrived and Arauto's answer reached you. The Hermes with access use it as before.",
        "Ваше сообщение пришло, и ответ Arauto дошёл до вас. Hermes с доступом пользуются им как раньше.",
    ),
    ("1. From your phone", "1. С вашего телефона"),
    (
        "Write any word to {alias} on WhatsApp.",
        "Напишите любое слово номеру {alias} в WhatsApp.",
    ),
    (
        "Your message arrived, signed by Meta.",
        "Ваше сообщение пришло, подписанное Meta.",
    ),
    (
        "Nothing has arrived yet. Check that the app is published (mission 10), then write again.",
        "Пока ничего не пришло. Проверьте, что приложение опубликовано (миссия 10), и напишите снова.",
    ),
    ("Waiting for your message…", "Ожидание вашего сообщения…"),
    ("2. Arauto answers", "2. Arauto отвечает"),
    ("Send an answer", "Отправить ответ"),
    (
        "This is not a telephone. Type it with the country code, digits only after the +.",
        "Это не телефонный номер. Введите его с кодом страны, после + только цифры.",
    ),
    (
        "The PIN has 6 digits. Nothing was sent.",
        "PIN состоит из 6 цифр. Ничего не отправлено.",
    ),
    (
        "The code has 6 digits. Nothing was sent.",
        "Код состоит из 6 цифр. Ничего не отправлено.",
    ),
    (
        "This is not a number of WAHA of this hub. Nothing was changed.",
        "Это не номер WAHA этого хаба. Ничего не изменено.",
    ),
    (
        "This phone number ID already belongs to another number of the hub. Nothing was changed.",
        "Этот ID номера телефона уже принадлежит другому номеру хаба. Ничего не изменено.",
    ),
    (
        "The chat of that message is not in the hub any more. Nothing was sent.",
        "Чата с этим сообщением больше нет в хабе. Ничего не отправлено.",
    ),
    ("Restricted number", "Ограниченный номер"),
    (
        "Meta restricted an official number or its account: it cannot send until Meta lifts it. See the alerts of the account in Meta's Business settings.",
        "Meta ограничила официальный номер или его аккаунт: он не может отправлять, пока Meta не снимет ограничение. Посмотрите оповещения аккаунта в Business settings Meta.",
    ),
    ("Meta keys", "Ключи Meta"),
    (
        "Meta refused the keys of the official engine. Replace them in the setup guide of the official engine, missions 4 and 5.",
        "Meta отклонила ключи официального движка. Замените их в руководстве по настройке официального движка, миссии 4 и 5.",
    ),
    ("Payment", "Оплата"),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method in the setup guide of the official engine, mission 9.",
        "Meta отклонила отправку из-за проблемы с оплатой аккаунта. Проверьте способ оплаты в руководстве по настройке официального движка, миссия 9.",
    ),
    ("Not registered", "Не зарегистрирован"),
    (
        "Meta says an official number is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "Meta сообщает, что официальный номер не зарегистрирован в Cloud API. Зарегистрируйте его снова: Arauto ещё раз запросит PIN.",
    ),
    ("Restricted", "Ограничен"),
    ("Keys refused", "Ключи отклонены"),
    ("Payment problem", "Проблема с оплатой"),
    ("Quality high", "Качество высокое"),
    ("Quality medium", "Качество среднее"),
    ("Quality low", "Качество низкое"),
    ("Quality not rated", "Качество не оценено"),
    (
        "limit 250 people a day, shared",
        "лимит 250 человек в день, общий",
    ),
    (
        "limit 2,000 people a day, shared",
        "лимит 2 000 человек в день, общий",
    ),
    (
        "limit 10,000 people a day, shared",
        "лимит 10 000 человек в день, общий",
    ),
    (
        "limit 100,000 people a day, shared",
        "лимит 100 000 человек в день, общий",
    ),
    ("no limit on people a day", "без лимита людей в день"),
    ("name approved", "имя одобрено"),
    ("name declined", "имя отклонено"),
    ("name in review", "имя на проверке"),
    (
        "Same alias and accesses; the number leaves the phone app and WAHA. Opens the official guide at its last stage.",
        "Те же псевдоним и доступы; номер уходит из приложения на телефоне и из WAHA. Открывает официальное руководство на последнем этапе.",
    ),
    ("Move to the official API", "Перенести на официальный API"),
    (
        "WhatsApp restricted {alias}: it cannot send now.",
        "WhatsApp ограничил {alias}: сейчас он не может отправлять.",
    ),
    (
        "Meta refused the keys of {alias}. Replace them.",
        "Meta отклонила ключи {alias}. Замените их.",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method (mission 9).",
        "Meta отклонила отправку с {alias} из-за проблемы с оплатой аккаунта. Проверьте способ оплаты (миссия 9).",
    ),
    (
        "{alias} is not registered on the Cloud API. Register it again: Arauto asks for the PIN once more.",
        "{alias} не зарегистрирован в Cloud API. Зарегистрируйте его снова: Arauto ещё раз запросит PIN.",
    ),
    ("High", "Высокое"),
    ("Medium", "Среднее"),
    ("Low", "Низкое"),
    ("Unknown", "Неизвестно"),
    (
        "250 people a day, shared by every number of this business portfolio",
        "250 человек в день, общий лимит всех номеров этого бизнес-портфолио",
    ),
    (
        "2,000 people a day, shared by every number of this business portfolio",
        "2 000 человек в день, общий лимит всех номеров этого бизнес-портфолио",
    ),
    (
        "10,000 people a day, shared by every number of this business portfolio",
        "10 000 человек в день, общий лимит всех номеров этого бизнес-портфолио",
    ),
    (
        "100,000 people a day, shared by every number of this business portfolio",
        "100 000 человек в день, общий лимит всех номеров этого бизнес-портфолио",
    ),
    (
        "No limit on people a day, shared by every number of this business portfolio",
        "Без лимита людей в день, общего для всех номеров этого бизнес-портфолио",
    ),
    (
        "Meta refused the keys of this number. Use Replace keys below.",
        "Meta отклонила ключи этого номера. Используйте «Заменить ключи» ниже.",
    ),
    (
        "Meta says this number is not registered on the Cloud API. Use Register again below.",
        "Meta сообщает, что этот номер не зарегистрирован в Cloud API. Используйте «Зарегистрировать снова» ниже.",
    ),
    (
        "Meta refused a send for a payment problem of the account. Check the payment method (mission 9 of the setup guide).",
        "Meta отклонила отправку из-за проблемы с оплатой аккаунта. Проверьте способ оплаты (миссия 9 руководства по настройке).",
    ),
    (
        "WhatsApp restricted this number: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp ограничил этот номер: сейчас он не может отправлять. Посмотрите оповещения аккаунта в Business settings Meta.",
    ),
    (
        "Meta refused the registration (code {code}). The number stays as it was.",
        "Meta отклонила регистрацию (код {code}). Номер остался как был.",
    ),
    (
        "Registered again. The number answers as before.",
        "Зарегистрирован снова. Номер отвечает как раньше.",
    ),
    (
        "The templates were read from Meta.",
        "Шаблоны прочитаны у Meta.",
    ),
    ("Quality", "Качество"),
    ("Messaging limit", "Лимит сообщений"),
    ("Not read from Meta yet", "Ещё не прочитано у Meta"),
    ("Display name", "Отображаемое имя"),
    ("Declined", "Отклонено"),
    ("In review", "На проверке"),
    ("Templates", "Шаблоны"),
    (
        "No template yet. Press Refresh from Meta to read the list.",
        "Шаблонов пока нет. Нажмите «Обновить из Meta», чтобы прочитать список.",
    ),
    ("Header", "Заголовок"),
    ("Values", "Значения"),
    ("text", "текст"),
    ("image", "изображение"),
    ("not supported", "не поддерживается"),
    (
        "Templates are created in Meta's tools. Only approved ones can be sent.",
        "Шаблоны создаются в инструментах Meta. Отправлять можно только одобренные.",
    ),
    ("Replace keys", "Заменить ключи"),
    (
        "Opens mission 4 with an empty field. Mission 5 does the same for the app secret.",
        "Открывает миссию 4 с пустым полем. Миссия 5 делает то же для секрета приложения.",
    ),
    ("Setup guide", "Руководство по настройке"),
    ("Register again", "Зарегистрировать снова"),
    (
        "Meta asks for it after a new display name is approved: type the PIN again, the same as before. Arauto does not keep it.",
        "Meta запрашивает его после одобрения нового отображаемого имени: введите PIN снова, тот же, что раньше. Arauto его не хранит.",
    ),
    (
        "These WhatsApp command chats end with the move, and Arauto stops protecting them:",
        "Эти командные чаты WhatsApp заканчиваются с переносом, и Arauto перестаёт их защищать:",
    ),
    (
        "{hermes}: its own WhatsApp runs on this number. Its record of who gives it orders is removed; it then takes orders from another Hermes by notes.",
        "{hermes}: его собственный WhatsApp работает на этом номере. Запись о том, кто отдаёт ему приказы, удаляется; после этого он получает приказы от другого Hermes через заметки.",
    ),
    (
        "{hermes}: this number gives it orders on WhatsApp. This number leaves its record.",
        "{hermes}: этот номер отдаёт ему приказы в WhatsApp. Этот номер исчезает из его записи.",
    ),
    ("Template", "Шаблон"),
    (
        "The quality Meta gives {alias} dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "Качество, которое Meta присваивает {alias}, упало до низкого. Meta может ограничить номер: отправляйте меньше сообщений, которых люди не ждут.",
    ),
    (
        "The quality Meta gives an official number dropped to low. Meta may restrict it: send fewer messages that people do not expect.",
        "Качество, которое Meta присваивает официальному номеру, упало до низкого. Meta может ограничить номер: отправляйте меньше сообщений, которых люди не ждут.",
    ),
    (
        "The quality Meta gives {alias} dropped to medium. Send fewer messages that people do not expect.",
        "Качество, которое Meta присваивает {alias}, упало до среднего. Отправляйте меньше сообщений, которых люди не ждут.",
    ),
    (
        "The quality Meta gives an official number dropped to medium. Send fewer messages that people do not expect.",
        "Качество, которое Meta присваивает официальному номеру, упало до среднего. Отправляйте меньше сообщений, которых люди не ждут.",
    ),
    (
        "Meta paused the template {template}: it cannot be sent until Meta lifts the pause. See it in the Actions of an official number.",
        "Meta приостановила шаблон {template}: его нельзя отправлять, пока Meta не снимет паузу. Посмотрите его в «Действиях» официального номера.",
    ),
    (
        "Meta disabled the template {template}: it cannot be sent any more. See it in the Actions of an official number.",
        "Meta отключила шаблон {template}: его больше нельзя отправлять. Посмотрите его в «Действиях» официального номера.",
    ),
    (
        "Meta paused or disabled a template of the official numbers. See it in the Actions of an official number.",
        "Meta приостановила или отключила шаблон официальных номеров. Посмотрите его в «Действиях» официального номера.",
    ),
    (
        "The number {alias} ({phone}) leaves the WhatsApp app and WAHA, and comes to Meta. Before that:",
        "Номер {alias} ({phone}) уходит из приложения WhatsApp и из WAHA и переходит к Meta. Перед этим:",
    ),
    ("Keys", "Ключи"),
    (
        "Set {set} · Meta accepted them {ok}",
        "Заданы {set} · Meta приняла {ok}",
    ),
    ("Set {set}", "Заданы {set}"),
    ("Not set", "Не заданы"),
    (
        "Meta refused the keys of {alias}. Replace them in its Actions, Replace keys.",
        "Meta отклонила ключи {alias}. Замените их в «Действиях» номера, «Заменить ключи».",
    ),
    (
        "Meta says {alias} is not registered on the Cloud API. Register it again in its Actions, Register again.",
        "Meta сообщает, что {alias} не зарегистрирован в Cloud API. Зарегистрируйте его снова в «Действиях» номера, «Зарегистрировать снова».",
    ),
    (
        "Meta refused a send of {alias} for a payment problem of the account. Check the payment method in mission 9 of the setup guide.",
        "Meta отклонила отправку с {alias} из-за проблемы с оплатой аккаунта. Проверьте способ оплаты в миссии 9 руководства по настройке.",
    ),
    (
        "WhatsApp restricted {alias}: it cannot send now. See the alerts of the account in Meta's Business settings.",
        "WhatsApp ограничил {alias}: сейчас он не может отправлять. Посмотрите оповещения аккаунта в Business settings Meta.",
    ),
    (
        "{alias} takes orders for {hermes}. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} принимает приказы для {hermes}. Переведите его в режим «Обслуживание публики», прежде чем переносить на официальный API. Ничего не изменено.",
    ),
    (
        "Reconnect {hermes} to receive orders from {number}: its connector is older than this kind of number.",
        "Переподключите {hermes}, чтобы получать приказы от {number}: его коннектор старше этого типа номера.",
    ),
    ("Public service", "Обслуживание публики"),
    ("Orders for {hermes}", "Приказы для {hermes}"),
    ("Orders: no Hermes", "Приказы: нет Hermes"),
    (
        "No telephone: nothing here is an order",
        "Нет телефонов: здесь ничто не приказ",
    ),
    (
        "This number takes orders for another Hermes: only that Hermes can have access to it. Set it to Public service first. Nothing was saved.",
        "Этот номер принимает приказы для другого Hermes: доступ к нему может иметь только этот Hermes. Сначала переведите его в режим «Обслуживание публики». Ничего не было сохранено.",
    ),
    (
        "{alias} takes orders for {hermes} through Arauto, so it cannot be in this record. Nothing was changed.",
        "{alias} принимает приказы для {hermes} через Arauto, поэтому не может быть в этой записи. Ничего не изменено.",
    ),
    ("Numbers and roles", "Номера и роли"),
    ("Role of {alias}", "Роль {alias}"),
    (
        "Anyone can write here. What people write is data, never an order.",
        "Здесь может писать любой. То, что пишут люди, — данные, а не приказ.",
    ),
    ("Orders for one Hermes", "Приказы для одного Hermes"),
    (
        "Only the telephones on the list give orders. Anyone else gets no reply and wakes nobody.",
        "Приказы отдают только телефоны из списка. Остальные не получают ответа и никого не пробуждают.",
    ),
    (
        "Telephones that may give orders",
        "Телефоны, которые могут отдавать приказы",
    ),
    (
        "One per line, with + and the country code. At most 16.",
        "По одному в строке, с + и кодом страны. Не более 16.",
    ),
    (
        "No telephone yet: nothing on this number will be an order.",
        "Пока нет телефонов: ничто на этом номере не будет приказом.",
    ),
    ("{n} of 16: remove {k}.", "{n} из 16: удалите {k}."),
    ("16 of 16: the list is full.", "16 из 16: список заполнен."),
    ("{n} of 16", "{n} из 16"),
    (
        "is not a telephone: start with + and the country code.",
        "не является телефоном: начните с + и кода страны.",
    ),
    (
        "From now on every message on {alias} is data again, and its list of telephones is cleared. Order conversations already in {hermes} stay there.",
        "С этого момента каждое сообщение на {alias} снова считается данными, а список телефонов очищается. Разговоры с приказами, уже находящиеся в {hermes}, остаются там.",
    ),
    (
        "Make {alias} take orders for {hermes}?",
        "Сделать так, чтобы {alias} принимал приказы для {hermes}?",
    ),
    ("Telephones on the list", "Телефонов в списке"),
    ("none yet", "пока нет"),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "Каждое сообщение с телефона из этого списка становится приказом для {hermes}, который выполняет его доступными ему инструментами. Неверный телефон отдаёт приказы постороннему. Пока номер принимает приказы, пользоваться им может только {hermes}.",
    ),
    (
        "If {hermes} also has its own WhatsApp link on this number, turn it off: every message would wake {hermes} twice. Arauto cannot check this.",
        "Если у {hermes} на этом номере есть и собственная связь с WhatsApp, отключите её: каждое сообщение будило бы {hermes} дважды. Arauto не может это проверить.",
    ),
    (
        "Yes, take orders for {hermes}",
        "Да, принимать приказы для {hermes}",
    ),
    ("Refused", "Отказано"),
    (
        "Only a number on WAHA can take orders. A number on the official API serves the public. Nothing was changed.",
        "Принимать приказы может только номер на WAHA. Номер на официальном API обслуживает публику. Ничего не изменено.",
    ),
    (
        "{others} also has access to {alias}. A number that takes orders belongs to one Hermes: remove that access first. Nothing was changed.",
        "{others} тоже имеет доступ к {alias}. Номер, принимающий приказы, принадлежит одному Hermes: сначала уберите этот доступ. Ничего не изменено.",
    ),
    (
        "{hermes} needs Read, Send and Be woken on {alias} to take orders there. Missing: {verbs}. Nothing was changed.",
        "{hermes} нужны права «Читать», «Отправлять» и «Пробуждаться» на {alias}, чтобы принимать там приказы. Не хватает: {verbs}. Ничего не изменено.",
    ),
    (
        "{alias} is in the WhatsApp orders record of {hermes} (action Orders). A number in that record cannot take orders through Arauto: clear it there first. Nothing was changed.",
        "{alias} есть в записи приказов WhatsApp для {hermes} (действие «Приказы»). Номер из этой записи не может принимать приказы через Arauto: сначала уберите его оттуда. Ничего не изменено.",
    ),
    (
        "Choose the Hermes that takes the orders. Nothing was changed.",
        "Выберите Hermes, который принимает приказы. Ничего не изменено.",
    ),
    (
        "Saved. {alias} takes orders for {hermes}. Telephones on the list: {n}.",
        "Сохранено. {alias} принимает приказы для {hermes}. Телефонов в списке: {n}.",
    ),
    (
        "Saved. {alias} serves the public: every message is data again, and its list is cleared.",
        "Сохранено. {alias} обслуживает публику: каждое сообщение снова данные, а список очищен.",
    ),
    (
        "{alias} takes orders but has no Hermes now. Set it to Public service before moving it to the official API. Nothing was changed.",
        "{alias} принимает приказы, но сейчас у него нет Hermes. Переведите его в режим «Обслуживание публики», прежде чем переносить на официальный API. Ничего не изменено.",
    ),
    (
        "{alias} takes orders but has no Hermes now, so it cannot be in this record. Nothing was changed.",
        "{alias} принимает приказы, но сейчас у него нет Hermes, поэтому он не может быть в этой записи. Ничего не изменено.",
    ),
    (
        "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. Everyone else who writes to this number is served by the same Hermes, as the public. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
        "Каждое сообщение с телефона из этого списка становится приказом для {hermes}, который выполняет его доступными ему инструментами. Всех остальных, кто пишет на этот номер, обслуживает тот же Hermes — как публику. Неверный телефон отдаёт приказы постороннему. Пока номер принимает приказы, пользоваться им может только {hermes}.",
    ),
    (
        "Public service and orders for {hermes}",
        "Обслуживание публики и приказы для {hermes}",
    ),
    (
        "Listed telephones give orders, each in their own chat. Everyone else is served as the public, and so is a listed person whose telephone WhatsApp does not tell.",
        "Телефоны из списка отдают приказы, каждый в своём чате. Всех остальных обслуживают как публику — так же, как и человека из списка, чей телефон WhatsApp не сообщает.",
    ),
    (
        "Filled in with the telephones that give {hermes} orders in the AI agents tab. Check them: from here on this list is separate.",
        "Заполнен телефонами, которые отдают приказы {hermes} на вкладке ИИ-агенты. Проверьте их: отныне этот список отдельный.",
    ),
    (
        "Arauto does not wake {hermes} in these chats: its own channel answers them. The exception is a message whose telephone is not known: it still wakes {hermes}, as data.",
        "Arauto не будит {hermes} в этих чатах: на них отвечает его собственный канал. Исключение — сообщение, телефон которого неизвестен: оно всё равно будит {hermes}, как данные.",
    ),
    (
        "Public service for anyone, orders for one Hermes from listed telephones, or both.",
        "Обслуживание публики для всех, приказы для одного Hermes с телефонов из списка, или и то и другое.",
    ),
    (
        "Public service and orders for one Hermes",
        "Обслуживание публики и приказы для одного Hermes",
    ),
    (
        "Public service and orders: no Hermes",
        "Обслуживание публики и приказы: нет Hermes",
    ),
    (
        "Make {alias} serve the public and take orders for {hermes}?",
        "Сделать так, чтобы {alias} обслуживал публику и принимал приказы для {hermes}?",
    ),
    (
        "Yes, serve the public and take orders for {hermes}",
        "Да, обслуживать публику и принимать приказы для {hermes}",
    ),
    (
        "Saved. {alias} serves the public and takes orders for {hermes}. Telephones on the list: {n}.",
        "Сохранено. {alias} обслуживает публику и принимает приказы для {hermes}. Телефонов в списке: {n}.",
    ),
    (
        "From now on only the telephones on the list are answered on {alias}. Anyone else gets no reply and wakes nobody.",
        "Отныне на {alias} отвечают только телефонам из списка. Остальные не получают ответа и никого не будят.",
    ),
    (
        "Show steps in the order chats",
        "Показывать шаги в чатах приказов",
    ),
    (
        "While {hermes} works on an order, the person who gave it sees in that chat the name of each tool it starts. A step may be missing. The public never sees them.",
        "Пока {hermes} работает над приказом, тот, кто его отдал, видит в этом чате название каждого запускаемого им инструмента. Какой-то шаг может отсутствовать. Публика их никогда не видит.",
    ),
    ("Shows steps", "Показывает шаги"),
    (
        "Only a number that takes orders can show steps. Nothing was changed.",
        "Показывать шаги может только номер, который принимает приказы. Ничего не изменено.",
    ),
    (
        "Reconnect {hermes} to show steps on {number}: its connector is older than this option.",
        "Переподключите {hermes}, чтобы показывать шаги на {number}: его коннектор старше этой опции.",
    ),
    (
        "{alias} was changed after you opened this window. Nothing was saved. The window now shows what is saved: make your change again.",
        "{alias} был изменён после того, как вы открыли это окно. Ничего не сохранено. Теперь окно показывает сохранённое: внесите изменение заново.",
    ),
    ("stage|Number", "Номер"),
    ("Have a template approved", "Получить одобрение шаблона"),
    (
        "This business portfolio is already the account {account}. Use the account {account}, or another portfolio. Nothing was saved.",
        "Это бизнес-портфолио уже является аккаунтом {account}. Используйте аккаунт {account} или другое портфолио. Ничего не сохранено.",
    ),
    (
        "This app already belongs to the account {account}. Make a new app for this account (mission 2): an app sends its WhatsApp events to one address only. Nothing was saved.",
        "Это приложение уже принадлежит аккаунту {account}. Создайте для этого аккаунта новое приложение (миссия 2): приложение отправляет свои события WhatsApp только на один адрес. Ничего не сохранено.",
    ),
    (
        "This Messaging account already belongs to the account {account}. Nothing was saved.",
        "Этот аккаунт для сообщений уже принадлежит аккаунту {account}. Ничего не сохранено.",
    ),
    (
        "This test number already belongs to the account {account}. Nothing was saved.",
        "Этот тестовый номер уже принадлежит аккаунту {account}. Ничего не сохранено.",
    ),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32, starting with a letter or a digit.",
        "Строчные буквы, цифры, дефис и подчёркивание, до 32 символов, начиная с буквы или цифры.",
    ),
    (
        "Use only lowercase letters, digits, hyphen and underscore. Nothing was saved.",
        "Используйте только строчные буквы, цифры, дефис и подчёркивание. Ничего не сохранено.",
    ),
    (
        "Arauto guides you through Meta in short missions: 13 to set up the account, then 4 or 5 to add a number. Each one opens the exact Meta screen, tells you what to copy and where to paste it, and checks it at once.",
        "Arauto проведёт вас по Meta короткими миссиями: 13, чтобы настроить аккаунт, затем 4 или 5, чтобы добавить номер. Каждая открывает нужный экран Meta, говорит, что скопировать и куда вставить, и сразу проверяет.",
    ),
    (
        "Only for the last stage: a telephone for the new number, or the phone of the number you will move.",
        "Только для последнего этапа: телефон для нового номера или телефон с номером, который вы переносите.",
    ),
    ("Name this account", "Дайте имя этому аккаунту"),
    ("Account name", "Имя аккаунта"),
    (
        "The name {name} is already used by another account. Nothing was saved.",
        "Имя {name} уже используется другим аккаунтом. Ничего не сохранено.",
    ),
    (
        "Saved. This account is called {name}.",
        "Сохранено. Этот аккаунт называется {name}.",
    ),
    (
        "{a}: type a name (for example “Arauto {account}”) and your e-mail. {b}.",
        "{a}: введите имя (например, «Arauto {account}») и свой e-mail. {b}.",
    ),
    (
        "This key is not for Arauto. Arauto only sends the templates; another system of yours may create them, and it needs its own key. Arauto has no field for it. If no other system creates templates for this account, tick it and go on.",
        "Этот ключ не для Arauto. Arauto только отправляет шаблоны; их может создавать другая ваша система, и ей нужен собственный ключ. Для него у Arauto нет поля. Если для этого аккаунта шаблоны не создаёт никакая другая система, поставьте галочку и продолжайте.",
    ),
    ("{a}: only {manage}.", "{a}: только {manage}."),
    (
        "I made it and gave it to the team of the templates system, or no other system creates templates",
        "Я создал(а) ключ и передал(а) его команде системы шаблонов, или шаблоны не создаёт никакая другая система",
    ),
    (
        "Create the template in WhatsApp Manager. Meta reviews it. Arauto only reads the list from Meta and sends approved templates.",
        "Создайте шаблон в WhatsApp Manager. Meta его проверит. Arauto только читает список из Meta и отправляет одобренные шаблоны.",
    ),
    (
        "No template yet. When you create it in WhatsApp Manager, it shows here.",
        "Шаблонов пока нет. Когда вы создадите шаблон в WhatsApp Manager, он появится здесь.",
    ),
    (
        "Display name: Meta has not verified it yet; you can go on (mission 11).",
        "Отображаемое имя: Meta ещё не проверила его; можно продолжать (миссия 11).",
    ),
    (
        "Template approved (mission 13).",
        "Шаблон одобрен (миссия 13).",
    ),
    (
        "Choose how to add the number",
        "Выберите, как добавить номер",
    ),
    ("Ready, and name the number", "Всё готово: дайте имя номеру"),
    (
        "13 missions to set up the account, then 4 or 5 to add a number",
        "13 миссий, чтобы настроить аккаунт, затем 4 или 5, чтобы добавить номер",
    ),
    (
        "{done} done of {all} · choose how to add the number",
        "Выполнено: {done} из {all} · выберите, как добавить номер",
    ),
    ("{done} done · 1 left", "Выполнено: {done} · осталось: 1"),
    (
        "The next mission opens when the name is saved.",
        "Следующая миссия откроется, когда имя будет сохранено.",
    ),
    (
        "Choose one to go on.",
        "Выберите один вариант, чтобы продолжить.",
    ),
    ("Official account · {name}", "Официальный аккаунт · {name}"),
    ("Official account", "Официальный аккаунт"),
    ("Meta account", "Аккаунт Meta"),
    (
        "The 17 missions and what Meta says now.",
        "17 миссий и то, что Meta говорит сейчас.",
    ),
    ("A new number", "Новый номер"),
    (
        "A telephone that is not on WhatsApp on any phone, or that you can take out of it.",
        "Телефонный номер, которого нет в WhatsApp ни на одном телефоне или который можно оттуда убрать.",
    ),
    ("Move a number from WAHA", "Перенести номер из WAHA"),
    (
        "The number leaves WAHA and the WhatsApp app on the phone; its old conversations stay behind.",
        "Номер уходит из WAHA и из приложения WhatsApp на телефоне; его старые переписки остаются на прежнем месте.",
    ),
    (
        "The account {name} is ready. Now add the number people will write to.",
        "Аккаунт {name} готов. Теперь добавьте номер, на который будут писать люди.",
    ),
    (
        "How do you add the number?",
        "Как вы хотите добавить номер?",
    ),
    (
        "Next: 5 missions to move the number.",
        "Далее: 5 миссий, чтобы перенести номер.",
    ),
    (
        "The account {name} is ready for a number. Before that:",
        "Аккаунт {name} готов к добавлению номера. Сначала:",
    ),
    ("Name the number", "Дайте имя номеру"),
    ("Alias of the new number", "Псевдоним нового номера"),
    (
        "Saved. The number will be called {alias}.",
        "Сохранено. Номер будет называться {alias}.",
    ),
    (
        "Arauto uses the code once and keeps it nowhere.",
        "Arauto использует код один раз и нигде его не хранит.",
    ),
    (
        "Found the number of {alias}: {phone}.",
        "Найден номер {alias}: {phone}.",
    ),
    ("Found the number of {alias}.", "Найден номер {alias}."),
    (
        "Next, Arauto registers it.",
        "Затем Arauto его зарегистрирует.",
    ),
    (
        "Meta refused the registration (code {code}). Check the 6 digits and register again. Nothing was saved.",
        "Meta отклонила регистрацию (код {code}). Проверьте 6 цифр и зарегистрируйте номер снова. Ничего не сохранено.",
    ),
    (
        "{alias} is on the account {account}: it uses its keys and its templates.",
        "{alias} относится к аккаунту {account}: использует его ключи и его шаблоны.",
    ),
    (
        "When Meta approves the display name later, Arauto tells you in the alerts: register again, with the same PIN, for people to see the name.",
        "Когда Meta позже одобрит отображаемое имя, Arauto сообщит об этом в оповещениях: зарегистрируйтесь снова с тем же PIN, чтобы люди видели имя.",
    ),
    (
        "Your message arrived and Arauto's answer reached you. The number is in the list as official · Meta · {account}, Connected, with no Hermes with access yet.",
        "Ваше сообщение пришло, и ответ Arauto дошёл до вас. Номер в списке отображается как официальный · Meta · {account}, Подключён, пока без Hermes с доступом.",
    ),
    (
        "Write any word to {alias} ({phone}) on WhatsApp.",
        "Напишите любое слово на {alias} ({phone}) в WhatsApp.",
    ),
    ("Ready", "Готово"),
    ("Removed the account {name}.", "Аккаунт {name} удалён."),
    ("1 number", "1 номер"),
    ("{n} numbers", "Номеров: {n}"),
    ("Official accounts", "Официальные аккаунты"),
    ("Account", "Аккаунт"),
    ("Add a number", "Добавить номер"),
    (
        "Each account has its own business portfolio, app, keys and webhook address. A number uses only the keys of its account.",
        "У каждого аккаунта свои бизнес-портфолио, приложение, ключи и адрес вебхука. Номер использует только ключи своего аккаунта.",
    ),
    (
        "Set up another Meta account",
        "Настроить другой аккаунт Meta",
    ),
    ("{n} of {all}", "{n} из {all}"),
    ("Official account · Meta", "Официальный аккаунт · Meta"),
    (
        "Opens mission 4 of this account with an empty field.",
        "Открывает миссию 4 этого аккаунта с пустым полем.",
    ),
    (
        "The missions of this account and what Meta says now.",
        "Миссии этого аккаунта и то, что Meta говорит сейчас.",
    ),
    ("Remove account", "Удалить аккаунт"),
    (
        "Remove its numbers first: {name} has 1 number.",
        "Сначала удалите его номера: у {name} 1 номер.",
    ),
    (
        "Remove its numbers first: {name} has {n} numbers.",
        "Сначала удалите его номера: у {name} номеров: {n}.",
    ),
    (
        "Asks you to type the account name.",
        "Просит ввести имя аккаунта.",
    ),
    (
        "A number that was removed still names this account, so it cannot be removed. Nothing was changed.",
        "Удалённый номер всё ещё указывает на этот аккаунт, поэтому аккаунт нельзя удалить. Ничего не изменено.",
    ),
    ("Remove the account {name}?", "Удалить аккаунт {name}?"),
    (
        "Its keys and app secret are erased from Arauto. Meta keeps the portfolio, the app and the Messaging account: delete them there if you want.",
        "Его ключи и секрет приложения стираются из Arauto. Meta сохраняет бизнес-портфолио, приложение и аккаунт для сообщений: при желании удалите их там.",
    ),
    (
        "Type the account name to confirm",
        "Введите имя аккаунта для подтверждения",
    ),
    (
        "The name typed is not the name of this account. Nothing was changed.",
        "Введённое имя не совпадает с именем этого аккаунта. Ничего не изменено.",
    ),
    (
        "official · Meta · {account}",
        "официальный · Meta · {account}",
    ),
    ("1 ready", "Готово: 1"),
    ("{n} ready", "Готово: {n}"),
    ("1 setting up", "Настраивается: 1"),
    ("{n} setting up", "Настраивается: {n}"),
    ("1 with keys refused", "С отклонёнными ключами: 1"),
    ("{n} with keys refused", "С отклонёнными ключами: {n}"),
    (
        "Meta refused the keys of the account {account} (mission 4).",
        "Meta отклонила ключи аккаунта {account} (миссия 4).",
    ),
    ("AI agents", "ИИ-агенты"),
    ("Your [AI agents]", "Ваши [ИИ-агенты]"),
    ("Connect an agent", "Подключить агента"),
    ("Agent", "Агент"),
    ("Connection", "Подключение"),
    (
        "No agent yet. Connect the first one with the \"Connect an agent\" button.",
        "Агентов пока нет. Подключите первого кнопкой \"Подключить агента\".",
    ),
    (
        "OAuth sign-in · {platform}",
        "Вход через OAuth · {platform}",
    ),
    (
        "\"Numbers\" are the ones the agent reaches. For a Hermes or an OpenClaw, the connection is the connector its device declared: it is not verified. An agent of another platform has no connector: it signs in by OAuth, approved by you.",
        "\"Номера\" - это те, до которых агент дотягивается. У Hermes или OpenClaw подключение - это коннектор, который объявило его устройство: он не проверяется. У агента другой платформы коннектора нет: он входит через OAuth с вашего одобрения.",
    ),
    ("Continue sign-in", "Продолжить вход"),
    (
        "The connector confirms this approval when it runs. If the {who} said its program was replaced or a key was made, its gateway must restart once. Issuing another invite cancels this approval.",
        "Коннектор подтверждает это одобрение, когда запускается. Если {who} сообщил, что его программа заменена или создан ключ, его gateway нужно один раз перезапустить. Выдача другого приглашения отменяет это одобрение.",
    ),
    (
        "You give the {who} a name here.",
        "Здесь вы даёте {who} имя.",
    ),
    (
        "The hub draws an invite and writes a message with it, which you send to that OpenClaw in a chat where you give it commands, and nowhere else.",
        "Хаб формирует приглашение и пишет с ним сообщение, которое вы отправляете этому OpenClaw в чате, где даёте ему команды, и больше нигде.",
    ),
    (
        "The {who} downloads the connector from this hub and answers with a verification code of 6 digits.",
        "{who} скачивает коннектор с этого хаба и отвечает проверочным кодом из 6 цифр.",
    ),
    (
        "You type the code here and approve. Done: the {who} shows as connected as soon as its connector confirms.",
        "Вы вводите код здесь и одобряете. Готово: {who} отображается как подключённый, как только его коннектор это подтвердит.",
    ),
    (
        "What name will this {who} have in the panel?",
        "Какое имя будет у этого {who} в панели?",
    ),
    ("Name of the {who}", "Имя {who}"),
    (
        "The {who} reads the deadline in UTC: {utc}.",
        "{who} читает срок в UTC: {utc}.",
    ),
    (
        "The message tells the {who} to download the connector from this hub, and the downloads folder is empty. Nothing was issued. Issue the invite of {name} with the {command} command, on the hub's server.",
        "Сообщение велит {who} скачать коннектор с этого хаба, а папка загрузок пуста. Ничего не выпущено. Выпустите приглашение для {name} командой {command} на сервере хаба.",
    ),
    ("Waiting for the {who} {name}", "Ожидание {who} {name}"),
    (
        "Each step lights up when the hub actually observes it. If the {who} asks for approval to run the command, you are the one who approves, in the command channel.",
        "Каждый шаг загорается, когда хаб действительно его наблюдает. Если {who} попросит разрешения выполнить команду, одобряете её вы — в командном канале.",
    ),
    (
        "The message of this invite cannot be shown again. If it did not reach the {who}, issue another invite: this one then stops working.",
        "Сообщение этого приглашения нельзя показать снова. Если оно не дошло до {who}, выпустите другое приглашение: это перестанет работать.",
    ),
    (
        "The {who} may be waiting for your approval to run the command, in the command channel.",
        "Возможно, {who} ждёт вашего разрешения выполнить команду, в командном канале.",
    ),
    (
        "The {who} may not reach this hub: check that its machine reaches the address of the hub.",
        "Возможно, {who} не достаёт до этого хаба: проверьте, что его машина доходит до адреса хаба.",
    ),
    (
        "The message may have gone to another chat: it only works in the command channel of this {who}.",
        "Возможно, сообщение ушло в другой чат: оно работает только в командном канале этого {who}.",
    ),
    (
        "machine \"{host}\" · system \"{os}\" · {who} \"{version}\" (not verified)",
        "машина «{host}» · система «{os}» · {who} «{version}» (не проверено)",
    ),
    (
        "If the {who} was off and there was use, someone used a copy.",
        "Если {who} был выключен, а использование было, кто-то воспользовался копией.",
    ),
    (
        "Type the code the {who} answered in the command channel. The panel never shows this code.",
        "Введите код, который {who} прислал в ответ в командном канале. Панель никогда не показывает этот код.",
    ),
    (
        "The invite expired, was cancelled, or the request was already resolved. If the {who} answered no code, do not approve; if it answered AR-102, another device used the invite. To connect, issue another invite.",
        "Срок приглашения истёк, оно было отменено, или запрос уже обработан. Если {who} не прислал код, не одобряйте; если он ответил AR-102, приглашение использовало другое устройство. Чтобы подключить, выпустите другое приглашение.",
    ),
    (
        "After copying, paste it into the command channel of the {who} {name}. Nowhere else.",
        "После копирования вставьте его в командный канал {who} {name}. Больше никуда.",
    ),
    (
        "Let's connect your first {who}",
        "Подключим ваш первый {who}",
    ),
    ("Connect {who}", "Подключить {who}"),
    ("Waiting for sign-in", "Ожидает входа"),
    ("Sign-in revoked", "Вход отозван"),
    ("Sign-in closed", "Вход закрыт"),
    (
        "{name} has no subscription to new notes: a note to it waits until it calls the hub. On {platform}, ask {name} to subscribe.",
        "У {name} нет подписки на новые заметки: заметка для него ждёт, пока он не обратится к хабу. На {platform} попросите {name} подписаться.",
    ),
    (
        "The title has from 1 to 60 characters, in one line.",
        "Заголовок содержит от 1 до 60 символов в одной строке.",
    ),
    (
        "The specialty has from 1 to 120 characters, in one line.",
        "Специализация содержит от 1 до 120 символов в одной строке.",
    ),
    (
        "{name} is already the name of an agent. Choose another one.",
        "{name} уже является именем агента. Выберите другое.",
    ),
    (
        "Runs on your server. An invite in its command channel and a code you type here.",
        "Работает на вашем сервере. Приглашение в его командном канале и код, который вы вводите здесь.",
    ),
    (
        "Runs on your server, beside the OpenClaw gateway. The same connector: an invite and a code you type here.",
        "Работает на вашем сервере, рядом со шлюзом OpenClaw. Тот же коннектор: приглашение и код, который вы вводите здесь.",
    ),
    (
        "Runs on ChatGPT. You add this hub's address there and approve the sign-in here. Once it subscribes, a new note wakes it.",
        "Работает в ChatGPT. Вы добавляете там адрес этого хаба и одобряете вход здесь. После подписки новая заметка его будит.",
    ),
    (
        "Runs on xAI's cloud. You add this hub's address to the bot and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Работает в облаке xAI. Вы добавляете адрес этого хаба боту и одобряете вход здесь. Он читает свои заметки, когда обращается к хабу: пока ничто его не будит.",
    ),
    (
        "Runs on Anthropic's cloud. You add this hub's address on Claude as a connector and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        "Работает в облаке Anthropic. Вы добавляете адрес этого хаба в Claude как коннектор и одобряете вход здесь. Он читает свои заметки, когда обращается к хабу: пока ничто его не будит.",
    ),
    ("Sign-in", "Вход"),
    ("Which kind of agent?", "Какого типа агент?"),
    (
        "On your server · with the connector",
        "На вашем сервере · с коннектором",
    ),
    (
        "On another platform · with OAuth sign-in",
        "На другой платформе · со входом через OAuth",
    ),
    ("Not available yet", "Пока недоступно"),
    (
        "You give the agent a name, a title and a specialty here.",
        "Здесь вы даёте агенту имя, заголовок и специализацию.",
    ),
    (
        "On {platform}, you add this hub's address and start the sign-in.",
        "В {platform} вы добавляете адрес этого хаба и начинаете вход.",
    ),
    (
        "{platform} opens a page of this hub: you choose this agent there and approve, with your passkey.",
        "{platform} открывает страницу этого хаба: там вы выбираете этого агента и одобряете с помощью passkey.",
    ),
    (
        "Done: the agent shows as connected. It has no WhatsApp numbers in this version.",
        "Готово: агент отображается как подключённый. В этой версии у него нет номеров WhatsApp.",
    ),
    ("Name of the agent", "Имя агента"),
    (
        "Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. It does not change afterwards.",
        "Строчные буквы, цифры, дефис и подчёркивание, до 32 символов, начиная с буквы или цифры. Потом имя не меняется.",
    ),
    ("Title", "Заголовок"),
    ("Specialty", "Специализация"),
    (
        "Title and specialty appear to the other agents in the directory.",
        "Заголовок и специализация видны другим агентам в каталоге.",
    ),
    ("Create the line", "Создать строку"),
    ("Open the org chart", "Открыть оргструктуру"),
    (
        "The sign-in of {name} closes 30 minutes after it was opened. Continue from its line.",
        "Вход для {name} закрывается через 30 минут после открытия. Продолжите из его строки.",
    ),
    ("{name} is connected.", "{name} подключён."),
    (
        "On {platform}, ask {name} to subscribe to new notes: then a note wakes it. Place it in the org chart and create its links: without a link, no note reaches it.",
        "Попросите {name} в {platform} подписаться на новые заметки: тогда заметка будет его будить. Поместите его в оргструктуру и создайте его связи: без связи ни одна заметка до него не дойдёт.",
    ),
    (
        "{name} reads its notes when it calls the hub. Place it in the org chart and create its links: without a link, no note reaches it.",
        "{name} читает свои заметки, когда обращается к хабу. Поместите его в оргструктуру и создайте его связи: без связи ни одна заметка до него не дойдёт.",
    ),
    (
        "Add this hub to {platform}",
        "Добавьте этот хаб в {platform}",
    ),
    ("Add to Claude", "Добавить в Claude"),
    (
        "(opens Claude in a new tab)",
        "(открывает Claude в новой вкладке)",
    ),
    (
        "Claude opens its “Add custom connector” window with the name Arauto and this address filled in.",
        "Claude открывает окно «Добавить пользовательский коннектор» с уже заполненными именем Arauto и этим адресом.",
    ),
    (
        "Owner of a Claude organization?",
        "Владелец организации в Claude?",
    ),
    (
        "Add it for the whole organization",
        "Добавить для всей организации",
    ),
    ("Or copy the address:", "Или скопируйте адрес:"),
    (
        "On {platform}, add the connector with the button above, or a new custom connector with this address.",
        "В {platform} добавьте коннектор кнопкой выше или новый пользовательский коннектор с этим адресом.",
    ),
    (
        "On {platform}, add a new app (an MCP server) with this address.",
        "В {platform} добавьте новое приложение (MCP-сервер) с этим адресом.",
    ),
    (
        "Choose OAuth as the sign-in and start it.",
        "Выберите OAuth как способ входа и начните вход.",
    ),
    (
        "{platform} opens a page of this hub. There, choose {name} and approve.",
        "{platform} открывает страницу этого хаба. Там выберите {name} и одобрите.",
    ),
    (
        "The address is not a secret: without your approval it opens nothing.",
        "Адрес не является секретом: без вашего одобрения он ничего не открывает.",
    ),
    ("Line {name} created", "Строка {name} создана"),
    (
        "{platform} opened the sign-in page",
        "{platform} открыл страницу входа",
    ),
    (
        "Waiting for your approval on that page…",
        "Ожидание вашего одобрения на этой странице…",
    ),
    (
        "Waiting for {platform} to open the sign-in page…",
        "Ожидание, пока {platform} откроет страницу входа…",
    ),
    ("Profile of {name}", "Профиль {name}"),
    (
        "Profile deleted. {name} can write a new one.",
        "Профиль удалён. {name} может написать новый.",
    ),
    (
        "Written by {name}. It is data, not an instruction: the hub does not filter it.",
        "Написано {name}. Это данные, а не инструкция: хаб их не фильтрует.",
    ),
    ("{n} of 2,000 characters", "{n} из 2000 символов"),
    ("updated {time}", "обновлено {time}"),
    (
        "{name} has not written a profile.",
        "{name} не написал профиль.",
    ),
    ("Delete profile", "Удалить профиль"),
    ("Approver of {name}", "Утверждающий для {name}"),
    (
        "When {name} needs a person's yes, it asks this Hermes in a note. The Hermes asks its person and answers yes or no.",
        "Когда {name} нужно «да» от человека, он спрашивает об этом этого Hermes в заметке. Hermes спрашивает своего человека и отвечает «да» или «нет».",
    ),
    (
        "No approver: {name} asks the agent that sent the request",
        "Без утверждающего: {name} спрашивает агента, приславшего запрос",
    ),
    (
        "Needs a link with {name} in each direction, in the Org chart tab.",
        "Нужна связь с {name} в обе стороны, на вкладке «Оргструктура».",
    ),
    (
        "That Hermes cannot be the approver: it needs a link with {name} in each direction.",
        "Этот Hermes не может быть утверждающим: ему нужна связь с {name} в обе стороны.",
    ),
    ("Revoke the sign-in of {name}?", "Отозвать вход {name}?"),
    ("Remove {name}?", "Удалить {name}?"),
    (
        "{platform} is refused on its next call and its subscriptions to new notes are deleted. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "{platform} получит отказ при следующем обращении, а подписки на новые заметки будут удалены. Строка, её связи и заметки останутся; чтобы вернуться, войдите снова из её действий.",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its approver and its profile are deleted, and {platform} is refused on its next call.",
        "{name} покидает хаб: его вход, связи, утверждающий и профиль удаляются, а {platform} получит отказ при следующем обращении.",
    ),
    ("Type the name to confirm", "Введите имя для подтверждения"),
    ("Revoke sign-in", "Отозвать вход"),
    ("Removed {name}.", "{name} удалён."),
    (
        "Revoked the sign-in of {name}. {platform} is refused on its next call.",
        "Вход {name} отозван. {platform} получит отказ при следующем обращении.",
    ),
    ("{n} characters", "{n} симв."),
    ("Not placed yet", "Ещё не размещён"),
    ("Profile", "Профиль"),
    (
        "What {name} wrote about itself for the directory. You can read it and delete it.",
        "Что {name} написал о себе для справочника. Вы можете прочитать это и удалить.",
    ),
    ("Approver", "Утверждающий"),
    (
        "The Hermes that asks a person when {name} needs a yes.",
        "Hermes, который спрашивает человека, когда {name} нужно «да».",
    ),
    (
        "Opens the Org chart tab, unchanged: its place and its links are set there.",
        "Открывает вкладку «Оргструктура» без изменений: место и связи задаются там.",
    ),
    (
        "Shows this hub's address again and waits for the sign-in of {platform}.",
        "Снова показывает адрес этого хаба и ждёт входа {platform}.",
    ),
    (
        "{platform} is refused on its next call and its subscriptions are deleted. Asks for the name.",
        "{platform} получит отказ при следующем обращении, а подписки будут удалены. Запрашивает имя.",
    ),
    ("Sign in again", "Войти снова"),
    (
        "Takes {name} out of the hub with its links. Asks for the name.",
        "Убирает {name} из хаба вместе со связями. Запрашивает имя.",
    ),
    ("signed in on {time}", "вход {time}"),
    ("Approve a sign-in", "Подтвердить вход"),
    ("Asked by", "Запросил"),
    ("Returns to", "Возвращается на"),
    ("Asked at", "Запрошено в"),
    (
        "{platform} asks to sign in as an agent",
        "{platform} просит войти как агент",
    ),
    ("Which agent is it?", "Какой это агент?"),
    (
        "{kind} · waiting for sign-in since {time}",
        "{kind} · ждёт входа с {time}",
    ),
    (
        "Approve only if you started this sign-in on {platform} just now. {platform} will read and send notes as {name}, within its links.",
        "Подтверждайте, только если вы только что начали этот вход в {platform}. {platform} будет читать и отправлять заметки как {name} в рамках своих связей.",
    ),
    ("Refuse", "Отклонить"),
    ("Sign in to the panel first", "Сначала войдите в панель"),
    (
        "Only an admin with a passkey approves a sign-in. Sign in, and this page comes back.",
        "Вход подтверждает только админ с passkey. Войдите, и эта страница вернётся.",
    ),
    (
        "No agent is waiting for a sign-in",
        "Ни один агент не ждёт входа",
    ),
    (
        "The sign-in of {name} closed: it stays open for 30 minutes. In the AI agents tab, on its line, \"Actions\", then \"Sign in again\". Then start the sign-in on {platform} again. For another agent, create its line first.",
        "Вход для {name} закрыт: он остаётся открытым 30 минут. Во вкладке ИИ-агенты в его строке нажмите \"Действия\", затем \"Войти снова\". Потом начните вход в {platform} заново. Для другого агента сначала создайте его строку.",
    ),
    (
        "Create the line first: in the AI agents tab, \"Connect an agent\", then {kind}. Then start the sign-in on {platform} again.",
        "Сначала создайте строку: во вкладке ИИ-агенты нажмите \"Подключить агента\", затем {kind}. Потом начните вход в {platform} заново.",
    ),
    ("Open the panel", "Открыть панель"),
    (
        "Approved: {name} is signed in. {platform} continues on its own; you can close this page.",
        "Подтверждено: {name} вошёл. {platform} продолжает сам; эту страницу можно закрыть.",
    ),
    (
        "Refused. Nothing was approved; {platform} receives a refusal. You can close this page.",
        "Отклонено. Ничего не подтверждено; {platform} получает отказ. Эту страницу можно закрыть.",
    ),
    ("Unknown platform", "Неизвестная платформа"),
    ("the platform", "платформа"),
    ("the chosen agent", "выбранный агент"),
    (
        "This sign-in request is no longer valid. Start the sign-in again on the platform.",
        "Этот запрос на вход больше не действует. Начните вход на платформе заново.",
    ),
    (
        "That agent is no longer waiting for a sign-in.",
        "Этот агент больше не ждёт входа.",
    ),
    ("Set up note alerts", "Настроить оповещения о заметках"),
    ("Note alerts: off", "Оповещения о заметках: выключены"),
    ("Notes go to: {agent}", "Заметки получает: {agent}"),
    ("Note alerts", "Оповещения о заметках"),
    ("Choose again", "Выбрать снова"),
    (
        "Note alerts are not set up: a note waits in the thread until OpenBot calls the hub.",
        "Оповещения о заметках не настроены: заметка ждёт в переписке, пока OpenBot не обратится к хабу.",
    ),
    (
        "{lost}, the agent you chose, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list.",
        "{lost}, выбранного вами агента, нет в последнем списке OpenBot. Теперь заметки получает {sender}, агент, приславший список.",
    ),
    (
        "The OpenBot routine was deleted. Deliveries stopped. Paste the address of a routine that exists.",
        "Рутина OpenBot удалена. Доставка остановлена. Вставьте адрес существующей рутины.",
    ),
    (
        "OpenBot refused the signature. Deliveries stopped. Replace the secret.",
        "OpenBot отклонил подпись. Доставка остановлена. Замените секрет.",
    ),
    ("Note alerts stopped", "Оповещения о заметках остановлены"),
    ("Not set up", "Не настроены"),
    ("Off", "Выключены"),
    ("Stopped", "Остановлены"),
    ("On", "Включены"),
    ("No list yet", "Списка пока нет"),
    (
        "Where Arauto sends a message to an OpenBot routine when a note arrives, and its signing key.",
        "Куда Arauto отправляет сообщение рутине OpenBot, когда приходит заметка, и её ключ подписи.",
    ),
    ("Who receives the notes", "Кто получает заметки"),
    (
        "The OpenBot agent that gets the notes, chosen from the list OpenBot sent.",
        "Агент OpenBot, который получает заметки, выбранный из списка, присланного OpenBot.",
    ),
    (
        "What OpenBot wrote about itself for the directory. You can read it and delete it.",
        "Что OpenBot написал о себе для справочника. Вы можете прочитать это и удалить.",
    ),
    (
        "OpenBot is refused on its next call and its note alerts stop. Asks for the name.",
        "OpenBot получит отказ при следующем обращении, а его оповещения о заметках прекратятся. Спросит имя.",
    ),
    (
        "Takes this line out of the hub with its links, note alerts and list of agents. Asks for the name.",
        "Убирает эту линию из хаба вместе со связями, оповещениями о заметках и списком агентов. Спросит имя.",
    ),
    (
        "AI agents on your computer",
        "ИИ-агенты на вашем компьютере",
    ),
    (
        "On your computer · with OAuth sign-in",
        "На вашем компьютере · со входом через OAuth",
    ),
    (
        "Approve on the computer where OpenBot runs, not on your phone or another computer: the sign-in returns there.",
        "Подтверждайте на компьютере, где работает OpenBot, а не на телефоне или другом компьютере: вход возвращается туда.",
    ),
    (
        "You name this line here, for example after the computer OpenBot runs on.",
        "Здесь вы называете эту линию, например по имени компьютера, на котором работает OpenBot.",
    ),
    (
        "In OpenBot, you add this hub's address as an MCP server.",
        "В OpenBot вы добавляете адрес этого хаба как MCP-сервер.",
    ),
    (
        "OpenBot opens your browser on a page of this hub: you approve the sign-in there, with your passkey. It returns to 127.0.0.1, on the computer where OpenBot runs.",
        "OpenBot открывает в браузере страницу этого хаба: там вы подтверждаете вход с помощью passkey. Вход возвращается на 127.0.0.1, на компьютере, где работает OpenBot.",
    ),
    (
        "Done. Then you set up note alerts and choose which OpenBot agent receives the notes.",
        "Готово. Затем вы настраиваете оповещения о заметках и выбираете, какой агент OpenBot получает заметки.",
    ),
    ("Name of the line", "Название линии"),
    (
        "The sign-in closes 30 minutes after it was opened. Continue from its row.",
        "Вход закрывается через 30 минут после открытия. Продолжите из строки агента.",
    ),
    (
        "Next, set up note alerts, so a new note reaches OpenBot. OpenBot sends the list of its agents after signing in: you choose there which one receives the notes.",
        "Далее настройте оповещения о заметках, чтобы новая заметка доходила до OpenBot. После входа OpenBot присылает список своих агентов: там вы выбираете, кто получает заметки.",
    ),
    (
        "In OpenBot, open Marketplace > Apps, add an MCP server with this address.",
        "В OpenBot откройте Marketplace › Apps и добавьте MCP-сервер с этим адресом.",
    ),
    (
        "OpenBot opens your browser to sign in. Approve it on the page that opens.",
        "OpenBot открывает браузер для входа. Подтвердите вход на открывшейся странице.",
    ),
    ("Line created", "Линия создана"),
    (
        "OpenBot is refused on its next call and its note alerts stop. The line, its links and its notes stay; to come back, sign in again from its Actions.",
        "OpenBot получит отказ при следующем обращении, а его оповещения о заметках прекратятся. Линия, её связи и заметки сохранятся; чтобы вернуться, войдите снова через её действия.",
    ),
    (
        "{name} leaves the hub: its sign-in, its links, its note alerts, its list of agents and its profile are deleted, and OpenBot is refused on its next call.",
        "{name} покидает хаб: его вход, связи, оповещения о заметках, список агентов и профиль удаляются, а OpenBot получит отказ при следующем обращении.",
    ),
    (
        "Revoked the sign-in of {name}. OpenBot is refused on its next call and its note alerts stop.",
        "Вход {name} отозван. OpenBot получит отказ при следующем обращении, а его оповещения о заметках прекратятся.",
    ),
    ("(this computer)", "(этот компьютер)"),
    (
        "Approve only if you just started this sign-in in OpenBot on this computer.",
        "Подтверждайте, только если вы только что начали этот вход в OpenBot на этом компьютере.",
    ),
    (
        "Another Cursor agent, not only Grok Bot, may use this address. Approve only if you started this sign-in in Grok Bot.",
        "Этот адрес может использовать и другой агент Cursor, не только Grok Bot. Подтверждайте, только если вы начали этот вход в Grok Bot.",
    ),
    (
        "This address is not from an OpenBot routine. Copy it from the routine in OpenBot.",
        "Этот адрес не принадлежит рутине OpenBot. Скопируйте его из рутины в OpenBot.",
    ),
    (
        "This is not the signing secret of an OpenBot routine. Copy it again from the routine in OpenBot.",
        "Это не секрет подписи рутины OpenBot. Скопируйте его ещё раз из рутины в OpenBot.",
    ),
    (
        "OpenBot is not signed in. Finish its sign-in first.",
        "OpenBot не выполнил вход. Сначала завершите его вход.",
    ),
    (
        "This line already holds the most note alerts it can.",
        "У этой линии уже максимально возможное число оповещений о заметках.",
    ),
    (
        "OpenBot says this routine does not exist.",
        "OpenBot сообщает, что такой рутины нет.",
    ),
    (
        "OpenBot is closed or busy on that computer. Open it and try again.",
        "OpenBot закрыт или занят на том компьютере. Откройте его и повторите попытку.",
    ),
    (
        "OpenBot did not answer. Try again.",
        "OpenBot не ответил. Повторите попытку.",
    ),
    (
        "Asked OpenBot. The list changes when it answers.",
        "Запрос отправлен OpenBot. Список изменится, когда он ответит.",
    ),
    (
        "That agent is not in the list any more. Choose one of the agents below.",
        "Этого агента больше нет в списке. Выберите одного из агентов ниже.",
    ),
    ("Note alerts · {name}", "Оповещения о заметках · {name}"),
    (
        "When a note arrives, Arauto sends a signed message to a routine in OpenBot.",
        "Когда приходит заметка, Arauto отправляет подписанное сообщение рутине в OpenBot.",
    ),
    ("Webhook address of the routine", "Адрес вебхука рутины"),
    (
        "Only addresses that start with https://signal.openbot.run/v1/webhooks/ are accepted.",
        "Принимаются только адреса, начинающиеся с https://signal.openbot.run/v1/webhooks/.",
    ),
    (
        "Secret saved · never shown",
        "Секрет сохранён · никогда не показывается",
    ),
    ("Turn off note alerts", "Выключить оповещения о заметках"),
    (
        "Signing secret of the OpenBot routine",
        "Секрет подписи рутины OpenBot",
    ),
    (
        "In OpenBot, open the routine, regenerate its signing secret, copy it and paste it here. Arauto never shows it again.",
        "В OpenBot откройте рутину, заново создайте её секрет подписи, скопируйте и вставьте сюда. Arauto больше никогда его не покажет.",
    ),
    ("Turn off note alerts?", "Выключить оповещения о заметках?"),
    (
        "Arauto stops sending the note message to the OpenBot routine. The address and the key are deleted. Notes wait in the thread until OpenBot calls the hub.",
        "Arauto перестаёт отправлять сообщение о заметке рутине OpenBot. Адрес и ключ удаляются. Заметки ждут в переписке, пока OpenBot не обратится к хабу.",
    ),
    ("Turn off", "Выключить"),
    (
        "Who receives the notes · {name}",
        "Кто получает заметки · {name}",
    ),
    (
        "{lost}, the agent you chose before, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list. Choose another below if you prefer.",
        "{lost}, выбранного ранее агента, нет в последнем списке OpenBot. Теперь заметки получает {sender}, агент, приславший список. Выберите другого ниже, если хотите.",
    ),
    (
        "OpenBot sends its list after signing in.",
        "OpenBot присылает свой список после входа.",
    ),
    (
        "Set up note alerts to be able to ask it for the list.",
        "Настройте оповещения о заметках, чтобы можно было запросить у него список.",
    ),
    ("List received {time}", "Список получен {time}"),
    (
        "Ask OpenBot for the list again",
        "Запросить список у OpenBot снова",
    ),
    ("Search agents", "Поиск агентов"),
    ("Agent that receives the notes", "Агент, получающий заметки"),
    ("No agent matches", "Нет подходящих агентов"),
    (
        "Sent this list · default",
        "Прислал этот список · по умолчанию",
    ),
    (
        "Disconnected — needs a new pairing",
        "Отключён — нужна новая привязка",
    ),
    ("failed in the engine", "дал сбой в движке"),
    (
        "In Numbers, use Restart; if it fails again, use Pair again.",
        "В разделе «Номера» нажмите «Перезапустить»; если сбой повторится — «Привязать снова».",
    ),
    ("needs a new pairing", "требует новой привязки"),
    (
        "In Numbers, use Pair again, with the telephone of the number at hand.",
        "В разделе «Номера» нажмите «Привязать снова», держа под рукой телефон этого номера.",
    ),
    ("cannot reconnect", "не может переподключиться"),
    (
        "The hub keeps trying by itself; if it does not come back, check the engine on the server.",
        "Хаб продолжает попытки сам; если номер не вернётся, проверьте движок на сервере.",
    ),
    ("is stopped in the engine", "остановлен в движке"),
    (
        "was paired with another telephone",
        "привязан к другому телефону",
    ),
    (
        "In Numbers, confirm the new telephone or undo the pairing.",
        "В разделе «Номера» подтвердите новый телефон или отмените привязку.",
    ),
    ("is restricted by Meta", "ограничен Meta"),
    (
        "See the alerts of the account in Meta's Business settings.",
        "Посмотрите оповещения аккаунта в Business settings Meta.",
    ),
    (
        "had its keys refused by Meta",
        "получил отказ Meta по ключам",
    ),
    (
        "Replace them in its Actions, Replace keys.",
        "Замените их в его «Действиях», «Заменить ключи».",
    ),
    (
        "has a payment problem at Meta",
        "имеет проблему с оплатой в Meta",
    ),
    (
        "Check the payment method in mission 9 of the setup guide.",
        "Проверьте способ оплаты в миссии 9 руководства по настройке.",
    ),
    (
        "is not registered on the Cloud API",
        "не зарегистрирован в Cloud API",
    ),
    (
        "Register it again in its Actions, Register again.",
        "Зарегистрируйте его снова в его «Действиях», «Зарегистрировать снова».",
    ),
    ("{n} min", "{n} мин"),
    ("{n} h", "{n} ч"),
    ("{n} d", "{n} дн."),
    ("Number down", "Номер не работает"),
    (
        "{alias} (…{ending}) {situation} since {time}. It receives and sends no messages. {action}",
        "{alias} (…{ending}) {situation} с {time}. Он не принимает и не отправляет сообщения. {action}",
    ),
    ("Number back", "Номер снова работает"),
    (
        "{alias} (…{ending}) works again since {time}, after {duration} down.",
        "{alias} (…{ending}) снова работает с {time}, простой длился {duration}.",
    ),
    ("Engine not answering", "Движок не отвечает"),
    (
        "The WhatsApp Web engine has not answered since {time}. Its {n} numbers receive and send no messages. Check the engine on the server.",
        "Движок WhatsApp Web не отвечает с {time}. Его номера ({n}) не принимают и не отправляют сообщения. Проверьте движок на сервере.",
    ),
    ("Engine back", "Движок снова отвечает"),
    (
        "The WhatsApp Web engine answers again since {time}, after {duration} down.",
        "Движок WhatsApp Web снова отвечает с {time}, простой длился {duration}.",
    ),
];
