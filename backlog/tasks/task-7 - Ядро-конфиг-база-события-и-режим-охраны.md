---
id: TASK-7
title: 'Ядро: конфиг, база, события и режим охраны'
status: To Do
assignee: []
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-19T22:24:52Z'
field_updated_at:
  content: '2026-12-19T22:24:52.362Z'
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
priority: high
type: feature
ordinal: 2300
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
- [ ] #1 SQLite (rusqlite, WAL) с миграциями: режим, журнал действий, события, инциденты, сегменты, сессии
- [ ] #2 Стейт-машина с задержками и паузой, переходы пишутся в журнал с источником (бот, веб, система)
- [ ] #3 После перезапуска в `ARMED` сервис остаётся в `ARMED` и сразу поднимает потоки
- [ ] #4 `GET /metrics` в формате Prometheus: режим, переходы, события по видам
- [ ] #5 Новый источник событий добавляется реализацией `Source` без правок стейт-машины
- [ ] #6 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [ ] #7 По SIGTERM сервис дописывает текущие сегменты, сохраняет состояние и выходит за 10 с, собственный перезапуск не поднимает dead man's switch
- [ ] #8 Миграции базы только вперёд и совместимы с прошлой версией (сначала расширить, потом сузить), чтобы откат на прошлый тег работал
- [ ] #9 После старта с новой версией бот пишет «версия X → Y, охрана сохранена» с текущим режимом
- [ ] #10 Публичный `/health` не раскрывает режим охраны
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-19: разбор sentinela.toml (строгая проверка, пример) переехал в TASK-29 вместе с подстановками и переопределением из окружения; ядро берёт конфиг оттуда.
<!-- SECTION:NOTES:END -->
