---
id: decision-11
title: 'Веб: Svelte, один интерфейс для сайта и Mini App, вход через Telegram'
date: '2026-12-19T19:52:16Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Нужны и сайт, и Telegram. Cloudflare Access ломает Mini App. Медиапоток WebRTC через туннель Cloudflare не идёт.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Фронтенд — Svelte 5, Vite, Bun, `@tma.js/sdk`, сборка вшита в бинарник. В Telegram он открывается как Mini App со входом по `initData`, в браузере — вход через Telegram OIDC. Пускаем только Telegram ID из конфига. Живое видео — MSE через WebSocket-прокси sentinela, порт 8555 не открываем. Cloudflare Access на `sec.mairwunnx.com` не ставим.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Своя проверка входа и защита от перебора — предмет аудита безопасности.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
React, Cloudflare Access, WebRTC с открытым портом.
<!-- SECTION:ALTERNATIVES:END -->

