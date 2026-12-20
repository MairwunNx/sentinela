---
id: TASK-36
title: Снимки инцидентов в R2
status: Done
assignee:
  - '@claude'
created_date: '2026-12-20T20:03:21Z'
updated_date: '2026-12-20T22:58:55Z'
field_updated_at:
  status: '2026-12-20T22:58:55.490Z'
  assignee: '2026-12-20T22:11:12.200Z'
  content: '2026-12-20T22:58:55.491Z'
labels:
  - recording
  - web
milestone: m-0
dependencies:
  - TASK-13
modified_files:
  - CHANGELOG.md
  - sentinela.schema.json
  - src/app/commands.rs
  - src/app/container.rs
  - src/app/mod.rs
  - src/app/routes.rs
  - src/entities/arming/lib/buttons.rs
  - src/entities/mod.rs
  - src/entities/incident_still/mod.rs
  - src/entities/incident_still/model.rs
  - src/entities/incident_still/dal.rs
  - src/entities/incident_still/lib/mod.rs
  - src/entities/incident_still/lib/file.rs
  - src/features/handle_event/action.rs
  - src/features/list_incidents/action.rs
  - src/features/list_incidents/api.rs
  - src/features/list_incidents/db/queries.rs
  - src/features/mod.rs
  - src/features/store_stills/action.rs
  - src/features/store_stills/job.rs
  - src/features/store_stills/mod.rs
  - src/features/store_stills/db/queries.rs
  - src/features/show_still/action.rs
  - src/features/show_still/api.rs
  - src/features/send_incident_stills/action.rs
  - src/features/send_incident_stills/command.rs
  - src/features/send_incident_stills/db/queries.rs
  - src/shared/infra/config/model.rs
  - src/shared/infra/notify/command.rs
  - src/shared/infra/notify/model.rs
  - web/src/components/Incidents.svelte
  - web/src/lib/api.ts
  - web/src/lib/i18n.svelte.ts
priority: high
ordinal: 12300
workflow_history:
  - at: '2026-12-20T20:03:21Z'
    status: To Do
  - at: '2026-12-20T22:11:12Z'
    from: To Do
    status: In Progress
  - at: '2026-12-20T22:21:38Z'
    checked: {ac: [1, 2, 3, 5]}
  - at: '2026-12-20T22:58:48Z'
    checked: {ac: [4]}
  - at: '2026-12-20T22:58:55Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Снимки тревог (кадр камеры или кадр с рамками людей) сейчас лежат на диске сервера час и пропадают. Владелец решил 2026-12-20: хранить их в R2 рядом с видео, с ротацией, и показывать в вебе, Mini App и боте, до поездки.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Снимок каждого оповещения инцидента уходит в бакет под ключом инцидента, индекс — в базе
- [x] #2 Ротация: снимки инцидента живут столько же, сколько его записи (storage.incident_retention_days), остальные уходят по бюджету
- [x] #3 Веб и Mini App показывают снимки инцидента, бот присылает их по кнопке под инцидентом
- [x] #4 Проверено вживую на сервере, вики обновлена
- [x] #5 Код по FAA, faa-review без замечаний
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Сущность incident_still: таблица incident_stills (id, incident_id, camera, taken_at, key, bytes, uploaded_at), миграция, DAL. Чтение снимка из бакета или из очереди на диске — в entities/incident_still/lib.
2. handle_event: снимок каждого события инцидента (кадр с рамками людей) и кадр камеры первого оповещения копируются в очередь <data>/queue/stills/<инцидент>/<камера>-<время>.jpg, строка — в incident_stills. Ключ в бакете — тот же путь.
3. Новая фича store_stills (задача раз в 5 с): выгружает снимки в бакет и удаляет снимки инцидентов, закрытых раньше чем storage.incident_retention_days назад, — как пин их записей. Без бакета снимки ждут на диске с той же ротацией.
4. API: GET /api/incidents отдаёт снимки инцидента (id, камера, время), новая фича show_still — GET /api/stills/{id} отдаёт JPEG.
5. Веб и Mini App: миниатюры снимков в карточке инцидента, по нажатию — крупно.
6. Бот: кнопка «🖼 Снимки инцидента» под оповещениями вторжения (stills-<since>), фича send_incident_stills, ответ альбомами по 10.
7. Проверка на стенде: go2rtc, локальный S3, тестовый бот. Затем на сервере после релиза — с согласия владельца.
8. CHANGELOG, вики, faa-review, cargo fmt/clippy, bun run check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Сделано и проверено на локальном стенде 2026-12-20 (go2rtc 1.11.0 с обеими камерами, RustFS 1.1.0 как бакет, тестовый бот, детектор людей D-FINE-N):
- Тревога из /local/events (person, terrace): кадр камеры первого оповещения лёг в stills/1/terrace-<ms>.jpg, через 3,5 с — в бакете, строка в incident_stills с uploaded_at. Детектор людей в гостиной добавлял кадр с рамками каждые 10 с — каждый тоже в бакете.
- Кнопка «🖼 Снимки инцидента» под тревогой (нажата через MCP в чате тестового бота): альбом из 3 снимков с подписями «terrace 2026-12-20 22:16:19 UTC» и текст «🖼 Снимки инцидента: 3.». Кнопка есть и под клипами инцидента и под напоминаниями.
- GET /api/incidents отдаёт stills (id, camera, at), GET /api/stills/2 — 200 image/jpeg 138487 байт из бакета, /api/stills/999 — 404, без сессии — 401.
- Бакет на паузе (docker pause): 5 снимков ждали в queue/stills/2/, /api/stills отдавал их с диска (200), в журнале одно «Stills wait on the server». После unpause — «Stills go up to the bucket again», uploaded=4 и 1, очередь пуста.
- Ротация: closed_at инцидента 1 сдвинут на 2 дня назад при incident_retention_days = 1 — следующий проход удалил 4 его снимка из бакета и базы (expired=4), снимки инцидента 2 остались.
- Веб в headless Chrome (сессия Mini App, подписанная тестовым токеном): ряд миниатюр под инцидентом, по нажатию — крупный снимок с рамкой человека, «Скачать» и «Закрыть».
- Толкование критерия #2: снимки живут incident_retention_days после закрытия инцидента, как пин его записей. В бюджет budget_gb они не входят (100–200 КБ за снимок, около 50 МБ в час на камеру при людях в кадре во время тревоги), а «по бюджету» по-прежнему уходят записи без инцидента. Записано в вики (Recording#incident-stills).
- Бот присылает не больше 10 снимков: первый и последние 9, с указанием общего числа.
- faa-review: замечаний нет. cargo fmt --check, clippy -D warnings, bun run check — чисто.

Код и вики запушены 2026-12-20 (8ba326c, вики f489e1d). Критерий #4 ждёт релиза 0.1.0-alpha.6 и деплоя на сервер: деплой перезапускает стек, нужно согласие владельца. Задача остаётся In Progress до проверки на сервере.

2026-12-20, решение владельца: снимки в бюджет budget_gb не входят, как сделано. Релиз 0.1.0-alpha.6 и деплой — с согласия владельца.

2026-12-20, сервер, 0.1.0-alpha.6 (релиз: arm64 упал на выгрузке кэша GitHub — connection reset, перезапуск упавшей задачи прошёл; ship.yml задеплоил, контейнер healthy, миграция incident_stills применилась). Проверка 22:56–22:58 UTC по образцу TASK-38: пауза 15 мин, триггеры только contact, пороги звука 60, охрана, событие contact hallway/entry → ENTRY_DELAY (оповещение заглушено паузой), снятие за 5 с до конца задержки входа, затем триггеры, пороги и пауза вернулись к конфигу. Детектор людей в гостиной добавил к инциденту 2 два снимка, оба ушли в R2 за 4 с (uploaded=1 дважды), очередь на диске пуста. Продовый API (вход Mini App владельца, подписанный токеном прода, внутри контейнера, затем sign-out 204): /api/incidents отдаёт stills [1, 2], /api/stills/1 — 200 image/jpeg 134193 байт из R2. Кнопку бота на проде не нажимал: оповещения были на паузе, чтобы не будить семью; та же кнопка проверена на стенде.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Снимки тревог больше не живут час на диске сервера. Кадр камеры первого оповещения и каждый кадр с рамками людей из событий инцидента ложатся в очередь и через секунды уходят в бакет под stills/<инцидент>/<камера>-<мс>.jpg, индекс — таблица incident_stills (сущность incident_still). Новая фича store_stills выгружает их и удаляет вместе с записями инцидента: через storage.incident_retention_days после его закрытия. В бюджет budget_gb снимки не входят (решение владельца). Веб и Mini App показывают ряд миниатюр под инцидентом и снимок крупно (GET /api/stills/{id}, stills в /api/incidents), бот присылает альбом по кнопке «🖼 Снимки инцидента» под оповещениями вторжения (первый и последние 9, если их больше 10).

Проверено: на стенде (камеры, RustFS, тестовый бот) — выгрузка, бакет на паузе и догон, ротация, кнопка бота, веб в headless Chrome. На сервере в 0.1.0-alpha.6 — два снимка инцидента в R2, /api/stills отдаёт JPEG из R2. faa-review, fmt, clippy, bun run check — чисто. Вики: Recording (Incident stills), Guard, Detection, Telegram-bot, Web, Configuration.

Следом: TASK-39 — страница /action для ссылок действий из вебхука (найдено по ходу). Кнопка бота на проде не нажималась: оповещения стояли на паузе.
<!-- SECTION:FINAL_SUMMARY:END -->
