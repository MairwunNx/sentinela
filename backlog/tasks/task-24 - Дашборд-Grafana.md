---
id: TASK-24
title: Дашборд Grafana
status: To Do
assignee: []
created_date: '2026-12-19T19:44:43Z'
updated_date: '2026-12-19T19:54:09Z'
field_updated_at:
  content: '2026-12-19T19:54:09.675Z'
labels:
  - infra
milestone: m-1
dependencies:
  - TASK-14
references:
  - <infra>/platform/monitoring/grafana/dashboards
documentation:
  - doc-2
decisions:
  - decision-14
priority: low
type: feature
ordinal: 24000
workflow_history:
  - at: '2026-12-19T19:44:43Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Дашборд в `platform/monitoring/grafana/dashboards/Sentinela/` инфраструктуры: режим охраны, связь с камерами и туннель, события и инциденты, задержка детекторов, запись и бюджет диска, CPU и RAM стека.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Дашборд в папке Sentinela, все панели с данными
- [ ] #2 Проверен в headless-браузере на 360 px
<!-- AC:END -->
