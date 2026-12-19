---
id: TASK-7
title: 'Ядро: конфиг, база, события и режим охраны'
status: To Do
assignee: []
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-19T22:04:07Z'
field_updated_at:
  content: '2026-12-19T22:04:07.843Z'
labels:
  - core
milestone: m-0
dependencies:
  - TASK-1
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
priority: high
type: feature
ordinal: 7000
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Основа сервиса, на которую опираются запись, детекция, бот и веб. Всё про конкретный дом — в `sentinela.toml` (камеры, зоны, задержки, бюджеты, уведомления), секреты — в переменных окружения.

Режимы: `DISARMED` (потоки не тянутся, ничего не пишется, события только в журнал), `ARMING` (задержка на выход, 60 с), `ARMED`, `ENTRY_DELAY` (30–45 с, только в зонах входа, например прихожая), `ALARM`. Плюс пауза уведомлений на N минут. Режим переживает перезапуск контейнера и сервера.

События идут через трейт `Source` в общую шину: `Event { source, camera, zone, kind, confidence, at }`. Виды: `Motion`, `Person`, `Sound`, `Offline`, `Online`, `Contact`. `Contact` пока никто не шлёт: он для будущих датчиков входа через MQTT или вебхук, которые не должны требовать правок ядра.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `sentinela.toml` разбирается со строгой проверкой и понятными ошибками, `sentinela.example.toml` описывает каждое поле
- [ ] #2 SQLite (rusqlite, WAL) с миграциями: режим, журнал действий, события, инциденты, сегменты, сессии
- [ ] #3 Стейт-машина с задержками и паузой, переходы пишутся в журнал с источником (бот, веб, система)
- [ ] #4 После перезапуска в `ARMED` сервис остаётся в `ARMED` и сразу поднимает потоки
- [ ] #5 `GET /metrics` в формате Prometheus: режим, переходы, события по видам
- [ ] #6 Новый источник событий добавляется реализацией `Source` без правок стейт-машины
- [ ] #7 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [ ] #8 По SIGTERM сервис дописывает текущие сегменты, сохраняет состояние и выходит за 10 с, собственный перезапуск не поднимает dead man's switch
- [ ] #9 Миграции базы только вперёд и совместимы с прошлой версией (сначала расширить, потом сузить), чтобы откат на прошлый тег работал
- [ ] #10 После старта с новой версией бот пишет «версия X → Y, охрана сохранена» с текущим режимом
- [ ] #11 Публичный `/health` не раскрывает режим охраны
<!-- AC:END -->
