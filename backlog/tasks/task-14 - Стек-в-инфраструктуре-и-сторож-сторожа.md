---
id: TASK-14
title: Стек в инфраструктуре и сторож сторожа
status: To Do
assignee: []
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-20T00:25:53Z'
field_updated_at:
  content: '2026-12-20T00:25:53.495Z'
labels:
  - infra
milestone: m-0
dependencies:
  - TASK-3
  - TASK-5
references:
  - <infra>/docs/add-a-project.md
  - <infra>/stacks/coinbeat/compose.yaml
documentation:
  - doc-2
decisions:
  - decision-5
  - decision-11
  - decision-15
priority: high
type: task
ordinal: 4200
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Сервис встаёт рядом с `wg` и `go2rtc` в `stacks/sentinela/` инфраструктуры по <infra>/docs/add-a-project.md. Образ закрепляет `ship.yml`. Сервис `sentinela` выходит на `edge` только ради Traefik и Prometheus, go2rtc туда не попадает.

Адрес `sec.mairwunnx.com` идёт через туннель Cloudflare. Это изменение DNS в зоне — из списка «Ask me first», поэтому спроси перед `scripts/cloudflare.py`. Cloudflare Access на этот адрес не ставим (doc-2, «Вход»).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `stacks/sentinela/compose.yaml`: три сервиса с `mem_limit`, данные в `/srv/sentinela`, сервис на `edge` с меткой Traefik и меткой Prometheus
- [ ] #2 Секреты (`SENTINELA_TELEGRAM_BOT_TOKEN` и остальные) — в `secrets.toml`, в стек приходят через Komodo, вебхук на `ship` работает
- [ ] #3 `sec.mairwunnx.com` в `cloudflare.toml` после моего согласия, сайт открывается
- [ ] #4 Правило Grafana: sentinela не отвечает или Prometheus не видит её 2 минуты — алерт в Telegram, проверено остановкой контейнера
- [ ] #5 Ночной бэкап SQLite в R2 (`sentinela-backups`) процедурой Komodo по образцу coinbeat, медиа не бэкапится
- [ ] #6 Строка в таблице стеков README и CLAUDE.md инфраструктуры, карточка на странице ops
- [ ] #7 go2rtc и wg в `stacks/sentinela/` обновляет автопилот инфраструктуры по своим правилам, отдельной проверки стека не нужно
- [ ] #8 Проверка связи из TASK-8 в стеке видит обе камеры через туннель: TCP 554, свежие кадр и звук (перенесено из TASK-8 #1)
- [ ] #9 Живое видео через прокси MSE открывается на sec.mairwunnx.com через туннель Cloudflare (перенесено из TASK-15 #4)
- [ ] #10 Вход в браузере на sec.mairwunnx.com проходит целиком: Telegram возвращает код, sentinela проверяет id_token и выдаёт сессию; TELEGRAM_LOGIN_SECRET из SENTINELA_TELEGRAM_LOGIN_SECRET (перенесено из TASK-15 #1)
- [ ] #11 Первый релиз через release.yml: образ ghcr.io/mairwunnx/sentinela:<версия> для amd64 и arm64 в GHCR, пакет публичный, ship.yml его доставляет (перенесено из TASK-3 #2)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Heartbeat (2026-12-20): владелец согласен. URL проверки (healthchecks.io или похожий) он заведёт сам как SENTINELA_HEARTBEAT_URL в <infra>/secrets.toml. Эта задача передаёт его в стек как HEARTBEAT_URL (deploy/compose.yaml уже читает HEARTBEAT_URL).
<!-- SECTION:NOTES:END -->
