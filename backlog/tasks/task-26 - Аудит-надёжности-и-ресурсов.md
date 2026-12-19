---
id: TASK-26
title: Аудит надёжности и ресурсов
status: To Do
assignee: []
created_date: '2026-12-19T19:44:43Z'
updated_date: '2026-12-19T22:04:08Z'
field_updated_at:
  content: '2026-12-19T22:04:08.816Z'
labels:
  - audit
milestone: m-1
dependencies:
  - TASK-19
  - TASK-20
  - TASK-21
documentation:
  - doc-2
decisions:
  - decision-2
  - decision-6
priority: high
type: task
ordinal: 26000
workflow_history:
  - at: '2026-12-19T19:44:43Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
После недели в охране: что ломалось, сколько ложных тревог, хватает ли памяти и диска рядом с соседними сервисами. Выводы — в doc-2 и задачами.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Разбор журнала поездки: ложные тревоги по видам, пропуски, обрывы
- [ ] #2 Поведение при полном диске, при падении go2rtc, при перезапуске в `ALARM`
- [ ] #3 RAM за сутки в охране укладывается в `mem_limit`, CPU не мешает соседним сервисам
- [ ] #4 Тайминги dead man's switch и повторов уведомлений проверены заново
- [ ] #5 Архитектура: `faa-review` по всему `src/` без замечаний или с задачами на исправление
<!-- AC:END -->
