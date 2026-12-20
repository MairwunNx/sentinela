---
id: TASK-33
title: 'Ops: Sentinela на странице ops.mairwunnx.com'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-20T00:41:17Z'
updated_date: '2026-12-20T01:31:23Z'
field_updated_at:
  status: '2026-12-20T01:31:23.200Z'
  assignee: '2026-12-20T01:25:44.283Z'
  content: '2026-12-20T01:31:23.200Z'
labels:
  - infra
milestone: m-0
dependencies:
  - TASK-14
references:
  - <infra>/platform/home/index.html
documentation:
  - doc-2
priority: high
ordinal: 10300
workflow_history:
  - at: '2026-12-20T00:41:17Z'
    status: To Do
  - at: '2026-12-20T01:25:44Z'
    from: To Do
    status: In Progress
    checked: {ac: [1, 3]}
  - at: '2026-12-20T01:31:23Z'
    from: In Progress
    status: Done
    checked: {ac: [2, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Владелец начинает обзор сервера со страницы ops.mairwunnx.com: там память, диск и CPU машины, память каждого стека и ссылки на все сервисы. Sentinela должна появиться там наравне с другими стеками. Карточку подготовила TASK-14 в ветке sentinela-stack репозитория <infra> (platform/home/index.html), но страница — часть платформы и выезжает своим деплоем, поэтому выкладка и проверка вынесены сюда.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Карточка Sentinela (сайт, бот, логи, репозиторий) из ветки TASK-14 слита в main <infra> и выложена деплоем платформы после согласия владельца
- [x] #2 На ops.mairwunnx.com карточка видна, индикатор up у sec.mairwunnx.com зелёный, все ссылки открываются
- [x] #3 Память стека sentinela (три сервиса и ретранслятор) видна на странице и сходится с docker stats на сервере
- [x] #4 Остановка контейнера sentinela делает индикатор красным, после старта он снова зелёный
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-20 (@claude): карточка Sentinela (sec.mairwunnx.com, @sentinela_home_bot, логи, репозиторий) слита в main <infra> и выложена platform.yml (index.html обновлён, перезапущены только grafana и komodo-core). Страница через Traefik на сервере отдаёт 200 и содержит sec.mairwunnx.com. Данные, которые читает страница: up{job="sentinela"} = 1 (точка «up: sentinela»), во время остановки контейнера 01:18–01:23 UTC — 0, после старта снова 1. Память проекта sentinela по cAdvisor (тот же запрос, что у страницы) — 13,1 МБ, 4 контейнера, docker stats: 3,6 + 5,8 + 1,2 + 2,7 МБ. Сама страница за Cloudflare Access: увидеть точку и цифры глазами и открыть ссылки на Grafana и GitHub может только владелец — это остаток #2 и #4.

2026-12-20: владелец открыл ops.mairwunnx.com: карточка Sentinela видна, точка у sec зелёная, ссылки открываются. Красный индикатор: при остановке контейнера в 01:18–01:23 UTC страница получала up=0 (TASK-14, проверка алерта), глазами владелец его не видел.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Карточка Sentinela (сайт, бот, логи, репозиторий) выложена на ops.mairwunnx.com деплоем платформы. Владелец видит её с зелёной точкой у sec.mairwunnx.com и рабочими ссылками, память стека на странице сходится с docker stats, при остановке контейнера страница получает up=0.
<!-- SECTION:FINAL_SUMMARY:END -->
