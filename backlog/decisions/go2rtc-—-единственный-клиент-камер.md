---
updated_date: '2026-12-19T22:52:49Z'
id: decision-4
title: go2rtc — единственный клиент камер
date: '2026-12-19T19:52:16Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Tapo C210 отдаёт основной поток не больше чем в 2 одновременные сессии, субпоток — в 3, вместе до 4 (замер TASK-4, 2026-12-19). Приложение Tapo занимает из них свои. Браузеру нужен живой поток со звуком.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
go2rtc 1.11 тянет каждый поток с камеры один раз и раздаёт его sentinela (запись, детекция) и браузеру (MSE). Сам go2rtc наружу не смотрит: браузер получает поток только через прокси sentinela после входа.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
go2rtc закреплён точной версией. PCMA превращается в AAC без FFmpeg.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Каждый потребитель ходит в камеру сам.
<!-- SECTION:ALTERNATIVES:END -->

