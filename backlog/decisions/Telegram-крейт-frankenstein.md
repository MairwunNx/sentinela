---
id: decision-10
title: 'Telegram: крейт frankenstein'
date: '2026-12-19T19:52:16Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
teloxide не выходил с июля 2025 года и поддерживает Bot API только до 9.2. Нужен Bot API 10.5.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Адаптер Telegram пишется на `frankenstein` (Bot API 10.5, асинхронный клиент), long polling без входящих портов.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Диспетчер и FSM не нужны: команд мало, маршрутизацию делает приложение.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
teloxide, tgbot, grammers.
<!-- SECTION:ALTERNATIVES:END -->

