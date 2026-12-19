---
updated_date: '2026-12-19T22:04:17Z'
id: decision-16
title: 'Документация: вики, а README продаёт'
date: '2026-12-19T20:04:48Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Сервис отдаём другим людям, документации будет много: установка, роутеры, камеры, конфиг, Telegram, хранение. В одном README она утонет и спрячет главное.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Как в https://github.com/MairwunNx/minecraft-worldapi: README.md и README.RU.md коротко и красиво продают продукт — картинка, значки, одна фраза о сути, «What you get», скриншоты, «Get started» в три шага, ссылки на страницы вики, связанные проекты, «Content disclosures». Вся документация живёт в GitHub-вики репозитория (отдельный git: <wiki>, как https://github.com/MairwunNx/minecraft-worldapi/wiki), разбита на страницы для пользователей и для разработчиков. Задача, которая меняет поведение, конфиг или установку, обновляет нужную страницу вики в том же пуше.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
README не растёт. Каждый факт живёт на одной странице вики, остальные ссылаются на неё.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Всё в README, папка docs/ в репозитории.
<!-- SECTION:ALTERNATIVES:END -->

