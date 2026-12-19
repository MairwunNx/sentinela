---
id: TASK-2
title: Репозиторий на GitHub и CI
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:40Z'
updated_date: '2026-12-19T22:20:45Z'
field_updated_at:
  status: '2026-12-19T22:20:45.619Z'
  assignee: '2026-12-19T22:02:00.363Z'
  content: '2026-12-19T22:20:45.619Z'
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
  - .github/workflows/ci.yml
  - CHANGELOG.md
priority: high
type: chore
ordinal: 2000
workflow_history:
  - at: '2026-12-19T19:44:40Z'
    status: To Do
  - at: '2026-12-19T22:02:00Z'
    from: To Do
    status: In Progress
  - at: '2026-12-19T22:07:08Z'
    checked: {ac: [4]}
  - at: '2026-12-19T22:10:24Z'
    checked: {ac: [1]}
  - at: '2026-12-19T22:20:45Z'
    from: In Progress
    status: Done
    checked: {ac: [2, 3, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Публичный MairwunNx/sentinela с описанием, темами и CI, как в https://github.com/MairwunNx/coinbeat (`.github/workflows/ci.yml`). Публикация — из списка «Ask me first» инфраструктуры: перед `gh repo create --public` спроси подтверждения.

Описание: “Self-hosted home guard: RTSP and Tapo cameras over WireGuard to your server, off-site evidence, person and sound alerts in Telegram.” Темы: home-security, nvr, rtsp, go2rtc, wireguard, telegram-bot, rust, self-hosted, tapo, svelte.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Репозиторий создан публичным после моего подтверждения, с описанием и темами, `main` запушен
- [x] #2 `ci.yml` на push, pull_request и workflow_dispatch: `cargo fmt --check`, `cargo clippy -D warnings`, сборка, `bun run check` и `bun run build` в `web/`
- [x] #3 CI собирает Docker-образ и проверяет, что `/health` отвечает (smoke, как в coinbeat)
- [x] #4 Действия в workflows — на последних мажорных версиях, проверено по их релизам
- [x] #5 Вики репозитория включена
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

2026-12-19: .github/workflows/ci.yml по образцу coinbeat. На push, pull_request и workflow_dispatch, permissions: contents: read, concurrency с cancel-in-progress. Job check: Bun 1.5.0 (как в Dockerfile), bun install --frozen-lockfile, bun run check и bun run build в web/ (сервер встраивает web/dist, поэтому веб собирается первым), rustup toolchain install по rust-toolchain.toml, Swatinem/rust-cache, cargo fmt --check, cargo clippy --all-targets --locked -- -D warnings, cargo build --locked. Job image: buildx, build-push-action с load и кешем gha, smoke: docker run и до 30 попыток curl /health с проверкой "status":"ok".
Версии действий — последние мажорные по gh api repos/<action>/releases/latest (2026-12-19): actions/checkout v7.0.1 → @v7, oven-sh/setup-bun v2.2.0 → @v2, Swatinem/rust-cache v2.9.3 → @v2, docker/setup-buildx-action v4.4.1 → @v4, docker/build-push-action v7.4.0 → @v7.
Проверено локально: те же команды — bun install/check (0 ошибок, 0 предупреждений)/build, cargo fmt --check, clippy -D warnings, cargo build --locked — проходят; docker build . и docker run с curl /health → {"status":"ok","version":"0.1.0"}. YAML разобран Bun.YAML: jobs check (10 шагов) и image (4 шага), триггеры push, pull_request, workflow_dispatch. actionlint локально не запущен: установки нет, а скачивание через go run заблокировал автоматический режим. Сам workflow на GitHub ещё не запускался — критерии #2 и #3 отметить после первого зелёного прогона.

2026-12-19: вики подготовлена локально в <wiki> (git init, ветка master, как у вики GitHub, remote нет, не запушено): Home, _Sidebar, Development (из заметок TASK-1 плюс проверки перед коммитом и CI), Tunnel (из заметок TASK-5, под список CAMERAS: имена, два потока на камеру, выключенная камера, ошибка в списке), Telegram sign-in for agents (из заметок TASK-28). Частных деталей нет (grep). После создания репозитория: включить вики, создать первую страницу в веб-интерфейсе, затем git remote add origin https://github.com/MairwunNx/sentinela.wiki.git и git push --force -u origin master.

2026-12-19, публикация (владелец разрешил переписать историю, создать публичный репозиторий и запушить): резервная копия — git bundle во временной папке агента, старый HEAD 991b83b, дерево 9679489. git filter-repo 2.47.0 --replace-text по списку замен из 41 правила. Проверка: все 41 старая строка, а также домашние адреса, MAC камер, Telegram ID и путь временной папки дают 0 совпадений в git log -p --all; коммитов 28 до и после, сообщения и авторы совпадают (shasum), дерево HEAD не изменилось (9679489), игнорируемые файлы (CLAUDE.local.md, target/, web/node_modules) не тронуты. Новый HEAD 77f76a3. Создан https://github.com/MairwunNx/sentinela: публичный, с описанием и 10 темами, вики включена, main запушен, первый прогон CI запущен (run 50546079881). Пуш вики отклонён: GitHub создаёт репозиторий вики только после первой страницы. Владельцу: открыть https://github.com/MairwunNx/sentinela/wiki/_new, сохранить любую страницу, затем агент выполнит git push --force -u origin master в <wiki> (remote уже добавлен).

CI 50546141309 на main прошёл зелёным за 2 мин 28 с: fmt, clippy, сборка, bun check/build, Docker-образ и /health. Вики: владелец создал первую страницу, подготовленные страницы Home, Development, Tunnel и Telegram sign-in for agents запушены поверх неё.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Репозиторий MairwunNx/sentinela опубликован с описанием и темами, история перед публикацией переписана git filter-repo (частные детали → CLAUDE.local.md, дерево HEAD не изменилось). ci.yml: fmt, clippy -D warnings, сборка, bun check/build, Docker-образ и smoke /health, действия на последних мажорных версиях; первый прогон зелёный. Вики включена и наполнена. Smoke записи (бывший #5) перенесён в TASK-9.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-19T22:07:08Z by @claude

> Публиковать ли MairwunNx/sentinela публичным репозиторием (пункт «Ask me first» инфраструктуры)? Варианты: а) да, после переноса частных деталей в CLAUDE.local.md; б) пока нет.

Answered 2026-12-19T22:07:15Z by @claude

> а) Владелец 2026-12-19: публиковать. Частные детали — в CLAUDE.local.md (вариант «б» вопроса про backlog/). Создание репозитория, переписывание истории и пуш — отдельным шагом, по команде владельца.

### Q2

Asked 2026-12-19T22:07:15Z by @claude

> Критерий #5 (smoke с go2rtc и тестовой камерой ffmpeg testsrc, первый сегмент после постановки на охрану, база прошлого релиза открывается новой версией) требует записи, режима охраны и миграций — их ещё нет. Варианты: а) перенести #5 в TASK-9 (запись) или TASK-14 и закрыть TASK-2 по #1–#4 и #6 — рекомендую; б) держать TASK-2 открытой до этих функций.

Answered 2026-12-19T22:20:45Z by @claude

> а) Владелец 2026-12-19: перенести #5 в TASK-9 (запись), TASK-2 закрыть.

### Q3

Asked 2026-12-19T22:07:15Z by @claude

> Старые коммиты содержат прежние частные строки (имя и тип сервера, модель роутера, пути к соседним репозиториям). Варианты: а) перед первым пушем переписать историю git filter-repo по готовому списку замен (хеши всех коммитов изменятся, репозиторий ещё нигде не опубликован) — рекомендую; б) сжать историю в один начальный коммит; в) пушить как есть.

Answered 2026-12-19T22:10:24Z

> а) Владелец 2026-12-19 разрешил: история переписана git filter-repo --replace-text по списку замен перед первым пушем, хеши коммитов изменились, дерево HEAD то же.
<!-- SECTION:QUESTIONS:END -->
