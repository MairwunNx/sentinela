---
id: TASK-1
title: Каркас репозитория
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:40Z'
updated_date: '2026-12-19T20:10:07Z'
field_updated_at:
  content: '2026-12-19T20:04:48.841Z'
  status: '2026-12-19T20:10:07.964Z'
  assignee: '2026-12-19T20:10:07.964Z'
labels:
  - repo
milestone: m-0
dependencies: []
references:
  - https://github.com/MairwunNx/coinbeat
  - https://github.com/MairwunNx/minecraft-worldapi
  - https://github.com/MairwunNx/Feature-Action-Architecture/blob/master/SETUP.md
  - https://github.com/MairwunNx/Feature-Action-Architecture/blob/master/examples/rust-axum
documentation:
  - doc-2
decisions:
  - decision-1
  - decision-2
  - decision-14
  - decision-16
priority: high
type: chore
ordinal: 1000
workflow_history:
  - at: '2026-12-19T19:44:40Z'
    status: To Do
  - at: '2026-12-19T20:10:07Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Сейчас в ~/c/personal/sentinela есть только git и backlog/. Нужен каркас, от которого пойдут остальные задачи. Решения в doc-2: один крейт `sentinela` на Rust 1.100.1 (edition 2024), фронтенд на Svelte 5 + Vite в `web/` с Bun, сборка фронтенда вшивается в бинарник. Лицензия MIT.

Репозиторий будет публичным. Поэтому в отслеживаемых файлах нет ничего о моей инфраструктуре: ни адресов, ни Telegram ID, ни путей к соседним репозиториям. Это уходит в `CLAUDE.local.md`, который Claude Code читает вместе с `CLAUDE.md`, а git не видит. Образцы: https://github.com/MairwunNx/coinbeat (`.editorconfig`, `.gitattributes`, `.vscode/`, `*.code-workspace`) и https://github.com/MairwunNx/minecraft-worldapi.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `.gitignore`, `.gitattributes` (LF везде, бинарные форматы) и `.editorconfig` по образцу https://github.com/MairwunNx/coinbeat
- [ ] #2 `.vscode/settings.json` (форматирование при сохранении, схемы YAML для workflows) и `sentinela.code-workspace` с рекомендациями: rust-analyzer, Svelte, Even Better TOML, YAML, GitHub Actions, EditorConfig
- [ ] #3 `LICENSE` (MIT, Pavel Erokhin), `rust-toolchain.toml` на 1.100.1 с rustfmt и clippy, `Cargo.toml` с edition 2024 и release-профилем на размер и скорость (lto, codegen-units 1, strip)
- [ ] #4 `cargo run` поднимает axum с `GET /health` и отдаёт собранную `web/` (rust-embed или аналог), `bun run build` и `bun run check` в `web/` работают
- [ ] #5 `CLAUDE.md` описывает проект, раскладку, правила (Backlog.md, без unit-тестов, типографика, короткие коммиты по-английски) и сохраняет блок Backlog.md от `backlog init`. `AGENTS.md` — симлинк на него
- [ ] #6 `CLAUDE.local.md` в `.gitignore`: ссылки на <infra>/CLAUDE.md, <infra>/docs/add-a-project.md и <router-notes>, стек живёт в `stacks/sentinela/` инфраструктуры, деплой через `ship.yml`
- [ ] #7 `CHANGELOG.md` с разделом `## 0.1.0` и заготовка `README.md`
- [ ] #8 `Dockerfile`: многоступенчатая сборка (web, затем Rust), итоговый образ с ffmpeg, непривилегированный пользователь, `HEALTHCHECK` на `/health`
- [ ] #9 FAA подключена по https://github.com/MairwunNx/Feature-Action-Architecture/blob/master/SETUP.md: навык `faa-setup`, плагин `faa` с `--scope project` в `.claude/settings.json`, строка про навык `faa` в CLAUDE.md
- [ ] #10 Слои по `examples/rust-axum` из FAA: `src/app` (`container.rs`, `routes.rs`), `src/features`, `src/entities`, `src/shared/{infra,lib}`, `/health` — первая фича
- [ ] #11 CLAUDE.md: решения — в `backlog/decisions`, коммиты маленькие однострочные по-английски, секреты только в secrets.toml инфраструктуры (путь — в `CLAUDE.local.md`), unit-тестов нет
- [ ] #12 `CLAUDE.local.md` хранит то, что не должно попасть в публичный репозиторий: город, даты поездки, адреса домашней сети, мой Telegram ID
- [ ] #13 CLAUDE.md: README только продаёт продукт, документация — в GitHub-вики (<wiki>), задача обновляет вики в том же пуше, что и код
<!-- AC:END -->
