---
id: TASK-3
title: Релизы и доставка на сервер
status: To Do
assignee: []
created_date: '2026-12-19T19:44:40Z'
updated_date: '2026-12-19T19:59:25Z'
field_updated_at:
  content: '2026-12-19T19:59:25.140Z'
labels:
  - ci
  - infra
milestone: m-0
dependencies:
  - TASK-2
references:
  - https://github.com/MairwunNx/coinbeat/blob/master/.github/workflows/release.yml
  - <infra>/.github/workflows/ship.yml
documentation:
  - doc-2
decisions:
  - decision-14
  - decision-15
priority: high
type: chore
ordinal: 3000
workflow_history:
  - at: '2026-12-19T19:44:40Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Релиз запускается руками, как в https://github.com/MairwunNx/coinbeat/blob/master/.github/workflows/release.yml: версия на входе, заметки из раздела CHANGELOG.md, образ `ghcr.io/mairwunnx/sentinela:<version>` (никогда `latest`), тег и GitHub-релиз. Затем job `ship` запускает `ship.yml` в MairwunNx/infrastructure (`stack=sentinela`), и пуш там деплоит стек.

Секрет `FAMILY_ACTIONS_TOKEN` попадает в репозиторий через `github.toml` и `scripts/secrets.py github` в <infra>. Образ — linux/amd64 и linux/arm64, чтобы сервис ставили и на Raspberry Pi или NAS.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `release.yml` проверяет формат версии и что тег ещё не выпущен, берёт заметки из CHANGELOG.md или из поля ввода
- [ ] #2 Образ собирается для amd64 и arm64, пушится в GHCR с версией и меткой `org.opencontainers.image.source`
- [ ] #3 Job `ship` запускает `ship.yml` инфраструктуры и без токена выдаёт предупреждение, а не ошибку
- [ ] #4 Репозиторий добавлен в `github.toml` инфраструктуры с `FAMILY_ACTIONS_TOKEN`, секрет разослан
- [ ] #5 `release.yml` запускается руками с полями: `version` (обязательно), `changelog` (пусто — взять раздел `## <version>` из CHANGELOG.md, нет раздела — ошибка) и `ship` (по умолчанию да)
- [ ] #6 Перед `ship` релиз ждёт до 30 минут, пока сервис не ответит «можно перезапускать» (нет открытого инцидента и тревоги), по закрытому токеном эндпоинту
- [ ] #7 После `ship` релиз проверяет, что запущена новая версия, камеры онлайн и запись идёт. Иначе он запускает `ship.yml` с прошлым тегом и падает с понятной ошибкой
<!-- AC:END -->
