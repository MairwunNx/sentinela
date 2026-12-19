---
id: TASK-27
title: 'Уведомления: каналы как адаптеры'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:54:05Z'
updated_date: '2026-12-19T23:41:55Z'
field_updated_at:
  status: '2026-12-19T23:41:55.756Z'
  assignee: '2026-12-19T23:29:44.253Z'
  content: '2026-12-19T23:41:55.756Z'
labels:
  - core
  - notify
milestone: m-0
dependencies:
  - TASK-7
  - TASK-32
references:
  - >-
    https://github.com/MairwunNx/Feature-Action-Architecture/blob/master/examples/rust-axum
documentation:
  - doc-2
decisions:
  - decision-9
  - decision-2
modified_files:
  - Cargo.toml
  - Cargo.lock
  - CHANGELOG.md
  - sentinela.example.toml
  - sentinela.schema.json
  - src/app/commands.rs
  - src/app/container.rs
  - src/app/mod.rs
  - src/entities/arming/lib/buttons.rs
  - src/entities/arming/lib/mod.rs
  - src/entities/arming/mod.rs
  - src/entities/audit/model.rs
  - src/entities/delivery/mod.rs
  - src/entities/delivery/model.rs
  - src/entities/delivery/dal.rs
  - src/entities/mod.rs
  - src/features/advance_mode/action.rs
  - src/features/handle_event/action.rs
  - src/features/arm/command.rs
  - src/features/disarm/command.rs
  - src/features/pause_alerts/command.rs
  - src/features/show_mode/command.rs
  - src/features/deliver_notification/action.rs
  - src/features/deliver_notification/worker.rs
  - src/features/deliver_notification/db/mod.rs
  - src/features/keep_signing_key/action.rs
  - src/features/mod.rs
  - src/shared/infra/config/mod.rs
  - src/shared/infra/config/model.rs
  - src/shared/infra/notify/mod.rs
  - src/shared/infra/notify/model.rs
  - src/shared/infra/notify/command.rs
  - src/shared/infra/notify/outbox.rs
  - src/shared/infra/notify/telegram/mod.rs
  - src/shared/infra/notify/webhook/mod.rs
  - src/shared/lib/sign.rs
  - src/shared/infra/notify.rs
  - src/features/deliver_notification/mod.rs
  - src/features/keep_signing_key/mod.rs
  - src/features/arm/mod.rs
  - src/features/disarm/mod.rs
  - src/features/pause_alerts/mod.rs
  - src/features/show_mode/mod.rs
  - src/shared/lib/mod.rs
priority: high
type: feature
ordinal: 3300
workflow_history:
  - at: '2026-12-19T19:54:05Z'
    status: To Do
  - at: '2026-12-19T23:29:44Z'
    from: To Do
    status: In Progress
  - at: '2026-12-19T23:41:55Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Telegram — первый канал, но не единственный (decision-9). Позже добавятся ntfy, Pushover, вебхук, Discord, Matrix, Slack, почта. Фичи не знают про конкретный мессенджер, а новый канал не требует правок фич.

Раскладка по FAA:
- `shared/infra/notify/` — порт: трейт `Notifier` (отправить, дополнить, закрыть отправленное) и `Capabilities` канала: фото, видео и предел размера, кнопки, правка сообщений, критический приоритет с повтором до подтверждения, двусторонность.
- Модель `Notification`: важность (`info`, `warning`, `critical`), заголовок и текст на языке получателя, медиа (снимки, клипы), действия (`disarm`, `mute`, `snapshots`, `ack`) с подписанными токенами, ключ инцидента для группировки.
- Адаптеры в `shared/infra/notify/<канал>/`. Канал без кнопок получает ссылку на веб, канал без видео — снимок и ссылку на клип.
- Сущность `delivery`: какое уведомление ушло в какой канал и с каким id сообщения, чтобы дополнять и закрывать его.
- Входящие команды и нажатия любого двустороннего канала становятся общим `Command` и вызывают те же действия фич (`arm`, `disarm`, `mute`, `snap`), что и HTTP-обработчики веба.
- Маршрутизация в конфиге: какая важность в какие каналы и каким получателям, у каждого получателя свой язык.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Порт `Notifier`, `Capabilities` и модель `Notification` описаны, фичи зависят только от порта
- [x] #2 Код Telegram живёт только в адаптере и во входе бота, больше нигде
- [x] #3 Второй канал — вебхук с POST JSON — добавлен как адаптер и строка в конфиге, без правок фич: это доказывает расширяемость
- [x] #4 Маршрутизация по важности и получателям задаётся в конфиге
- [x] #5 Кнопка в канале и кнопка в вебе вызывают одно и то же действие фичи
- [x] #6 Неудачная доставка повторяется с нарастающей паузой и не задерживает другие каналы
- [x] #7 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [x] #8 Уведомление приходит каждому получателю на его языке (английский, испанский, русский), язык по умолчанию — из конфига
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Порт в shared/infra/notify/: модель Notification (важность, заголовок и текст на en/es/ru, медиа, действия с подписанными токенами, ключ инцидента), трейт Notifier (отправить, дополнить, закрыть) с Capabilities, очередь Outbox, которую получают фичи, и общий Command для входящих команд и нажатий.
2. Адаптеры: shared/infra/notify/telegram/ на frankenstein (отправка, правка, закрытие, long polling команд и нажатий) и shared/infra/notify/webhook/ (POST JSON). Канал без кнопок получает ссылки на веб.
3. Сущность delivery: таблица deliveries, DAL и миграция для SQLite, PostgreSQL и MySQL.
4. Фича deliver_notification: действие маршрутизирует уведомление по важности и получателям из конфига, шлёт каждому на его языке, пишет delivery, повторяет неудачу с нарастающей паузой в своей задаче, не задерживая другие каналы. Воркер читает Outbox.
5. Конфиг: [notify] language, web_url, signing_key, [[notify.webhooks]]; у telegram.users — language и min_severity. Пример sentinela.example.toml и схема.
6. Command → действие фичи: тонкие обработчики command.rs в arm, disarm, pause_alerts, show_mode, app/commands.rs маршрутизирует Command так же, как routes.rs маршрутизирует HTTP.
7. handle_event и advance_mode шлют уведомления с важностью и текстами на трёх языках через Outbox.
8. Живая проверка: cargo run с токеном бота из secrets.toml, сообщение и кнопка в Telegram через MCP, локальный приёмник вебхука с отказами, curl /local/arm.
9. faa-review, fmt, clippy, CHANGELOG, вики (Configuration, новая страница Notifications), коммиты.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Сделано (2026-12-20):
- Порт в src/shared/infra/notify/: модель Notification (важность info/warning/critical, заголовок и текст сразу на en/es/ru, медиа, действия с подписанными токенами, ключ инцидента, признак закрытия), трейт Notifier (send, update, close) с Capabilities, очередь Outbox — фичи (handle_event, advance_mode) кладут уведомление в неё и не знают каналов. Общий Command и Inbound для входящих команд и нажатий.
- Адаптеры: telegram/ (frankenstein 0.54.0, client-reqwest: отправка текста, фото, видео, правка текста или подписи, закрытие без кнопок, long polling команд и нажатий) и webhook/ (reqwest 0.13.5, POST JSON, Bearer, ссылки на веб вместо кнопок, 5xx/408/429 — повтор, другие 4xx — нет).
- Сущность delivery (таблица deliveries, миграция 2026-12-20-deliveries) и фича deliver_notification: маршруты из конфига, своя задача на каждый канал и получателя, паузы 1, 2, 4, 8, 16 с (6 попыток, Retry-After канала до 60 с), запись в журнал доставок. Тот же инцидент с той же или меньшей важностью правит первое сообщение, более важный — новое сообщение (правка в Telegram не звонит, а тревога должна).
- Подпись кнопок: shared/lib/sign.rs (HMAC-SHA256, 96 бит, срок сутки, токен до 45 байт — влезает в callback_data 64 байта). Ключ создаёт фича keep_signing_key и хранит в service_state, поэтому новый секрет не нужен, а кнопки переживают рестарт.
- Command → действие: тонкие command.rs в arm, disarm, pause_alerts, show_mode, app/commands.rs маршрутизирует их, как routes.rs — HTTP, и проверяет отправителя (admin — всё, viewer — только /status).
- Конфиг: [notify] language, web_url, [[notify.webhooks]] (name, url, token, language, min_severity), у telegram.users — language и min_severity. sentinela.example.toml и sentinela.schema.json обновлены.

Живая проверка (cargo run, токен @sentinela_home_bot из secrets.toml через окружение, получатель — владелец, ru, два локальных приёмника вебхука: es с отказом 503 на первые два запроса и en с min_severity warning):
- arm → через 3 с «ℹ️ Охрана включена» в Telegram пришла в 23:38:13.76 с первой попытки, вебхук es получил 503, 503, затем 200 в 13.68 → 14.68 → 16.69: паузы 1 и 2 с, Telegram не ждал. Вебхук en уведомление info не получил (min_severity warning).
- POST /local/events person в зоне entry → warning во все три канала на трёх языках («Кто-то вошёл», «Alguien ha entrado», «Someone came in»), в вебхуках — ссылки на действия с подписанными токенами.
- Через 15 с тревога: в первом прогоне Telegram отредактировал сообщение 796164 (status updated в deliveries), после правки правила — новое сообщение 796176 (sent).
- Нажатие «✅ Это я — снять с охраны» через telegram-mcp → ответ «Охрана снята.», в audit строка bot disarm ALARM→DISARMED. Повторное нажатие → «Не получилось: the guard is off already.», состояние не сломалось. curl POST /local/arm и /local/disarm вызвали те же действия Arm и Disarm (actor local).
- /status, /mute 5, /status, /mute 0 через telegram-mcp — ответы на русском, в audit bot pause «15 min» и resume.
- После перезапуска нажатие «🔇 Пауза на 15 мин» под сообщением из прошлого запуска сработало: ключ подписи взят из базы.

Не сделано здесь: повтор CRITICAL до «Принял», /snap, отказ чужим с записью в журнал, правка сообщений с подписью «кто принял» — TASK-10. Закрытие сообщения (close) реализовано в адаптерах и действии, но его пока никто не вызывает: закрытие инцидента — TASK-13. Медиа (MediaKind) ждёт снимков TASK-8 и клипов TASK-9. Ответ на конфликт смешивает языки («Не получилось: the guard is off already.»): тексты ошибок действий английские. Кнопка в вебе появится в TASK-15 и пойдёт в те же действия через HTTP-обработчики.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Уведомления стали портом с адаптерами. Фичи кладут канально-нейтральное Notification (важность, тексты на en/es/ru, кнопки с подписанными токенами, ключ инцидента) в Outbox, фича deliver_notification разводит его по маршрутам из конфига (у каждого получателя язык и min_severity), шлёт каждый канал в своей задаче с повтором 1–16 с и пишет журнал deliveries. Адаптеры — Telegram на frankenstein (отправка, правка, закрытие, long polling команд и нажатий) и вебхук POST JSON (одна строка [[notify.webhooks]]). Команды и кнопки любого двустороннего канала идут через общий Command в те же действия Arm, Disarm, PauseAlerts, ShowMode, что и HTTP. Ключ подписи кнопок живёт в базе.

Проверено вживую: бот доставил уведомления владельцу на русском, вебхуки — на испанском и английском (info до вебхука с min_severity warning не дошло), вебхук с двумя 503 получил уведомление с третьей попытки через 1 и 2 с, а Telegram — сразу. Нажатие «Это я — снять с охраны» через telegram-mcp сняло тревогу (audit: bot disarm), повторное нажатие ничего не сломало, кнопка из прошлого запуска сработала после рестарта. fmt, clippy -D warnings, faa-review (одно замечание — правило прав в shared — исправлено).

Дальше: повтор CRITICAL до «Принял», /snap, отказ чужим в журнал — TASK-10; закрытие сообщений по инциденту — TASK-13; медиа — TASK-8 и TASK-9; кнопка веба — TASK-15. Тексты ошибок действий пока английские и попадают в русский ответ.
<!-- SECTION:FINAL_SUMMARY:END -->
