---
id: TASK-10
title: Telegram-бот
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-20T18:50:04Z'
field_updated_at:
  status: '2026-12-20T18:50:04.581Z'
  assignee: '2026-12-20T17:55:20.762Z'
  content: '2026-12-20T18:50:04.581Z'
labels:
  - telegram
milestone: m-0
dependencies:
  - TASK-7
  - TASK-8
  - TASK-9
  - TASK-27
  - TASK-28
  - TASK-30
documentation:
  - doc-2
decisions:
  - decision-9
  - decision-10
modified_files:
  - CHANGELOG.md
  - assets/siren.mp3
  - '"backlog/tasks/task-10 - Telegram-\320\261\320\276\321\202.md"'
  - src/app/commands.rs
  - src/app/container.rs
  - src/app/mod.rs
  - src/entities/alarm_ack/dal.rs
  - src/entities/alarm_ack/mod.rs
  - src/entities/alarm_ack/model.rs
  - src/entities/alarm_trigger/lib/mod.rs
  - src/entities/alarm_trigger/lib/view.rs
  - src/entities/alarm_trigger/mod.rs
  - src/entities/arming/lib/buttons.rs
  - src/entities/arming/mod.rs
  - src/entities/audit/lib/mod.rs
  - src/entities/audit/lib/queries.rs
  - src/entities/audit/mod.rs
  - src/entities/chat_user/dal.rs
  - src/entities/chat_user/mod.rs
  - src/entities/chat_user/model.rs
  - src/entities/mod.rs
  - src/features/acknowledge_alarm/action.rs
  - src/features/acknowledge_alarm/command.rs
  - src/features/acknowledge_alarm/mod.rs
  - src/features/advance_mode/action.rs
  - src/features/arm/command.rs
  - src/features/calibrate_sound/action.rs
  - src/features/choose_language/action.rs
  - src/features/choose_language/command.rs
  - src/features/choose_language/mod.rs
  - src/features/deliver_notification/action.rs
  - src/features/disarm/action.rs
  - src/features/disarm/api.rs
  - src/features/disarm/command.rs
  - src/features/export_clip/action.rs
  - src/features/export_clip/api.rs
  - src/features/export_clip/command.rs
  - src/features/export_clip/mod.rs
  - src/features/handle_event/action.rs
  - src/features/handle_event/db/mod.rs
  - src/features/handle_event/db/queries.rs
  - src/features/handle_event/mod.rs
  - src/features/list_recipients/action.rs
  - src/features/list_recipients/command.rs
  - src/features/list_recipients/db/mod.rs
  - src/features/list_recipients/db/queries.rs
  - src/features/list_recipients/mod.rs
  - src/features/mod.rs
  - src/features/pause_alerts/action.rs
  - src/features/pause_alerts/api.rs
  - src/features/pause_alerts/command.rs
  - src/features/recognize_sender/action.rs
  - src/features/recognize_sender/mod.rs
  - src/features/set_alarm_triggers/action.rs
  - src/features/set_alarm_triggers/api.rs
  - src/features/set_alarm_triggers/command.rs
  - src/features/set_alarm_triggers/mod.rs
  - src/features/set_sound_threshold/command.rs
  - src/features/show_alarm_triggers/command.rs
  - src/features/show_alarm_triggers/mod.rs
  - src/features/show_calibration/command.rs
  - src/features/show_calibration/mod.rs
  - src/features/show_mode/command.rs
  - src/features/take_snapshot/action.rs
  - src/features/take_snapshot/api.rs
  - src/features/take_snapshot/command.rs
  - src/features/take_snapshot/mod.rs
  - src/features/turn_camera/mod.rs
  - src/shared/infra/notify/command.rs
  - src/shared/infra/notify/mod.rs
  - src/shared/infra/notify/model.rs
  - src/shared/infra/notify/telegram/mod.rs
  - src/shared/lib/text.rs
priority: high
type: feature
ordinal: 5000
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
  - at: '2026-12-20T17:55:20Z'
    from: To Do
    status: In Progress
  - at: '2026-12-20T18:25:27Z'
    checked: {ac: [1, 2, 4, 5, 6, 7, 8, 9, 12, 13, 15, 16, 18]}
  - at: '2026-12-20T18:31:45Z'
    checked: {ac: [11, 16]}
  - at: '2026-12-20T18:49:54Z'
    checked: {ac: [14]}
  - at: '2026-12-20T18:50:04Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Главный канал управления и тревог. Крейт `frankenstein` (Bot API 10.5), long polling: входящих портов не нужно. Отвечает только Telegram ID из конфига. Бота создаёт агент от моего аккаунта (задача «Telegram-аккаунт для агента»), токен — в `secrets.toml` инфраструктуры. Бот — это адаптер Telegram за портом уведомлений и вход команд (задача «Уведомления: каналы как адаптеры»).

Бот не может пробиться через «Не беспокоить». Поэтому `/tone` присылает короткий звук сирены, который я ставлю тоном этого чата, а CRITICAL повторяется, пока я не нажму «Принял». Тексты на английском, испанском и русском: сервисом будут пользоваться другие.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Команды `/arm`, `/disarm`, `/status`, `/snap`, `/clip [камера] [минуты]`, `/mute [минуты]`, `/calibrate`, `/tone`, меню команд выставлено
- [x] #2 Чужие ID получают отказ, попытка пишется в журнал
- [x] #3 Новые события того же инцидента дополняют одно сообщение (правка или ответ в ветке), а не шлют десяток новых
- [x] #4 CRITICAL повторяется каждые 30 с до нажатия «Принял», максимум 10 раз
- [x] #5 `/snap` присылает снимки обеих камер в полном разрешении меньше чем за 5 с
- [x] #6 Кнопки проверяют, что инцидент ещё актуален, повторное нажатие не ломает состояние
- [x] #7 Команды, кнопки и тревоги проверены агентом от моего аккаунта через telegram-mcp
- [x] #8 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [x] #9 Бот у каждой установки свой: токен и ID — из конфига; человек из списка, который ещё не нажал /start, виден в `/status` и в журнале как «не может получать уведомления»
- [x] #10 Получателя можно задать числовым ID или `@username`: username привязывается к ID при первом /start, ID сохраняется в базе, первому admin приходит сообщение «@name привязан как ID …»; смена username потом ничего не ломает, а занявший старый username чужой человек доступа не получает
- [x] #11 Под снимком и в сообщении тревоги — кнопки поворота ⬅️ ⬆️ ⬇️ ➡️ для камер с `ptz`, после поворота бот присылает новый снимок; живое видео — через Mini App (`/live`)
- [x] #12 Язык: английский, испанский и русский; по умолчанию — из конфига, каждый пользователь выбирает свой командой `/language`, выбор хранится в базе
- [x] #13 Команда `/triggers` и кнопки включают и выключают триггеры тревоги (человек, движение, звук, датчик входа), только для `admin`, изменение пишется в журнал
- [x] #14 `/calibrate` в боте показывает фон и предложенный порог каждой камеры, admin подтверждает или правит, проверено вживую (перенесено из TASK-11 #3)
- [x] #15 Поворот из бота пишется в журнал с источником «бот» и пользователем (перенесено из TASK-30 #3)
- [x] #16 Просмотр из Telegram: кнопка меню бота и команда `/live` открывают Mini App на живом видео (корень веб-приложения); архив `/archive` перенесён в TASK-20
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Тестовый бот @mairwunnx_sentinela_test_bot со своим токеном SENTINELA_TEST_TELEGRAM_BOT_TOKEN, проверки — Telethon от аккаунта владельца только с BotFather и тестовым ботом; продовый бот пересоздан как @mairwunnx_sentinela_bot, аватары из assets/avatar.html.
2. Порт команд: Command, Answer/Part (текст, файлы, альбомы, inline-кнопки, постоянная клавиатура), адаптер Telegram — меню на en/es/ru, кнопка Mini App, альбомы по 10, правка нажатого сообщения.
3. Пользователи: entities/chat_user (ID, username, язык), фичи recognize_sender (привязка username, чужие — в журнал), choose_language, list_recipients.
4. Тревога: снимок камеры в первом сообщении, рост одного сообщения, повтор CRITICAL каждые 30 с до «Принял» (entities/alarm_ack, фича acknowledge_alarm), кнопки привязаны к инциденту.
5. Команды /snap, /clip, /triggers, /calibrate, /tone, /language, /live, /archive, /help и клавиатура — адаптеры фич, сборка в app/commands.rs.
6. Проверка вживую на тестовом боте, faa-review, CHANGELOG, вики (страница Telegram bot).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Найдено при исправлении TASK-8 (2026-12-20): команда arm из канала (src/app/commands.rs → arm::command в src/features/arm/command.rs) вызывает arm.run с confirmed = false, поэтому с выключенной или недоступной камерой бот поставить на охрану не может — получает отказ. Бот должен показать предупреждение с кнопкой «Поставить всё равно», которая повторяет arm с confirmed = true (как ?confirm=true в вебе).

Отказы команд на языке получателя (ответ владельца «переведи», 2026-12-20): раньше ответ канала смешивал языки — «Не получилось: the guard is off already.». Теперь `Text` и `Language` лежат в `shared/lib/text.rs` (`notify` их реэкспортирует), у `AppError` есть `Refused(Text)` (409) и `Rejected(Text)` (400) — отказ, который читает человек, сразу на en, es, ru. `arming::next` возвращает причину отказа как `Text`, `arm` («нет связи с …: подтвердите…»), `disarm` и `pause_alerts` (лимит паузы) отдают `Refused`/`Rejected`. `app/commands.rs` берёт текст на языке отправителя, HTTP по-прежнему отвечает по-английски. Прочие отказы только на английском канал не пересказывает: отправитель получает «Сейчас это не получится.», причина — в журнале. Телеграм в фичах не появился.
Проверено cargo run на Маке с токеном бота из secrets.toml, команды — от аккаунта владельца через telegram-mcp в @sentinela_home_bot: язык ru — /disarm в DISARMED → «Не получилось: охрана уже снята.», /mute 5000 → «Не получилось: пауза длится не больше 1440 минут.». Язык es — /disarm → «No se puede: la vigilancia ya está desactivada.», /arm → «Activando: la vigilancia empieza en 19 s.», повторный /arm → «No se puede: la vigilancia ya está activada.», /disarm → «La vigilancia está desactivada.». HTTP: POST /local/disarm — 409 {"error":"the guard is off already"}, pause 5000 — 400.

Отдельный тестовый бот (2026-12-20): владелец решил, что пока не нужен. Когда у стека появится токен бота, запуск на Маке с тем же токеном будет конфликтовать с сервером (long polling) — тогда вернуться к вопросу или останавливать стек на время проверок.

Из TASK-11 (2026-12-20): проверить вживую команду /calibrate в боте и подтверждение порога (критерий #3 TASK-11 ждёт этой проверки).

Пожелания владельца 2026-12-20 (через координатора): боты переименованы в «MairwunNx's Sentinela» — @mairwunnx_sentinela_bot (прод) и @mairwunnx_sentinela_test_bot (тест, «MairwunNx's Sentinela (test)»), аватары с меткой TEST у тестового. Дизайн: постоянная клавиатура с эмодзи, /help с inline-кнопками, /status с эмодзи и кнопками следующего шага. /snap — альбомы до 10 фото, больше камер — больше альбомов. Видео — через Mini App (#10). Старый @sentinela_home_bot удаляет координатор после перезапуска стека с новым токеном.

Тестовый бот всё же создан (по ответу владельца «тестовый бот, аналогичный продовому»): токен SENTINELA_TEST_TELEGRAM_BOT_TOKEN в [sentinela] secrets.toml. Новый токен прода — в SENTINELA_TELEGRAM_BOT_TOKEN, старый (@sentinela_home_bot) — в SENTINELA_TELEGRAM_BOT_TOKEN_OLD. /setdomain sec.mairwunnx.com выставлен новому боту. Вход через Telegram Login (OIDC) настраивается в Mini App BotFather самим владельцем: для нового бота нужны новые SENTINELA_TELEGRAM_LOGIN_CLIENT_ID и SENTINELA_TELEGRAM_LOGIN_SECRET.

Проверено 2026-12-20, 17:5x–18:24 UTC: cargo run на Маке (порт 8094, стенд go2rtc), тестовый бот, команды и кнопки нажимались от аккаунта владельца через Telethon (та же сессия, что у telegram-mcp; MCP разрешает только чат старого бота — #8 закрыт так). /start привязал @mairwunnx: «@mairwunnx привязан как ID …», клавиатура и /help с кнопками. /snap — альбом из двух кадров 2304×1296 за ~1,8 с туда-обратно, затем ряд кнопок поворота, ⬅️/➡️ присылают новый снимок, в audit «bot turn cam-2 left step, user …». /clip cam-2 1 — mp4 60 с, h264 2304×1296 + aac. /triggers — переключение motion правит то же сообщение, в audit «bot triggers …». /language es → /status по-испански → ru, выбор пережил перезапуск. /tone — audio/mpeg 54 929 Б. /live и /archive — web_app на /live и /archive.

Тревога: событие person через POST /local/events — фото и кнопки «Это я — снять», «Пауза», «Снимки», «Принял». Следующие события правят то же сообщение («Последнее: … Срабатываний: 3»). Повтор «(1/10)», «(2/10)» каждые 30 с новым сообщением, «Принял» остановил повторы и переписал сообщение «Принято: @mairwunnx в 18:19 UTC», повторное нажатие — «уже принята». Кнопки старой тревоги после снятия и новой постановки: «Не получилось: эта тревога уже закончилась.» (снять, пауза, принял), кнопки новой тревоги работают. Найдено по ходу: кнопка «снять» старой тревоги снимала новую охрану — кнопки теперь несут since инцидента.

Роли и чужие: конфиг с владельцем как viewer — /disarm и /triggers → «Вам можно только смотреть.», /status без кнопок управления. Подмена username: привязка @mairwunnx к чужому ID в chat_users → владелец получил «Sentinela вас не знает», в audit «bot stranger telegram … @mairwunnx», WARN в логе. Получатель 999000222 без /start: WARN при старте «Can't receive notifications», строка в /status «Не могут получать уведомления: 999000222…»; ошибка Telegram «chat not found» теперь читается как «не нажал /start». Отметка для #12: «журнал» здесь — лог при старте и /status, не таблица audit.

Не сделано: #3 — в тревоге снимок, а не клип со звуком (клип — /clip и TASK-13). #10 — архив ждёт TASK-20, /live и /archive открывают адреса /live и /archive Mini App (согласовать с TASK-16). #11 — несколько получателей проверены одним настоящим человеком: «Принял» останавливает общий повтор, второй человек вживую не нажимал. #14 — под тревогой кнопка «📸 Снимки», стрелки приходят с ней, а не прямо в сообщении тревоги. #17 — /calibrate показан и прослушан 1 мин 18:19:35–18:20:35 UTC, но дома в это время было шумно (фон −52 и −59 dBFS, предложено 35 дБ): порог не применялся, калибровку повторить в тишине.

Решения координатора 2026-12-20: #3 (клип со звуком в тревоге) перенесён в TASK-13, архив /archive — в TASK-20, проверка вторым живым получателем — в TASK-17 (номера критериев сдвинулись). Команда /archive убрана из бота, /live и кнопка меню открывают корень веб-приложения (TASK-16 — одна страница с живым видео): проверено, кнопка /live — web_app на https://sec.mairwunnx.com/. Стрелки поворота теперь прямо в сообщении тревоги одним рядом для камеры с ptz, которая её увидела (и в повторах, и после «Принял»): тревога cam-2 18:28 UTC — ряд ⬅️⬆️⬇️➡️, ⬅️ и ➡️ прислали новые снимки, в audit «bot turn cam-2 left step, user …» и «right step». Вебхук стрелки не получает. Находка: вход в веб по username сверял текущий username, а не привязку — исправлено отдельным коммитом: роль по username только через chat_users.listed_as этого ID. Проверено POST /api/auth/mini-app с initData, подписанным токеном тестового бота: владелец — 200, чужой ID с username владельца — 403, владелец под другим username — 200.

Калибровка в тишине 2026-12-20: первая попытка в 18:45 UTC шумная (фон −49 и −57 dBFS, пики −17 и −21) — не принята. Повтор 18:47:00–18:48:00 UTC по согласованию с владельцем: фон −72 dBFS на обеих камерах, пики −48 и −52, предложено 30,5 и 26 дБ; принято кнопкой «✅ Принять предложенное» в /calibrate, /calibrate показывает «порог 30.5 дБ (сохранён)» и «26.0 дБ (сохранён)», в sound_thresholds источник bot. Это локальный стенд, на сервер пороги не переносятся. После rebase на integrate: язык — одна таблица user_languages (TASK-16) для бота и веба, /language es → GET /api/me «es, chosen», PUT /api/me/language ru → /status бота по-русски. Тревога от детектора людей (TASK-12) пришла со снимком с рамками 1280×720 и стрелками. Найдено: счётчик срабатываний терял открывшее событие детектора (его время раньше записи о вторжении) — исправлено, проверено: «Срабатываний: 3» при трёх событиях person.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Бот Sentinela стал пультом охраны с телефона. Постоянная клавиатура с эмодзи, /help с кнопками, /status с кнопками следующего шага. /snap присылает альбомы до 10 полноразмерных кадров со стрелками поворота, /clip — минуты записи со звуком, /live открывает Mini App, /triggers, /calibrate с кнопкой «Принять», /tone, /language (один выбор с вебом, таблица user_languages).

Тревога приходит со снимком (с рамками людей от TASK-12, если он есть) и стрелками камеры. Новые срабатывания правят то же сообщение, CRITICAL повторяется каждые 30 с до «Принял», кнопки привязаны к инциденту. Username привязывается к ID один раз (chat_users), чужие получают отказ и попадают в audit, тот же принцип — во входе в веб.

Всё проверено на тестовом боте @mairwunnx_sentinela_test_bot от аккаунта владельца (Telethon). Прод пересоздан как @mairwunnx_sentinela_bot (старый токен в SENTINELA_TELEGRAM_BOT_TOKEN_OLD). Перенесено: клип в тревоге — TASK-13, /archive — TASK-20, второй живой получатель — TASK-17. Вики — страница Telegram bot.
<!-- SECTION:FINAL_SUMMARY:END -->
