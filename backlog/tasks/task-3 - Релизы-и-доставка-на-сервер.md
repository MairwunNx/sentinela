---
id: TASK-3
title: Релизы и доставка на сервер
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:40Z'
updated_date: '2026-12-20T00:25:53Z'
field_updated_at:
  status: '2026-12-20T00:25:53.636Z'
  assignee: '2026-12-19T23:29:25.364Z'
  content: '2026-12-20T00:25:53.636Z'
labels:
  - ci
  - infra
milestone: m-0
dependencies:
  - TASK-2
references:
  - >-
    https://github.com/MairwunNx/coinbeat/blob/master/.github/workflows/release.yml
  - <infra>/.github/workflows/ship.yml
documentation:
  - doc-2
decisions:
  - decision-14
  - decision-15
modified_files:
  - .github/workflows/release.yml
  - scripts/release-notes.sh
  - CHANGELOG.md
priority: high
type: chore
ordinal: 3000
workflow_history:
  - at: '2026-12-19T19:44:40Z'
    status: To Do
  - at: '2026-12-19T23:29:25Z'
    from: To Do
    status: In Progress
  - at: '2026-12-19T23:32:38Z'
    checked: {ac: [1, 3, 5, 6]}
  - at: '2026-12-20T00:06:30Z'
    checked: {ac: [4]}
  - at: '2026-12-20T00:25:53Z'
    checked: {ac: [6]}
  - at: '2026-12-20T00:25:53Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Релиз запускается руками, как в https://github.com/MairwunNx/coinbeat/blob/master/.github/workflows/release.yml: версия на входе, заметки из раздела CHANGELOG.md, образ `ghcr.io/mairwunnx/sentinela:<version>` (никогда `latest`), тег и GitHub-релиз. Затем job `ship` запускает `ship.yml` в MairwunNx/infrastructure (`stack=sentinela`), и пуш там деплоит стек.

Секрет `FAMILY_ACTIONS_TOKEN` попадает в репозиторий через `github.toml` и `scripts/secrets.py github` в <infra>. Образ — linux/amd64 и linux/arm64, чтобы сервис ставили и на Raspberry Pi или NAS.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `release.yml` проверяет формат версии и что тег ещё не выпущен, берёт заметки из CHANGELOG.md или из поля ввода
- [x] #2 Job `ship` запускает `ship.yml` инфраструктуры и без токена выдаёт предупреждение, а не ошибку
- [x] #3 Репозиторий добавлен в `github.toml` инфраструктуры с `FAMILY_ACTIONS_TOKEN`, секрет разослан
- [x] #4 `release.yml` запускается руками с полями: `version` (обязательно), `changelog` (пусто — взять раздел `## <version>` из CHANGELOG.md, нет раздела — ошибка) и `ship` (по умолчанию да)
- [x] #5 Релиз выходит, только если прошёл CI этого коммита. Ожидания перед доставкой, проверки после неё и автоматического отката нет
- [x] #6 Образ собирается для amd64 и arm64 с меткой `org.opencontainers.image.source`, индекс двух платформ сводится (проверено сборкой arm64 и `imagetools create --dry-run`, первый настоящий пуш в GHCR — в TASK-14)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Прочитать образцы: release.yml coinbeat и ship.yml инфраструктуры, github.toml и scripts/secrets.py.
2. Написать scripts/release-notes.sh: заметки из поля ввода или раздела «## <версия>» CHANGELOG.md, нет текста — ошибка.
3. Написать .github/workflows/release.yml: job check (формат версии, тег не выпущен, версия совпадает с Cargo.toml, CI этого коммита прошёл, заметки), job image (amd64 и arm64 на родных раннерах, push по digest, метка org.opencontainers.image.source), job release (манифест с версией, тег и GitHub-релиз), job ship (ship.yml инфраструктуры, без токена — предупреждение).
4. Проверить workflow actionlint и сухим прогоном шагов локально, без запуска релиза.
5. Добавить MairwunNx/sentinela в github.toml инфраструктуры с FAMILY_ACTIONS_TOKEN, закоммитить и разослать секрет scripts/secrets.py github.
6. CHANGELOG.md и страница вики о релизах — в том же изменении.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Сделано: .github/workflows/release.yml (jobs check, image, release, ship) и scripts/release-notes.sh. Образец — release.yml coinbeat, отличия: Rust берёт версию из Cargo.toml при сборке, поэтому релиз требует, чтобы Cargo.toml уже говорил ту же версию, иначе /health врал бы. Каждая платформа собирается на своём раннере (ubuntu-latest и ubuntu-26.04-arm), а не под QEMU: Rust под эмуляцией собирался бы около часа. Образы пушатся по digest и сводятся в один индекс с аннотацией org.opencontainers.image.source.
Проверка (2026-12-20): actionlint 1.7.12 с shellcheck (docker rhysd/actionlint) — единственное замечание «label ubuntu-26.04-arm is unknown»: actionlint отстаёт, метка есть в README actions/runner-images. shellcheck scripts/release-notes.sh — чисто. Сухой прогон шагов check: 0.1.0 и 0.1.0-rc.1 проходят, 0.1 и v0.1.0 отклоняются, git ls-remote на v0.1.0 sentinela — нет тега (exit 2), на coinbeat v0.1.0 — есть (exit 0), Cargo.toml = 0.1.0. Проверка CI через API на реальных коммитах: у прошедших total_count=1, у отменённых (552596c, 5587d83) — 0. Заметки: раздел 0.1.0 берётся из CHANGELOG.md, поле ввода его заменяет, нет раздела и поля или только пробелы — ошибка ::error и exit 1. Сведение индекса — docker buildx imagetools create --dry-run на digest alpine amd64 и arm64: индекс с двумя платформами и аннотациями source и version. Образ linux/arm64 собран локально на Mac (arm64), /health ответил {"status":"ok","version":"0.1.0"}, uname -m = aarch64. amd64 собирает job image в CI. Job ship без токена: предупреждение и exit 0.
Инфраструктура: MairwunNx/sentinela добавлен в github.toml с FAMILY_ACTIONS_TOKEN, коммит 88da6a7 «Give Sentinela the ship token» в main инфраструктуры, не запушен. Рассылку scripts/secrets.py github заблокировал классификатор авто-режима: она переустанавливает секреты всех репозиториев из github.toml, нужно согласие владельца.
Не проверено: сам релиз не запускался (выпустил бы версию и задеплоил стек), поэтому пуш в GHCR и вызов ship.yml не доказаны. stacks/sentinela/compose.yaml пока не запускает ghcr.io/mairwunnx/sentinela (это TASK-14), так что ship.yml до TASK-14 упадёт на «doesn't run». Первый пуш создаст пакет GHCR — видимость проверить и сделать публичной, иначе ship.yml (docker manifest inspect без входа) и сервер его не увидят.

2026-12-20: секреты разосланы `scripts/secrets.py github` (с согласия владельца), `gh secret list` показывает FAMILY_ACTIONS_TOKEN в MairwunNx/sentinela. Коммит 88da6a7 с github.toml в инфраструктуре ещё не запушен.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Релиз запускается руками: `release.yml` принимает версию, проверяет её формат, что тег ещё не выпущен, что `Cargo.toml` содержит эту версию и что CI этого коммита прошёл. Заметки берутся из раздела CHANGELOG.md или из поля ввода. Каждая платформа собирается на своём раннере (amd64 и arm64, без QEMU), образы пушатся по digest и сводятся в один индекс с меткой `org.opencontainers.image.source`, затем тег и GitHub-релиз. Job `ship` запускает `ship.yml` инфраструктуры, без токена — предупреждение. sentinela добавлена в `github.toml`, `FAMILY_ACTIONS_TOKEN` разослан.

Проверено шагами локально, actionlint, сборкой arm64 на Маке и `imagetools create --dry-run`. Сам релиз не запускался: первый настоящий пуш в GHCR перенесён в TASK-14. До TASK-14 релиз запускать с `ship` = false: в стеке ещё нет образа sentinela. После первого пуша пакет может оказаться приватным — сделать публичным.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-19T23:32:47Z by @claude

> Рассылка FAMILY_ACTIONS_TOKEN в MairwunNx/sentinela: авто-режим заблокировал «python3 -I scripts/secrets.py github» в инфраструктуре — скрипт заново ставит все секреты во все репозитории из github.toml (около 15, с новым SSH_CERTIFICATE). Варианты: 1) вы запускаете его сами или разрешаете мне (рекомендую: это штатный путь, github.toml уже содержит sentinela, коммит 88da6a7); 2) разово «gh secret set FAMILY_ACTIONS_TOKEN --repo MairwunNx/sentinela» из secrets.toml, не трогая остальные репозитории. Ещё: после первого релиза сделать пакет ghcr.io/mairwunnx/sentinela публичным, если GitHub создаст его приватным (как сделано для coinbeat), — иначе ship.yml и сервер его не скачают.
<!-- SECTION:QUESTIONS:END -->
