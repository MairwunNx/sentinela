---
updated_date: '2026-12-19T22:04:16Z'
id: decision-2
title: 'Архитектура: Feature-Action Architecture'
date: '2026-12-19T19:52:15Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Сервис будет расти: новые источники событий, каналы уведомлений, датчики. Нужна раскладка кода, в которой у каждой новой части есть очевидное место.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Бэкенд пишется строго по Feature-Action Architecture (https://github.com/MairwunNx/Feature-Action-Architecture, пример `examples/rust-axum`). FAA подключается так, как велит её SETUP.md: навык `faa-setup`, плагин Claude Code `faa` с `--scope project` и строка в CLAUDE.md «The backend follows Feature-Action Architecture: load the `faa` skill before you write, change, or review its code.» Слои `src/app`, `src/features`, `src/entities`, `src/shared/{infra,lib}`. Действие — структура с одним публичным `run`, зависимости приходят в `new` и собираются в `app/container.rs`. Входы (HTTP, команды и кнопки бота) — тонкие обработчики в `api` своей фичи. Порты (камеры, go2rtc, каналы уведомлений, детекторы) — трейты в `shared/infra/`.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Фича не импортирует фичу, сущность не импортирует сущность. Ревью идёт через `faa-review`.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Сервисный слой с большими сервисами, гексагональная архитектура без FAA.
<!-- SECTION:ALTERNATIVES:END -->

