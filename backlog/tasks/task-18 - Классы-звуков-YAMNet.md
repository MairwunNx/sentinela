---
id: TASK-18
title: Классы звуков (YAMNet)
status: To Do
assignee: []
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-19T19:54:09Z'
field_updated_at:
  content: '2026-12-19T19:54:09.095Z'
labels:
  - detection
milestone: m-1
dependencies:
  - TASK-12
documentation:
  - doc-2
decisions:
  - decision-7
  - decision-8
priority: medium
type: feature
ordinal: 18000
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Громкость ловит шум, но не говорит, что это было. YAMNet (Apache-2.0, 16 кГц, 521 класс) запускается только на всплеск и подписывает событие: удар, треск, разбитое стекло, крик, сигнализация. На 8 кГц классы стекла слабые (doc-2), это ожидаемо. ONNX-экспорт — свой через tf2onnx или проверенный по лицензии.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Событие `Sound` несёт класс и уверенность, список классов-тревог настраивается
- [ ] #2 Модель грузится тем же рантаймом, что и детектор людей
- [ ] #3 Задержка и RAM замерены, без всплеска модель не работает
- [ ] #4 Тревога показывает класс звука в сообщении и в вебе
- [ ] #5 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
<!-- AC:END -->
