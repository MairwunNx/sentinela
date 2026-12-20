---
id: TASK-11
title: Детекция движения и звука, калибровка
status: To Do
assignee: []
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-20T00:21:11Z'
field_updated_at:
  content: '2026-12-20T00:21:11.548Z'
labels:
  - detection
milestone: m-0
dependencies:
  - TASK-8
documentation:
  - doc-2
decisions:
  - decision-7
priority: high
type: feature
ordinal: 4100
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Цель — поймать любой подозрительный шум или движение, когда в квартире должно быть пусто. Движение: ffmpeg декодирует субпоток в серые кадры 5 в секунду, Rust сравнивает их с фоном с учётом масок и зон из конфига (дверь, стеклянные двери террасы).

Звук: PCMA декодируется прямо в Rust, громкость (RMS, dBFS) считается окнами по 100 мс относительно фона. `/calibrate` слушает фон N минут (по умолчанию 30) и предлагает порог по перцентилям.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 События `Motion` с зоной и площадью, шум света и автоэкспозиции не даёт ложных срабатываний (проверено включением и выключением света)
- [ ] #2 События `Sound` с уровнем и превышением над фоном, порог из калибровки сохраняется в базе
- [ ] #3 `/calibrate` и кнопка в вебе показывают фон и предложенный порог, я подтверждаю или правлю
- [ ] #4 Детекция работает только в `ARMING` и `ARMED`
- [ ] #5 CPU на две камеры замерен и записан в doc-2
- [ ] #6 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [ ] #7 API калибровки для веба: чтение и изменение порогов, менять может только admin (перенесено из TASK-15 #3)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Из TASK-15 (2026-12-20): веб-API ждёт калибровку — добавить маршрут под /api/ (за сессией, менять только admin через session::require_admin) и закрыть часть критерия #3 TASK-15.
<!-- SECTION:NOTES:END -->
