---
id: TASK-1
title: Каркас репозитория
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:40Z'
updated_date: '2026-12-19T22:21:02Z'
field_updated_at:
  status: '2026-12-19T22:21:02.706Z'
  assignee: '2026-12-19T20:10:07.964Z'
  content: '2026-12-19T22:21:02.706Z'
labels:
  - repo
milestone: m-0
dependencies: []
references:
  - https://github.com/MairwunNx/coinbeat
  - https://github.com/MairwunNx/minecraft-worldapi
  - >-
    https://github.com/MairwunNx/Feature-Action-Architecture/blob/master/SETUP.md
  - >-
    https://github.com/MairwunNx/Feature-Action-Architecture/blob/master/examples/rust-axum
documentation:
  - doc-2
decisions:
  - decision-1
  - decision-2
  - decision-14
  - decision-16
modified_files:
  - .gitignore
  - .gitattributes
  - .editorconfig
  - CHANGELOG.md
  - README.md
  - .vscode/settings.json
  - sentinela.code-workspace
  - LICENSE
  - rust-toolchain.toml
  - rustfmt.toml
  - .claude/settings.json
  - web/package.json
  - web/bun.lock
  - web/index.html
  - web/svelte.config.js
  - web/vite.config.ts
  - web/tsconfig.json
  - web/src/main.ts
  - web/src/App.svelte
  - Cargo.toml
  - Cargo.lock
  - src/main.rs
  - src/app/mod.rs
  - src/app/container.rs
  - src/app/routes.rs
  - src/features/mod.rs
  - src/features/health/mod.rs
  - src/features/health/action.rs
  - src/features/health/api.rs
  - src/entities/mod.rs
  - src/shared/mod.rs
  - src/shared/api/mod.rs
  - src/shared/api/web.rs
  - src/shared/infra/mod.rs
  - src/shared/infra/config.rs
  - src/shared/infra/log.rs
  - src/shared/lib/mod.rs
  - Dockerfile
  - .dockerignore
  - CLAUDE.md
  - AGENTS.md
priority: high
type: chore
ordinal: 1000
workflow_history:
  - at: '2026-12-19T19:44:40Z'
    status: To Do
  - at: '2026-12-19T20:10:07Z'
    from: To Do
    status: In Progress
  - at: '2026-12-19T20:17:36Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13]}
  - at: '2026-12-19T22:04:38Z'
    checked: {ac: [1, 6, 9, 13]}
  - at: '2026-12-19T22:21:02Z'
    from: In Progress
    status: Done
    checked: {ac: [13]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Сейчас в ~/c/personal/sentinela есть только git и backlog/. Нужен каркас, от которого пойдут остальные задачи. Решения в doc-2: один крейт `sentinela` на Rust 1.100.1 (edition 2024), фронтенд на Svelte 5 + Vite в `web/` с Bun, сборка фронтенда вшивается в бинарник. Лицензия MIT.

Репозиторий будет публичным. Поэтому в отслеживаемых файлах нет ничего о моей инфраструктуре: ни адресов, ни Telegram ID, ни путей к соседним репозиториям. Это уходит в `CLAUDE.local.md`, который Claude Code читает вместе с `CLAUDE.md`, а git не видит. Образцы: https://github.com/MairwunNx/coinbeat (`.editorconfig`, `.gitattributes`, `.vscode/`, `*.code-workspace`) и https://github.com/MairwunNx/minecraft-worldapi.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `.gitignore`, `.gitattributes` (LF везде, бинарные форматы) и `.editorconfig` по образцу https://github.com/MairwunNx/coinbeat
- [x] #2 `.vscode/settings.json` (форматирование при сохранении, схемы YAML для workflows) и `sentinela.code-workspace` с рекомендациями: rust-analyzer, Svelte, Even Better TOML, YAML, GitHub Actions, EditorConfig
- [x] #3 `LICENSE` (MIT, Pavel Erokhin), `rust-toolchain.toml` на 1.100.1 с rustfmt и clippy, `Cargo.toml` с edition 2024 и release-профилем на размер и скорость (lto, codegen-units 1, strip)
- [x] #4 `cargo run` поднимает axum с `GET /health` и отдаёт собранную `web/` (rust-embed или аналог), `bun run build` и `bun run check` в `web/` работают
- [x] #5 `CLAUDE.md` описывает проект, раскладку, правила (Backlog.md, без unit-тестов, типографика, короткие коммиты по-английски) и сохраняет блок Backlog.md от `backlog init`. `AGENTS.md` — симлинк на него
- [x] #6 `CLAUDE.local.md` в `.gitignore`: ссылки на <infra>/CLAUDE.md, <infra>/docs/add-a-project.md и <router-notes>, стек живёт в `stacks/sentinela/` инфраструктуры, деплой через `ship.yml`
- [x] #7 `CHANGELOG.md` с разделом `## 0.1.0` и заготовка `README.md`
- [x] #8 `Dockerfile`: многоступенчатая сборка (web, затем Rust), итоговый образ с ffmpeg, непривилегированный пользователь, `HEALTHCHECK` на `/health`
- [x] #9 FAA подключена по https://github.com/MairwunNx/Feature-Action-Architecture/blob/master/SETUP.md: навык `faa-setup`, плагин `faa` с `--scope project` в `.claude/settings.json`, строка про навык `faa` в CLAUDE.md
- [x] #10 Слои по `examples/rust-axum` из FAA: `src/app` (`container.rs`, `routes.rs`), `src/features`, `src/entities`, `src/shared/{infra,lib}`, `/health` — первая фича
- [x] #11 CLAUDE.md: решения — в `backlog/decisions`, коммиты маленькие однострочные по-английски, секреты только в secrets.toml инфраструктуры (путь — в `CLAUDE.local.md`), unit-тестов нет
- [x] #12 CLAUDE.md: README только продаёт продукт, документация — в GitHub-вики (<wiki>), задача обновляет вики в том же пуше, что и код
- [x] #13 `CLAUDE.local.md` хранит то, что не должно попасть в публичный репозиторий: адреса домашней сети, мой Telegram ID, расшифровку обозначений `<server>`, `<infra>`, `<router-notes>`, `<wiki>` (город и даты не храним, решение владельца 2026-12-19)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Файлы git и редактора по образцу https://github.com/MairwunNx/coinbeat: .gitignore (с CLAUDE.local.md), .gitattributes, .editorconfig, .vscode/settings.json, sentinela.code-workspace
2. CHANGELOG.md с разделом 0.1.0 и заготовка README.md — первым коммитом, чтобы им пользовались параллельные задачи
3. FAA по SETUP.md: плагин faa с --scope project в .claude/settings.json, навык faa загружен до кода
4. LICENSE (MIT), rust-toolchain.toml 1.100.1, Cargo.toml (edition 2024, release-профиль), rustfmt.toml
5. Каркас по examples/rust-axum: src/app (container.rs, routes.rs), src/features/health, src/entities, src/shared/{infra,lib}; веб из web/ вшит через rust-embed
6. web/: Svelte 5 + Vite + TypeScript на Bun, bun run build и bun run check
7. Dockerfile: web на Bun, затем Rust, итог — debian-slim с ffmpeg, непривилегированный пользователь, HEALTHCHECK
8. CLAUDE.md с блоком Backlog.md, AGENTS.md — симлинк; CLAUDE.local.md (в .gitignore) со ссылками на инфраструктуру и личными данными
9. Проверка вживую: cargo fmt/clippy, cargo run + curl /health и /, bun run check, docker build (если есть Docker), faa-review
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Каркас собран. Проверено вживую: `cargo build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` — чисто. `SENTINELA_PORT=18080 cargo run`: `curl /health` → 200 `{"status":"ok","version":"0.1.0"}`; `/` и `/incidents/42` → 200 text/html (index.html); `/assets/index-*.js` → 200 text/javascript, `cache-control: public, max-age=31536000, immutable`; SIGTERM → «Sentinela stops», выход 0. `bun run build` и `bun run check` в web/ проходят, check ловит ошибку типов в .svelte (проверено намеренной ошибкой).
Плагин faa поставлен: `claude plugin install faa --marketplace MairwunNx/Feature-Action-Architecture --scope project`, в .claude/settings.json — enabledPlugins и extraKnownMarketplaces. В этой сессии навыки не подгрузились (нужен перезапуск Claude Code), поэтому навыки faa и faa-review прочитаны из https://github.com/MairwunNx/Feature-Action-Architecture/blob/master/plugins/faa/skills/ напрямую. Ревью faa-review: нарушений нет; единственное расхождение с FAA — нет unit-тестов, так велит правило проекта.
TypeScript 7.1.2: svelte-check 4.8.1 поддерживает его экспериментально, нужен `@sveltejs/ts-content-mapper` и `contentMappers` в tsconfig.json. Локально Bun 1.4.5, в Dockerfile — 1.5.0.

Docker 29.10.2 локально (Docker Desktop запущен для проверки). Теги образов проверены `docker manifest inspect`: oven/bun:1.5.0, rust:1.100.1-slim-trixie, debian:trixie-20261218-slim. `docker build` проходит, контейнер: health «healthy», `/health` → 200, `/` → text/html, `id` → uid=10001(sentinela), `ffmpeg -version` → 7.1.6, `docker stop` → «Sentinela stops», код выхода 0. Размер образа 737 МБ: ffmpeg из Debian тянет mesa, SDL и прочее — кандидат на ужатие в аудите ресурсов (TASK-26).

CLAUDE.md: описание, раскладка, правила (FAA-строка из faa-setup, Backlog.md, решения в backlog/decisions, без unit-тестов, типографика, короткие коммиты по-английски, секреты только в secrets.toml инфраструктуры, README продаёт, документация в вики), блок Backlog.md от backlog init сохранён в конце. AGENTS.md — симлинк на CLAUDE.md (ls -la: AGENTS.md -> CLAUDE.md).
CLAUDE.local.md (git check-ignore: .gitignore:18) — дополнен поверх раздела TASK-4: ссылки на <infra>/CLAUDE.md, docs/add-a-project.md, <router-notes>, стек в stacks/sentinela/, деплой через ship.yml, путь к secrets.toml и вики, мой Telegram ID (из TELEGRAM_CHAT_ID, положительный — личный чат). Город и даты поездки неизвестны — TODO, спрошено.
Проверка публичности: git grep по отслеживаемым файлам вне backlog/ не находит домашних адресов, имени сервера и путей к соседним репозиториям. Внутри backlog/ такие упоминания есть (doc-2, TASK-5, TASK-6, TASK-12 и References задач) — вынесено вопросом владельцу.
rustc в каталоге проекта — 1.100.1 через rust-toolchain.toml.
Текст для вики (создать, когда TASK-2 сделает репозиторий): страница «Development» — «Build the web app: `cd web && bun install && bun run build`. Run the server: `cargo run`, it listens on port 8080, `SENTINELA_PORT` changes it. `GET /health` answers `{"status":"ok","version":"0.1.0"}`, every other path serves the web app. During UI work run `bun run dev` in web/: Vite serves the app on port 5173 and passes the API to port 8080. Build the image: `docker build -t sentinela .`. The image runs as user 10001, keeps its data in /data, and checks /health every 30 seconds.»
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Каркас: axum с /health и встроенной сборкой Svelte 5, Dockerfile с ffmpeg и непривилегированным пользователем, FAA (плагин faa для проекта, слои по examples/rust-axum), CLAUDE.md с правилами и симлинк AGENTS.md, CLAUDE.local.md вне git. Проверено: cargo fmt/clippy, bun check/build, docker build и healthy-контейнер, curl /health = 200, CI на GitHub зелёный. Попутно: логи без цветовых кодов вне терминала.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-19T20:17:36Z by @claude

> Для CLAUDE.local.md (критерий #12) не хватает города и дат поездки: назовите их, и я впишу. Telegram ID взят из TELEGRAM_CHAT_ID в secrets.toml — подтвердите, что это ваш личный ID.

Answered 2026-12-19T22:20:45Z by @claude

> Владелец 2026-12-19: город и даты не нужны, их не храним. TELEGRAM_CHAT_ID — его личный ID (подтверждено).

### Q2

Asked 2026-12-19T20:17:36Z by @claude

> backlog/ отслеживается git и станет публичным вместе с репозиторием, а в нём есть детали инфраструктуры: имя сервера и его тип (doc-2, TASK-5, TASK-6, TASK-12) и пути к соседним репозиториям в References задач. Варианты: а) оставить как есть — это не адреса и не секреты; б) обезличить записи через CLI (сервер → «сервер», пути → в CLAUDE.local.md); в) держать backlog/ вне публичного репозитория. Рекомендую б.

Answered 2026-12-19T22:20:45Z by @claude

> б) Владелец 2026-12-19: частные детали перенесены в CLAUDE.local.md, история переписана перед публикацией (TASK-2).
<!-- SECTION:QUESTIONS:END -->
