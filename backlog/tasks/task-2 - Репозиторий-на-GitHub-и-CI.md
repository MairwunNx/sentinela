---
id: TASK-2
title: Репозиторий на GitHub и CI
status: To Do
assignee: []
created_date: '2026-12-19T19:44:40Z'
updated_date: '2026-12-19T19:59:25Z'
field_updated_at:
  content: '2026-12-19T19:59:25.242Z'
labels:
  - repo
  - ci
milestone: m-0
dependencies:
  - TASK-1
references:
  - https://github.com/MairwunNx/coinbeat/blob/master/.github/workflows/ci.yml
documentation:
  - doc-2
decisions:
  - decision-1
  - decision-14
  - decision-15
priority: high
type: chore
ordinal: 2000
workflow_history:
  - at: '2026-12-19T19:44:40Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Публичный MairwunNx/sentinela с описанием, темами и CI, как в https://github.com/MairwunNx/coinbeat (`.github/workflows/ci.yml`). Публикация — из списка «Ask me first» инфраструктуры: перед `gh repo create --public` спроси подтверждения.

Описание: “Self-hosted home guard: RTSP and Tapo cameras over WireGuard to your server, off-site evidence, person and sound alerts in Telegram.” Темы: home-security, nvr, rtsp, go2rtc, wireguard, telegram-bot, rust, self-hosted, tapo, svelte.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Репозиторий создан публичным после моего подтверждения, с описанием и темами, `main` запушен
- [ ] #2 `ci.yml` на push, pull_request и workflow_dispatch: `cargo fmt --check`, `cargo clippy -D warnings`, сборка, `bun run check` и `bun run build` в `web/`
- [ ] #3 CI собирает Docker-образ и проверяет, что `/health` отвечает (smoke, как в coinbeat)
- [ ] #4 Действия в workflows — на последних мажорных версиях, проверено по их релизам
- [ ] #5 Сквозной smoke в CI: compose с go2rtc и тестовой камерой (ffmpeg testsrc со звуком как RTSP), сервис ставится на охрану через API, появляются сегменты, детекция получает кадры, адаптер Telegram ходит в фальшивый API
- [ ] #6 Проверка обновления: база от прошлого релиза открывается новой версией, миграции проходят, режим охраны сохраняется
<!-- AC:END -->
