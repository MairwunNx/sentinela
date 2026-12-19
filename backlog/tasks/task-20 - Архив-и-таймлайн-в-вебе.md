---
id: TASK-20
title: Архив и таймлайн в вебе
status: To Do
assignee: []
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-19T19:54:09Z'
field_updated_at:
  content: '2026-12-19T19:54:09.279Z'
labels:
  - web
  - recording
milestone: m-1
dependencies:
  - TASK-16
documentation:
  - doc-2
decisions:
  - decision-6
  - decision-11
priority: medium
type: feature
ordinal: 20000
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Смотреть запись не только клипами инцидентов, а за любой отрезок. Сервис собирает HLS-плейлист из индекса сегментов, браузер играет его через hls.js или нативно в Safari.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Таймлайн по камере за сутки с метками инцидентов и пропусками записи
- [ ] #2 Перемотка и воспроизведение со звуком, скачивание отрезка в MP4
- [ ] #3 Работает на 360 px и в Mini App
<!-- AC:END -->
