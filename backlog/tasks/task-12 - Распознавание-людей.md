---
id: TASK-12
title: Распознавание людей
status: To Do
assignee: []
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-19T19:54:08Z'
field_updated_at:
  content: '2026-12-19T19:54:08.533Z'
labels:
  - detection
milestone: m-0
dependencies:
  - TASK-11
documentation:
  - doc-2
decisions:
  - decision-8
priority: medium
type: feature
ordinal: 12000
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Детектор включается только при движении: 2–4 кадра в секунду из субпотока. Модель — DEIM-D-FINE-N или D-FINE-N (Apache-2.0). Модели Ultralytics не берём: AGPL.

Сначала спайк на <server>: `ort` 2.0.0-rc.15 против `tract` на входе 320, 416 и 640. Мерим задержку на одном ядре, RSS и размер образа. Выбор и цифры записать в doc-2.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Трейт `Detector`, модель и её labelmap задаются в конфиге, по умолчанию модель скачивается при сборке образа со сверкой SHA-256
- [ ] #2 Событие `Person` подтверждается N срабатываниями из M кадров, порог уверенности настраивается
- [ ] #3 Снимок в тревоге — с рамками найденных людей
- [ ] #4 Задержка и потребление записаны, детектор не занимает больше одного ядра
- [ ] #5 Лицензия весов указана в README и NOTICE
- [ ] #6 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
<!-- AC:END -->
