---
id: TASK-21
title: 'Будильник: второй канал уведомлений'
status: To Do
assignee: []
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-19T19:54:09Z'
field_updated_at:
  content: '2026-12-19T19:54:09.370Z'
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
ordinal: 21000
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Telegram не будит ночью. Трейт `Notifier` и второй канал для CRITICAL: ntfy с приоритетом 5 (на iOS есть критические оповещения, надо включить в приложении). Он бесплатный и ставится самому. Pushover и общий вебхук — необязательные адаптеры для других людей.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `Notifier` с Telegram, ntfy, Pushover и вебхуком, каналы выбираются по важности в конфиге
- [ ] #2 ntfy проверен на моём телефоне в режиме «Не беспокоить»
- [ ] #3 Повтор до подтверждения работает и в ntfy
- [ ] #4 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
<!-- AC:END -->
