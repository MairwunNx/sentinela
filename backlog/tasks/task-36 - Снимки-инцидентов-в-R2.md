---
id: TASK-36
title: Снимки инцидентов в R2
status: To Do
assignee: []
created_date: '2026-12-20T20:03:21Z'
labels:
  - recording
  - web
milestone: m-0
dependencies:
  - TASK-13
priority: high
ordinal: 12300
workflow_history:
  - at: '2026-12-20T20:03:21Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Снимки тревог (кадр камеры или кадр с рамками людей) сейчас лежат на диске сервера час и пропадают. Владелец решил 2026-12-20: хранить их в R2 рядом с видео, с ротацией, и показывать в вебе, Mini App и боте, до поездки.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Снимок каждого оповещения инцидента уходит в бакет под ключом инцидента, индекс — в базе
- [ ] #2 Ротация: снимки инцидента живут столько же, сколько его записи (storage.incident_retention_days), остальные уходят по бюджету
- [ ] #3 Веб и Mini App показывают снимки инцидента, бот присылает их по кнопке под инцидентом
- [ ] #4 Проверено вживую на сервере, вики обновлена
- [ ] #5 Код по FAA, faa-review без замечаний
<!-- AC:END -->
