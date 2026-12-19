---
id: TASK-5
title: 'Туннель: сторона сервера'
status: To Do
assignee: []
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-19T19:54:07Z'
field_updated_at:
  content: '2026-12-19T19:54:07.852Z'
labels:
  - network
  - infra
milestone: m-0
dependencies: []
references:
  - <infra>/docs/add-a-project.md
  - <infra>/hosts/<server>/host.toml
documentation:
  - doc-2
decisions:
  - decision-5
  - decision-4
priority: high
type: task
ordinal: 5000
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Туннеля между домом и <server> нет. WireGuard и go2rtc живут в стеке `sentinela` в своём сетевом пространстве: домашнюю сеть видят только они, а `edge` и другие стеки — нет. UDP 51820 на <server> я разрешил открыть (2026-12-19).

В <infra>: порт в `hosts/<server>/host.toml` (`[firewall]`) и применение по README, ключ сервера в `secrets.toml`, `stacks/sentinela/compose.yaml` и стек в `komodo/stacks.toml`. Подсеть туннеля не должна пересекаться с домашней сетью и сетями Docker (например 10.77.0.0/30). Тот же compose без моей специфики ляжет примером в репозиторий sentinela, чтобы другие подняли стек одной командой.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 UDP 51820 открыт в `host.toml` и применён, SSH на 22 после этого работает
- [ ] #2 Сервис `wg` в стеке поднимает интерфейс с ключом из `secrets.toml` (`SENTINELA_WG_PRIVATE_KEY`), у пира роутера `AllowedIPs` — только его адрес в туннеле и IP камер
- [ ] #3 `go2rtc` 1.11.0 (тег проверен `docker manifest inspect`) работает в сетевом пространстве `wg`, его API и RTSP не опубликованы и не на `edge`
- [ ] #4 Пароль Camera Account лежит в `secrets.toml` и доходит до go2rtc через Komodo, а не через git
- [ ] #5 У каждого сервиса `mem_limit`, после деплоя проверены `free -m` и страница ops
- [ ] #6 Пример `deploy/compose.yaml` и `deploy/go2rtc.example.yaml` в репозитории sentinela
<!-- AC:END -->
