---
id: TASK-25
title: Аудит безопасности
status: To Do
assignee: []
created_date: '2026-12-19T19:44:43Z'
updated_date: '2026-12-19T19:54:09Z'
field_updated_at:
  content: '2026-12-19T19:54:09.782Z'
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
  - decision-11
  - decision-5
priority: high
type: task
ordinal: 25000
workflow_history:
  - at: '2026-12-19T19:44:43Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Сервис видит мою квартиру изнутри, поэтому утечка хуже простоя. Аудит всего, что смотрит наружу или в домашнюю сеть. Находки — отдельными задачами или сразу исправлены, отчёт в `audits/`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Туннель и фаервол роутера: сервер видит только камеры и только нужные порты
- [ ] #2 Вход: подделка `initData` и `id_token`, сессии, CSRF, перебор
- [ ] #3 Бот: чужие ID, подделка callback-данных, повторные нажатия
- [ ] #4 API клипов и сегментов: обход путей, доступ без сессии, go2rtc недоступен снаружи
- [ ] #5 Контейнеры: права (`NET_ADMIN` только у `wg`), непривилегированный пользователь, секреты не в логах
- [ ] #6 Цепочка поставок: закреплённые версии, SHA-256 моделей, Actions
<!-- AC:END -->
