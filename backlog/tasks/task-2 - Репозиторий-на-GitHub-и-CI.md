---
id: TASK-2
title: Репозиторий на GitHub и CI
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:40Z'
updated_date: '2026-12-19T22:05:33Z'
field_updated_at:
  status: '2026-12-19T22:02:00.363Z'
  assignee: '2026-12-19T22:02:00.363Z'
  content: '2026-12-19T22:05:33.398Z'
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
  - decision-16
modified_files:
  - CLAUDE.md
priority: high
type: chore
ordinal: 2000
workflow_history:
  - at: '2026-12-19T19:44:40Z'
    status: To Do
  - at: '2026-12-19T22:02:00Z'
    from: To Do
    status: In Progress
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
- [ ] #5 Лёгкий smoke в CI, не дольше 3 минут: образ стартует с go2rtc и тестовой камерой (ffmpeg testsrc со звуком), `/health` отвечает, после постановки на охрану появляется первый сегмент, база прошлого релиза открывается новой версией
- [ ] #6 Вики репозитория включена
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Подготовка к публикации: обобщить частные детали в отслеживаемых файлах (имя и тип сервера, модель роутера, соседние сервисы, пути к соседним репозиториям) через CLI backlog, точное соответствие — в CLAUDE.local.md, список замен для будущей чистки истории — в scratchpad.
2. .github/workflows/ci.yml по образцу coinbeat: fmt, clippy -D warnings, сборка, bun run check и bun run build в web/, сборка Docker-образа и smoke /health. Действия — на последних мажорных версиях, проверено через gh api releases. Локально — actionlint и те же команды.
3. Вики: локальный git-репозиторий <wiki> без remote, страницы Home, Development, Tunnel, Telegram sign-in for agents.
4. Ждут владельца: переписать историю git, создать публичный репозиторий, запушить main и вики, включить вики (критерии #1 и #6). Критерий #5 требует функций, которых ещё нет: предложить перенести в TASK-9/TASK-14.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-19, подготовка к публикации (вариант «перенести в CLAUDE.local.md»): в backlog/ (задачи, doc-1, doc-2, решения) имя сервера заменено на `<server>`, пути к репозиторию инфраструктуры, заметкам о роутере и клону вики — на `<infra>`, `<router-notes>` и `<wiki>`, модель роутера — на «домашний роутер», соседние сервисы сервера названы так и остались без имён, порты фаервола сервера — на «прежние порты», ссылки на публичные соседние репозитории — на URL GitHub. Тип сервера и его характеристики убраны из doc-2. Правки — через CLI (описание, план, заметки, итог, критерии, References, Modified files); вопросы и ответы CLI не редактирует, в них те же замены сделаны скриптом построчно. Флажки критериев TASK-1 после замены текста восстановлены. CLAUDE.md объясняет обозначения, CLAUDE.local.md хранит их расшифровку. Осталось как есть: ссылка на справку Keenetic в источниках doc-2, список поддерживаемых роутеров в TASK-23, раздел «Закон (Испания)» в doc-2 и TASK-19, имена ключей SENTINELA_* в secrets.toml, упоминания Komodo, ship.yml и MairwunNx/infrastructure — вынесено вопросом.
<!-- SECTION:NOTES:END -->
