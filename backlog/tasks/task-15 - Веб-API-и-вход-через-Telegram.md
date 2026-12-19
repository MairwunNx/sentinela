---
id: TASK-15
title: 'Веб: API и вход через Telegram'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-19T23:44:41Z'
field_updated_at:
  status: '2026-12-19T23:31:53.859Z'
  assignee: '2026-12-19T23:31:53.859Z'
  content: '2026-12-19T23:44:41.212Z'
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
modified_files:
  - Cargo.toml
  - Cargo.lock
  - CHANGELOG.md
  - sentinela.example.toml
  - sentinela.schema.json
  - deploy/compose.yaml
  - web/vite.config.ts
  - web/public/login.html
  - src/app/container.rs
  - src/app/routes.rs
  - src/entities/audit/model.rs
  - src/entities/camera/mod.rs
  - src/entities/camera/lib/mod.rs
  - src/entities/camera/lib/watch.rs
  - src/entities/session/mod.rs
  - src/entities/session/model.rs
  - src/entities/session/dal.rs
  - src/entities/session/lib/mod.rs
  - src/entities/session/lib/access.rs
  - src/entities/session/lib/open.rs
  - src/entities/session/lib/queries.rs
  - src/features/mod.rs
  - src/features/arm
  - src/features/disarm
  - src/features/pause_alerts
  - src/features/set_alarm_triggers
  - src/features/authenticate
  - src/features/sign_in_mini_app
  - src/features/begin_browser_sign_in
  - src/features/finish_browser_sign_in
  - src/features/sign_out
  - src/features/show_me
  - src/features/list_cameras
  - src/features/list_incidents
  - src/features/take_snapshot
  - src/features/watch_live
  - src/shared/api/cookies.rs
  - src/shared/api/csrf.rs
  - src/shared/api/rate_limit.rs
  - src/shared/api/web.rs
  - src/shared/api/mod.rs
  - src/shared/infra/config/mod.rs
  - src/shared/infra/config/model.rs
  - src/shared/infra/go2rtc.rs
  - src/shared/infra/telegram_login.rs
  - src/shared/infra/mod.rs
  - src/shared/lib/crypto.rs
  - src/shared/lib/rate_limit.rs
  - src/shared/lib/errors.rs
  - src/shared/lib/url.rs
  - src/shared/lib/mod.rs
priority: high
type: feature
ordinal: 3200
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
  - at: '2026-12-19T23:31:53Z'
    from: To Do
    status: In Progress
  - at: '2026-12-19T23:44:32Z'
    checked: {ac: [2, 5, 6, 7]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Нужны и сайт, и Telegram. Один вход на оба случая: внутри Telegram — Mini App с `initData` (HMAC от токена бота, проверка `auth_date`), в обычном браузере — Telegram OIDC (`id_token` RS256 по JWKS, старый виджет устарел). Пускаем только Telegram ID из конфига.

Живое видео идёт через сервис: он проверяет сессию и проксирует WebSocket MSE в go2rtc, который наружу не смотрит. WebRTC через туннель Cloudflare не проходит, и порт 8555 не открываем.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Вход в Mini App и в браузере, сессии в SQLite, cookie HttpOnly, Secure, SameSite
- [x] #2 Защита от CSRF на изменяющих запросах и ограничение частоты входа
- [ ] #3 API: режим и его смена, статус камер и туннеля, инциденты, снимки, клипы, калибровка
- [ ] #4 Прокси MSE через WebSocket только для вошедших, проверено через туннель Cloudflare
- [x] #5 Сайт без входа не отдаёт ничего, кроме страницы входа
- [x] #6 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [x] #7 Входить могут все Telegram ID из списка получателей бота, права в вебе — по их роли (`admin` или `viewer`)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Зависимости: axum с ws, tokio-tungstenite 0.29.0 (та же версия, что у axum), aws-lc-rs (HMAC, SHA-256, RSA, случайные числа — уже в дереве), base64, futures-util, reqwest (уже в дереве через object_store).
2. Конфиг: [web] (public_url, session_days, init_data_max_age_seconds, client_ip_header), [go2rtc] url, telegram.login_secret (TELEGRAM_LOGIN_SECRET).
3. shared: lib/crypto (токены, SHA-256, HMAC), lib/rate_limit, infra/telegram_login (initData и OIDC с JWKS), infra/go2rtc (кадр и WebSocket), api/cookies, api/csrf (Origin и X-CSRF-Token), api/rate_limit, страница входа в web.
4. entities/session: Role, Session, SignedIn, DAL, доступ по списку telegram.users, открытие сессии, колонка username.
5. features: sign_in_mini_app, begin_browser_sign_in, finish_browser_sign_in, authenticate (middleware /api и ворота сайта), sign_out, show_me, list_cameras, list_incidents, take_snapshot, watch_live; веб-обработчики режима и триггеров с ролью в действиях.
6. app: маршруты /api/…, CSRF, ограничение частоты на /api/auth, ворота для всего остального.
7. Проверка вживую: cargo run, curl с настоящим initData (HMAC от токена бота из secrets.toml), роль viewer, CSRF, 429, страница входа, редирект на oauth.telegram.org, WebSocket MSE через go2rtc с живой камеры.
8. Вики (Web, Configuration), CHANGELOG, faa-review, коммиты.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Сделано (2026-12-20):
- Вход: Mini App по `initData` (HMAC от токена бота, `auth_date` не старше `web.init_data_max_age_seconds`) и браузер по Telegram OIDC (код с PKCE, `id_token` RS256 по JWKS, `iss`, `aud` = номер бота, `exp`). Пускаем только `telegram.users`, роль берётся из списка на каждом запросе.
- Сессии в таблице `sessions` (в базе только SHA-256 токена, новая колонка `username`), cookie `__Host-sentinela`: HttpOnly, Secure, SameSite=Lax, срок `web.session_days`.
- CSRF: запрос со стороннего `Origin` или `Sec-Fetch-Site: cross-site` — 403, изменяющие запросы требуют `X-CSRF-Token` из `/api/me`. Вход ограничен: 10 попыток в минуту с адреса, 60 всего, дальше 429 с `Retry-After`. Адрес за прокси — из `web.client_ip_header`.
- Без сессии сайт на любой путь отдаёт только `login.html` (web/public), `/api/…` — 401.
- API: `/api/me`, `/api/auth/…`, `/api/mode` и `arm`, `disarm`, `pause`, `/api/triggers`, `/api/cameras`, `/api/cameras/{name}/snapshot`, `/api/cameras/{name}/live` (WebSocket MSE к go2rtc, от браузера проходит только запрос `mse`), `/api/incidents`. Права — в действиях (`session::require_admin`), `/local/…` действует как admin.
- Живое видео и снимки — только в охране (decision-6), каждый просмотр пишется в журнал (`live`, `snapshot`). go2rtc — `go2rtc.url`.
- Перенос: статус камер и туннеля — TASK-8 (в `/api/cameras` пока только конфиг), клипы — TASK-9, калибровка — TASK-11, инциденты наполняет TASK-13 (список уже отдаётся).

Проверка вживую (cargo run на :18615, SQLite):
- `initData`, подписанный настоящим токеном бота из secrets.toml: admin и viewer входят (200, Set-Cookie с HttpOnly, Secure, SameSite=Lax), подменённый `user` — 401, старше часа — 401, ID не из списка — 403. В `sessions` id длиной 64 (хеш).
- Без входа: `/` и `/assets/*.js` отдают страницу входа (text/html, no-store), `/api/mode` и WebSocket `/live` — 401. С входом: `/` — index.html, ассеты — JS.
- Без `X-CSRF-Token` — 403, с чужим токеном — 403, `Origin: https://evil.example` — 403 (и на WebSocket), `Sec-Fetch-Site: cross-site` — 403. 11-я попытка входа за минуту — 429, `Retry-After: 60`.
- viewer: `arm` и `PUT /api/triggers` — 403, чтение режима, камер, триггеров, инцидентов — 200. admin: `arm` → ARMED, триггеры и пауза меняются, журнал: actor `web`.
- Снимок и живое видео в DISARMED — 409, выключенная камера — 409, неизвестная — 404. В охране через заглушку go2rtc (Bun + FFmpeg с живой камеры cam-1, вместо go2rtc: скачать бинарник go2rtc авто-режим не дал): снимок 2304×1296 и 1280×720 (`?sub=true`), WebSocket MSE — MIME и fMP4, ffprobe: H.264 2304×1296 и 1280×720.
- Истёкшая сессия — 401 и удаляется, `sign-out` — 204 и сессии нет.
- `GET /api/auth/telegram` — 303 на oauth.telegram.org с PKCE и cookie `__Host-sentinela-login`, Telegram отвечает «Bot domain invalid» (домен не задан в BotFather). Без параметра `origin` Telegram отвечает «origin required» — параметр добавлен. Неверный `state` в callback — 303 на страницу входа с причиной.
- Не проверено: обмен кода и проверка `id_token` (нужна настройка Login Widget в BotFather и `TELEGRAM_LOGIN_SECRET`), JS страницы входа в настоящем Mini App, прокси через туннель Cloudflare и настоящий go2rtc (нужен деплой sentinela в стек).
- cargo fmt --check, cargo clippy --all-targets -D warnings, bun run check — чисто. faa-review: одно замечание (фильтр запросов MSE в обработчике) исправлено — фильтр перенесён в порт go2rtc.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-19T23:44:40Z by @claude

> Вход в браузере: в @BotFather → @sentinela_home_bot → Bot Settings → Login Widget добавить разрешённые URL https://sec.mairwunnx.com и https://sec.mairwunnx.com/api/auth/telegram/callback (алгоритм — RS256), а показанный Client Secret положить в <infra>/secrets.toml как SENTINELA_TELEGRAM_LOGIN_SECRET (в стек — переменная TELEGRAM_LOGIN_SECRET). Варианты: а) сделать сейчас (рекомендую: без этого вход в браузере не проверить и критерий #1 не закрыть), б) пока только Mini App.

### Q2

Asked 2026-12-19T23:44:41Z by @claude

> Живое видео и снимки сейчас доступны только в охране (decision-6: в DISARMED потоки не тянутся, дома за людьми не смотрим). Варианты: а) оставить так (рекомендую), б) разрешить admin смотреть и в DISARMED, в) разрешить всем ролям всегда.

### Q3

Asked 2026-12-19T23:44:41Z by @claude

> Mini App в Telegram Web (web.telegram.org) открывается во фрейме, браузер не хранит там cookie сессии — вход работает только в приложениях Telegram. Варианты: а) так и оставить, страница входа объясняет (рекомендую), б) для Mini App отдавать токен в ответе и слать его заголовком Authorization — работает и в Telegram Web, но токен становится доступен скриптам страницы.
<!-- SECTION:QUESTIONS:END -->
