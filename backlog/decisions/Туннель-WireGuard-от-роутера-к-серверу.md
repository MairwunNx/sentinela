---
updated_date: '2026-12-19T22:04:17Z'
id: decision-5
title: Туннель WireGuard от роутера к серверу
date: '2026-12-19T19:52:16Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Порты домашнего роутера наружу не открываем. Туннеля сейчас нет.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Домашний роутер — клиент WireGuard, сервер слушает UDP 51820 (открыть порт я разрешил). Сервисы `wg` и `go2rtc` живут в своём сетевом пространстве стека: домашнюю сеть видят только они, `edge` и чужие стеки — нет. Фаервол роутера пропускает из туннеля только порты камер.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Другие люди поднимают то же с OpenWrt, MikroTik, Fritz!Box или ставят всё дома без туннеля.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Открытые порты дома, Tailscale, туннель Cloudflare для RTSP.
<!-- SECTION:ALTERNATIVES:END -->

