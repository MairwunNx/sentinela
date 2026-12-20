---
id: TASK-19
title: Улики в R2 и пакет для полиции
status: To Do
assignee: []
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-20T18:56:54Z'
field_updated_at:
  content: '2026-12-20T18:56:54.784Z'
labels:
  - recording
  - infra
milestone: m-1
dependencies:
  - TASK-9
  - TASK-14
documentation:
  - doc-2
decisions:
  - decision-6
priority: medium
type: feature
ordinal: 8100
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Сервер и так вне квартиры, но инциденты стоит держать и вне сервера, без возможности удалить. R2 с bucket lock (хранение по возрасту) — тот же стек, что у бэкапов. Для других людей — любое S3-совместимое хранилище.

Пакет инцидента: клипы обеих камер, снимки, манифест JSON со временем, SHA-256 и цепочкой хешей. По желанию — метка времени RFC 3161 на манифест. В Испании помогают видео с меткой времени, договор аренды и empadronamiento (doc-2).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Бакет `sentinela-evidence` с bucket lock на 90 дней создан после моего согласия
- [ ] #2 Инцидент выгружается в R2 сразу после закрытия, повторяет попытки при ошибке
- [ ] #3 Кнопка «Пакет для полиции» в боте и в вебе отдаёт архив с манифестом
- [ ] #4 Проверка манифеста по файлам описана в вики (README только продаёт, decision-16)
- [ ] #5 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Сверка 2026-12-20: вырезка клипа любого отрезка в MP4 уже есть (export_clip, TASK-9), закрепление записей инцидента на 90 дней — тоже (pin_recordings). Пакет собирает готовые клипы, а не режет заново.
<!-- SECTION:NOTES:END -->
