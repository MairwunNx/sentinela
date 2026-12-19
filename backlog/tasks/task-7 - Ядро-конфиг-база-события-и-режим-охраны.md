---
id: TASK-7
title: 'Ядро: конфиг, база, события и режим охраны'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-19T23:25:55Z'
field_updated_at:
  status: '2026-12-19T23:25:55.349Z'
  assignee: '2026-12-19T22:42:18.095Z'
  content: '2026-12-19T23:25:55.349Z'
labels:
  - core
milestone: m-0
dependencies:
  - TASK-1
  - TASK-29
references:
  - >-
    https://github.com/MairwunNx/Feature-Action-Architecture/blob/master/examples/rust-axum
documentation:
  - doc-2
decisions:
  - decision-2
  - decision-6
  - decision-12
  - decision-15
  - decision-18
modified_files:
  - Cargo.toml
  - Cargo.lock
  - Dockerfile
  - CHANGELOG.md
  - CLAUDE.md
  - sentinela.example.toml
  - sentinela.schema.json
  - src/app/mod.rs
  - src/app/container.rs
  - src/app/routes.rs
  - src/entities/mod.rs
  - src/entities/arming/mod.rs
  - src/entities/arming/model.rs
  - src/entities/arming/dal.rs
  - src/entities/arming/lib/mod.rs
  - src/entities/arming/lib/machine.rs
  - src/entities/audit/mod.rs
  - src/entities/audit/model.rs
  - src/entities/audit/dal.rs
  - src/entities/event/mod.rs
  - src/entities/event/model.rs
  - src/entities/event/dal.rs
  - src/entities/incident/mod.rs
  - src/entities/segment/mod.rs
  - src/entities/session/mod.rs
  - src/entities/service_state/mod.rs
  - src/features/mod.rs
  - src/features/advance_mode/action.rs
  - src/features/advance_mode/job.rs
  - src/features/advance_mode/mod.rs
  - src/features/arm/action.rs
  - src/features/arm/api.rs
  - src/features/arm/mod.rs
  - src/features/disarm/action.rs
  - src/features/disarm/api.rs
  - src/features/disarm/mod.rs
  - src/features/handle_event/action.rs
  - src/features/handle_event/consumer.rs
  - src/features/handle_event/mod.rs
  - src/features/pause_alerts/action.rs
  - src/features/pause_alerts/api.rs
  - src/features/pause_alerts/mod.rs
  - src/features/report_event/action.rs
  - src/features/report_event/api.rs
  - src/features/report_event/mod.rs
  - src/features/resume_guard/action.rs
  - src/features/resume_guard/mod.rs
  - src/features/serve_metrics/action.rs
  - src/features/serve_metrics/api.rs
  - src/features/serve_metrics/mod.rs
  - src/features/show_mode/action.rs
  - src/features/show_mode/api.rs
  - src/features/show_mode/mod.rs
  - src/features/stop_service/action.rs
  - src/features/stop_service/mod.rs
  - src/shared/api/mod.rs
  - src/shared/api/local_only.rs
  - src/shared/infra/mod.rs
  - src/shared/infra/config/model.rs
  - src/shared/infra/db.rs
  - src/shared/infra/events.rs
  - src/shared/infra/metrics.rs
  - src/shared/infra/notify.rs
  - src/shared/infra/streams.rs
  - src/shared/infra/sources/mod.rs
  - src/shared/infra/sources/local.rs
  - src/shared/lib/mod.rs
  - src/shared/lib/errors.rs
  - src/shared/lib/time.rs
  - scripts/db-smoke.sh
  - src/entities/alarm_trigger/mod.rs
  - src/entities/alarm_trigger/model.rs
  - src/entities/alarm_trigger/dal.rs
  - src/entities/alarm_trigger/lib/mod.rs
  - src/entities/alarm_trigger/lib/effective.rs
  - src/features/set_alarm_triggers/action.rs
  - src/features/set_alarm_triggers/api.rs
  - src/features/set_alarm_triggers/mod.rs
  - src/features/show_alarm_triggers/action.rs
  - src/features/show_alarm_triggers/api.rs
  - src/features/show_alarm_triggers/mod.rs
  - src/shared/infra/config/mod.rs
priority: high
type: feature
ordinal: 2300
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
  - at: '2026-12-19T22:42:18Z'
    from: To Do
    status: In Progress
  - at: '2026-12-19T22:49:56Z'
    checked: {ac: [1, 2, 4, 5, 6, 8, 10]}
  - at: '2026-12-19T23:17:10Z'
    checked: {ac: [11]}
  - at: '2026-12-19T23:25:55Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Основа сервиса, на которую опираются запись, детекция, бот и веб. Всё про конкретный дом — в `sentinela.toml` (камеры, зоны, задержки, бюджеты, уведомления), секреты — в переменных окружения.

Режимы: `DISARMED` (потоки не тянутся, ничего не пишется, события только в журнал), `ARMING` (задержка на выход, 60 с), `ARMED`, `ENTRY_DELAY` (30–45 с, только в зонах входа, например прихожая), `ALARM`. Плюс пауза уведомлений на N минут. Режим переживает перезапуск контейнера и сервера.

События идут через трейт `Source` в общую шину: `Event { source, camera, zone, kind, confidence, at }`. Виды: `Motion`, `Person`, `Sound`, `Offline`, `Online`, `Contact`. `Contact` пока никто не шлёт: он для будущих датчиков входа через MQTT или вебхук, которые не должны требовать правок ядра.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 SQLite (rusqlite, WAL) с миграциями: режим, журнал действий, события, инциденты, сегменты, сессии
- [x] #2 Стейт-машина с задержками и паузой, переходы пишутся в журнал с источником (бот, веб, система)
- [x] #3 `GET /metrics` в формате Prometheus: режим, переходы, события по видам
- [x] #4 Новый источник событий добавляется реализацией `Source` без правок стейт-машины
- [x] #5 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [x] #6 Миграции базы только вперёд и совместимы с прошлой версией (сначала расширить, потом сузить), чтобы откат на прошлый тег работал
- [x] #7 Публичный `/health` не раскрывает режим охраны
- [x] #8 Триггеры тревоги в ARMED настраиваются: по умолчанию из конфига `alarm.triggers` (`person`, `contact`), во время работы набор меняется действием фичи и сохраняется в базе; движение и звук включаются так же
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. shared/infra/db: SQLite (rusqlite, bundled) в storage.data_dir/sentinela.db, WAL, busy_timeout; миграции только вперёд: таблица migrations с id, каждая сущность отдаёт свои миграции, app применяет их по порядку; незнакомые id от новой версии не мешают (откат на прошлый тег).
2. Сущности: arming (режим, срок задержки, пауза — одна строка; lib/machine — переходы как чистая функция), audit (журнал действий с источником), event, service_state (версия, отметка чистой остановки), incident, segment, session — пока схема.
3. Порты в shared/infra: events (Event, EventKind, трейт Source, шина mpsc), metrics (счётчики и текст Prometheus), streams (StreamControl — заглушка до TASK-8), notify (Notifier — журнал до TASK-10/27).
4. Фичи: arm, disarm, pause_alerts, show_mode (входы — локальные маршруты /local/*, только с loopback, до бота и веба), advance_mode (тикер раз в секунду: ARMING → ARMED, ENTRY_DELAY → ALARM), handle_event (потребитель шины: запись события, метрики, переход), resume_guard (старт: режим из базы, потоки при охране, сообщение о смене версии), serve_metrics (/metrics на отдельном порту metrics.port, его не публикует прокси).
5. Источник для проверки: local — события через POST /local/events, реализация Source без правок машины.
6. app: порядок запуска и SIGTERM: приём запросов прекращается, шина и тикер останавливаются, отметка чистой остановки, выход за 10 с.
7. Проверка: fmt, clippy, cargo run, curl всех маршрутов, переходы с задержками, пауза, перезапуск в ARMED, kill -TERM с замером времени, база с миграцией «из будущего», /health без режима; faa-review.
8. Вики (Configuration — новые ключи, страница про режимы), CHANGELOG, решение о /metrics и /local.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-19: разбор sentinela.toml (строгая проверка, пример) переехал в TASK-29 вместе с подстановками и переопределением из окружения; ядро берёт конфиг оттуда.

Сделано: SQLite (rusqlite 0.44.0, bundled) в storage.data_dir/sentinela.db, WAL, synchronous=NORMAL, busy_timeout 5 с. Миграции: таблица migrations, у каждой сущности свои MIGRATIONS с id по дате, app применяет их по порядку; id, которых сборка не знает, — предупреждение «A newer version ran on this database», старт продолжается. Таблицы: arming (одна строка режима), audit, events, incidents, segments, sessions, service_state.
Машина состояний — чистая функция entities/arming/lib/machine.rs. Вторжение — person или contact; motion и sound только сохраняются в охране (их связывает TASK-13). В DISARMED события только в журнал процесса. Тикер раз в 250 мс завершает задержки и паузу; при старте задержки, истёкшие за время простоя, завершаются сразу.
Входы до бота и веба — /local/mode|arm|disarm|pause|events только с loopback (decision-18), /metrics — отдельный порт metrics.port 9464. Порты: StreamControl (NoStreams до TASK-8), Notifier (LogNotifier до TASK-10/27), Source + шина mpsc, источник local.
Проверено cargo run (exit 3 с, entry 4 с): DISARMED → arm → ARMING (409 на повтор) → ARMED через 3 с; person в entry → ENTRY_DELAY → ALARM через 4 с, уведомления в журнал; disarm из ALARM; person в terrace → ALARM сразу; entry, затем contact в terrace → ALARM до конца задержки; пауза 1 мин — уведомление «Notifications are paused», пауза 0 — resume; 5000 минут и неверный JSON — 400. Журнал audit содержит каждый переход с источником local или system. /metrics: sentinela_mode, sentinela_mode_transitions_total{from,to}, sentinela_events_total{kind}. Перезапуск в ARMED → ARMED и «Streams start». kill -9 → следующий старт: «The last run didn't stop cleanly». SIGTERM: выход за 73–417 мс. База с чужой миграцией 2099-01-01-future, лишней колонкой и таблицей открылась. version 0.0.9 → «Sentinela 0.0.9 → 0.1.0: the guard held, mode ARMED». /local с адреса сети Мака — 404, /health — 200 без режима.
Docker (sentinela:t7): /health 200, /local через опубликованный порт — 404, docker exec curl /local/arm → ARMED, /metrics внутри, docker stop за 154 мс с кодом 0, docker start → ARMED, база в /data.
Открыто: #3 — потоки поднимает TASK-8 (сейчас порт StreamControl вызывается, драйвера нет); #7 — дописать сегменты (TASK-9) и не поднимать dead man's switch (TASK-8, отметка stopped_at в service_state уже пишется); #9 — сообщение уходит в Notifier, в Telegram его доставит TASK-10.

2026-12-20, #11 (по ответу владельца на Q2): [alarm] triggers в конфиге (motion, person, sound, contact; по умолчанию person и contact; пустой список и offline/online — отказ при старте, повторы схлопываются). Сущность alarm_trigger: таблица alarm_triggers (kind), пустая — действует набор из конфига; lib/effective — выбор набора, общий для трёх фич. Фичи show_alarm_triggers и set_alarm_triggers, вход до бота и веба — GET и PUT /local/triggers только с loopback (как decision-18); {"triggers": null} возвращает набор конфига; смена пишется в журнал (action triggers, источник). handle_event берёт набор в той же транзакции, что и режим. Бот (TASK-10) и веб (TASK-16) вызывают те же действия со своим Actor.
Проверено scripts/db-smoke.sh на SQLite, PostgreSQL 19.0 и MySQL 9.7.4 (Docker): GET — person, contact, source config; PUT motion, person → motion в ARMED даёт ALARM; после рестарта набор saved; null → снова config; журнал с двумя строками triggers сверен запросом в базу. SENTINELA__ALARM__TRIGGERS=sound,motion,sound → [sound, motion]; offline в конфиге и пустой список — отказ с путём поля; PUT online, [] и dog — 400. CI (задача database) прогоняет то же после push.

2026-12-20: по решению владельца критерии, которые ждали других задач, перенесены: подъём потоков после перезапуска в ARMED и dead man's switch — в TASK-8, дописывание сегментов по SIGTERM — в TASK-9, сообщение о новой версии — в TASK-10.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Ядро: режимы охраны с задержками и паузой, журнал с источником, шина событий через трейт Source, /metrics на внутреннем порту 9464 и /local только с самой машины (decision-18), /health без режима, миграции только вперёд, режим ARMED переживает перезапуск, чистая остановка по SIGTERM меньше чем за полсекунды, триггеры тревоги из конфига с изменением во время работы. Конфиг — TASK-29, база на выбор — TASK-32. Критерии, ждавшие других задач, перенесены в TASK-8, TASK-9 и TASK-10.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-19T22:51:23Z by @claude

> decision-18 (proposed): /metrics на отдельном порту 9464, команды /local/* только с самой машины до бота и веба. Принять? Варианты: а) принять (рекомендую); б) /metrics на публичном порту с токеном.

Answered 2026-12-19T22:55:43Z by @claude

> а) Владелец 2026-12-19: принять decision-18.

### Q2

Asked 2026-12-19T22:51:23Z by @claude

> Сейчас тревогу в ARMED поднимают только person и contact, а motion и sound лишь сохраняются до инцидентов TASK-13. Так оставить? а) да, до TASK-13 (рекомендую: меньше ложных тревог от света и шума); б) motion тоже поднимает тревогу.

Answered 2026-12-19T22:55:43Z by @claude

> Владелец 2026-12-19: набор триггеров тревоги настраивается: значение по умолчанию — в конфиге (person и contact), меняется из Telegram и веба. Движение и звук можно включить. Датчиков входа (contact) пока нет, будут позже.
<!-- SECTION:QUESTIONS:END -->
