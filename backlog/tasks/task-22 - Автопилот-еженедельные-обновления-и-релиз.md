---
id: TASK-22
title: 'Автопилот: еженедельные обновления и релиз'
status: To Do
assignee: []
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-19T19:59:25Z'
field_updated_at:
  content: '2026-12-19T19:59:25.457Z'
labels:
  - ci
milestone: m-1
dependencies:
  - TASK-3
references:
  - https://github.com/MairwunNx/coinbeat/blob/master/.github/workflows/autopilot.yml
  - https://github.com/MairwunNx/minecraft-worldapi/blob/master/.github/workflows/autopilot.yml
documentation:
  - doc-2
decisions:
  - decision-14
  - decision-15
priority: medium
type: chore
ordinal: 22000
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Как autopilot.yml в https://github.com/MairwunNx/coinbeat, но с релизом: каждый понедельник Claude обновляет зависимости через навык `update-deps`, гоняет CI, и если что-то изменилось, выпускает патч-версию с записью в CHANGELOG.md. Release через `ship` сам доставляет образ на сервер.

Время — не пересекаться с автопилотом инфраструктуры (08:00 UTC) и Moonlands (09:00 UTC). Образ sentinela — в «Not yours» навыка update-deps инфраструктуры.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `.claude/skills/update-deps/SKILL.md`: Rust toolchain, крейты, пакеты Bun, go2rtc, базовые образы, модели, Actions, всё на последние стабильные
- [ ] #2 `autopilot.yml` по понедельникам, `CLAUDE_CODE_OAUTH_TOKEN` через `github.toml` инфраструктуры
- [ ] #3 После обновления — CI, затем релиз патч-версии и ship, без изменений — ни коммита, ни релиза
- [ ] #4 Первый прогон вручную прошёл, ссылка в notes
- [ ] #5 Мажорная версия, которая ломает сборку, clippy или smoke, остаётся на старой, причина пишется в отчёт запуска
- [ ] #6 Релиз автопилота идёт тем же `release.yml` с ожиданием безопасного момента, проверкой после доставки и откатом
- [ ] #7 Проверено вживую: автопилотный релиз во время охраны прошёл, охрана и запись продолжились, бот прислал сообщение об обновлении
<!-- AC:END -->
