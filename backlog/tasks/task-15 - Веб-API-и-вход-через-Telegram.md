---
id: TASK-15
title: 'Веб: API и вход через Telegram'
status: To Do
assignee: []
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-19T22:56:22Z'
field_updated_at:
  content: '2026-12-19T22:56:22.953Z'
labels:
  - web
milestone: m-0
dependencies:
  - TASK-7
  - TASK-32
documentation:
  - doc-2
decisions:
  - decision-11
priority: high
type: feature
ordinal: 3200
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Нужны и сайт, и Telegram. Один вход на оба случая: внутри Telegram — Mini App с `initData` (HMAC от токена бота, проверка `auth_date`), в обычном браузере — Telegram OIDC (`id_token` RS256 по JWKS, старый виджет устарел). Пускаем только Telegram ID из конфига.

Живое видео идёт через сервис: он проверяет сессию и проксирует WebSocket MSE в go2rtc, который наружу не смотрит. WebRTC через туннель Cloudflare не проходит, и порт 8555 не открываем.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Вход в Mini App и в браузере, сессии в SQLite, cookie HttpOnly, Secure, SameSite
- [ ] #2 Защита от CSRF на изменяющих запросах и ограничение частоты входа
- [ ] #3 API: режим и его смена, статус камер и туннеля, инциденты, снимки, клипы, калибровка
- [ ] #4 Прокси MSE через WebSocket только для вошедших, проверено через туннель Cloudflare
- [ ] #5 Сайт без входа не отдаёт ничего, кроме страницы входа
- [ ] #6 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [ ] #7 Входить могут все Telegram ID из списка получателей бота, права в вебе — по их роли (`admin` или `viewer`)
<!-- AC:END -->
