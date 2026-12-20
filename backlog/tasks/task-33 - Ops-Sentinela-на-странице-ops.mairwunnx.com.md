---
id: TASK-33
title: 'Ops: Sentinela на странице ops.mairwunnx.com'
status: To Do
assignee: []
created_date: '2026-12-20T00:41:17Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Владелец начинает обзор сервера со страницы ops.mairwunnx.com: там память, диск и CPU машины, память каждого стека и ссылки на все сервисы. Sentinela должна появиться там наравне с другими стеками. Карточку подготовила TASK-14 в ветке sentinela-stack репозитория <infra> (platform/home/index.html), но страница — часть платформы и выезжает своим деплоем, поэтому выкладка и проверка вынесены сюда.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Карточка Sentinela (сайт, бот, логи, репозиторий) из ветки TASK-14 слита в main <infra> и выложена деплоем платформы после согласия владельца
- [ ] #2 На ops.mairwunnx.com карточка видна, индикатор up у sec.mairwunnx.com зелёный, все ссылки открываются
- [ ] #3 Память стека sentinela (три сервиса и ретранслятор) видна на странице и сходится с docker stats на сервере
- [ ] #4 Остановка контейнера sentinela делает индикатор красным, после старта он снова зелёный
<!-- AC:END -->
