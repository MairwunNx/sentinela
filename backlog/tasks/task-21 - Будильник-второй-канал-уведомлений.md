---
id: TASK-21
title: 'Будильник: второй канал уведомлений'
status: To Do
assignee: []
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-20T18:56:54Z'
field_updated_at:
  content: '2026-12-20T18:56:54.495Z'
labels:
  - telegram
  - notify
milestone: m-1
dependencies:
  - TASK-13
  - TASK-27
documentation:
  - doc-2
decisions:
  - decision-9
priority: medium
type: feature
ordinal: 8300
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Telegram не будит ночью. Порт `Notifier` и каналы Telegram и вебхук уже есть (TASK-27), повтор CRITICAL до «Принял» — в Telegram (TASK-10). Нужен второй канал для CRITICAL: ntfy с приоритетом 5 (на iOS есть критические оповещения, надо включить в приложении). Он бесплатный и ставится самому. Pushover — необязательный адаптер для других людей.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Каналы ntfy и Pushover — адаптеры за портом `Notifier` (Telegram и вебхук уже есть с TASK-27), каналы по важности выбираются через `min_severity` в конфиге
- [ ] #2 ntfy проверен на моём телефоне в режиме «Не беспокоить»
- [ ] #3 Повтор до подтверждения работает и в ntfy
- [ ] #4 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
<!-- AC:END -->
