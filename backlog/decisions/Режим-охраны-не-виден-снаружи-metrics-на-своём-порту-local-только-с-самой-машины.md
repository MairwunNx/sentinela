---
updated_date: '2026-12-19T22:55:43Z'
id: decision-18
title: >-
  Режим охраны не виден снаружи: /metrics на своём порту, /local только с самой
  машины
date: '2026-12-19T22:48:37Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Публичный /health не раскрывает режим охраны (decision-15): по нему было бы видно, что квартира пуста. Но метрики Prometheus показывают режим, а командам «поставить на охрану» и «снять» нужен вход раньше, чем появятся бот (TASK-10) и вход в веб (TASK-15).
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
GET /metrics слушает отдельный порт metrics.port (по умолчанию 9464): Prometheus платформы читает его по сети Docker, прокси его не публикует. Маршруты /local/mode, /local/arm, /local/disarm, /local/pause и /local/events отвечают только запросам с loopback (docker exec … curl), остальным — 404. В журнал они пишутся с источником local. Бот и веб позже вызывают те же действия со своим источником и своим входом.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Снаружи режим не узнать ни по /health, ни по /metrics, ни по /local. Сквозную проверку (TASK-17) можно делать через /local/events без камер. Порт 9464 нельзя публиковать в compose.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
/metrics на публичном порту с токеном (токен ещё один секрет, Prometheus платформы скрапит без него). Команды только через бота (нельзя проверить ядро до TASK-10).
<!-- SECTION:ALTERNATIVES:END -->

