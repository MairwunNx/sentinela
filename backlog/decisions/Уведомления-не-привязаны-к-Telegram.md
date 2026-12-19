---
id: decision-9
title: Уведомления не привязаны к Telegram
date: '2026-12-19T19:52:16Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Сейчас нужен Telegram, но позже добавятся другие мессенджеры и сервисы: ntfy, Pushover, вебхук, Discord, Matrix, почта.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Фичи формируют канально-нейтральное уведомление (важность, текст, медиа, действия) и отдают его порту `Notifier` из `shared/infra/notify`. Каждый канал — адаптер с заявленными возможностями. Маршрутизация по важности задаётся в конфиге. Команды и кнопки из любого двустороннего канала и из веба приходят в одни и те же действия фич.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Новый канал — новый адаптер и строка в конфиге, без правок фич. Подробности — в задаче «Уведомления: каналы как адаптеры».
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Telegram прямо в фичах.
<!-- SECTION:ALTERNATIVES:END -->

