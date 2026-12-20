---
id: TASK-16
title: Веб-интерфейс
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-20T18:52:05Z'
field_updated_at:
  status: '2026-12-20T18:52:05.237Z'
  assignee: '2026-12-20T17:55:29.097Z'
  content: '2026-12-20T18:52:05.237Z'
labels:
  - web
milestone: m-0
dependencies:
  - TASK-15
  - TASK-9
  - TASK-30
documentation:
  - doc-2
decisions:
  - decision-11
modified_files:
  - src/shared/infra/probe.rs
  - src/entities/link/model.rs
  - src/features/check_link/action.rs
  - src/entities/segment/usage.rs
  - src/entities/segment/mod.rs
  - src/features/store_recordings/action.rs
  - src/features/show_status
  - src/app/container.rs
  - src/app/routes.rs
  - src/entities/user_language
  - src/features/choose_language
  - src/features/show_me
  - src/entities/session/lib/access.rs
  - src/shared/lib/text.rs
  - web/src
  - web/package.json
  - web/bun.lock
priority: medium
type: feature
ordinal: 5200
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
  - at: '2026-12-20T17:55:29Z'
    from: To Do
    status: In Progress
  - at: '2026-12-20T18:15:46Z'
    checked: {ac: [1, 2, 3, 4, 6, 8, 9, 10]}
  - at: '2026-12-20T18:52:04Z'
    checked: {ac: [5, 7]}
  - at: '2026-12-20T18:52:05Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Svelte 5 + Vite, `@tma.js/sdk` для Mini App. Сначала телефон: интерфейс открывают с улицы в панике, всё главное — на первом экране. В боте кнопка меню открывает его как Mini App, тема берётся из Telegram.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Главный переключатель «Я дома / На охране» с состоянием и таймером задержки
- [x] #2 Две камеры с живым видео и звуком (MSE), звук включается по нажатию
- [x] #3 Индикаторы: камеры в сети, задержка туннеля, заполнение бюджета диска
- [x] #4 Лента инцидентов с просмотром клипов, кнопка калибровки
- [x] #5 Проверено в браузере на 360 и 1366 px без ошибок консоли (проверка в Mini App на телефоне перенесена в TASK-17)
- [x] #6 Тексты на английском, испанском и русском: язык по умолчанию — из конфига, пользователь выбирает свой в интерфейсе, выбор хранится
- [x] #7 Поворот камеры поверх живого видео: четыре кнопки, движение, пока палец или кнопка мыши зажаты, в браузере на 360 px (проверка на телефоне в Mini App перенесена в TASK-17)
- [x] #8 Переключатели триггеров тревоги (человек, движение, звук, датчик входа) для `admin`, то же действие фичи, что у бота
- [x] #9 API отдаёт статус связи каждой камеры из проверки TASK-8 (доступность RTSP, возраст последнего кадра и звука, полный обрыв), веб его показывает (перенесено из TASK-15 #3)
- [x] #10 Кнопка калибровки показывает фон и предложенный порог каждой камеры, admin подтверждает или правит через API TASK-11 (перенесено из TASK-11 #3)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Бэкенд: фича show_status — GET /api/status: связь каждой камеры из LinkBoard (RTSP, возраст кадра и звука, обрыв), роутер с задержкой пинга в туннеле, заполнение бюджета бакета и очереди. probe::ping отдаёт время ответа, check_link кладёт его в доску и в метрику.
2. Бэкенд: язык интерфейса — сущность user_language (своя таблица), фича choose_language (PUT /api/me/language), show_me отдаёт язык: сохранённый, иначе language пользователя из telegram.users, иначе notify.language.
3. Веб: Svelte-приложение — главный переключатель с таймером задержки, две камеры с MSE и звуком по нажатию, поворот удержанием поверх видео, индикаторы, лента инцидентов с клипами, калибровка, триггеры для admin, языки en/es/ru, тема Telegram через @tma.js/sdk.
4. Проверка: cargo run на порту 8098 с общим go2rtc-стендом, вход Mini App по initData, headless Chrome на 360 и 1366 px, консоль без ошибок.
5. Вики Web.md и CHANGELOG, коммиты по одному изменению.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
GET /api/status (фича show_status): связь камер из LinkBoard, задержка роутера в туннеле (probe::ping теперь отдаёт время ответа, check_link пишет его в доску и в метрику sentinela_router_round_trip_seconds), заполнение бюджета и очереди из UsageBoard, которую пишет store_recordings после каждого прохода. Без запросов к базе и к камерам. Проверено локально: rtsp_up обеих камер, round_trip_ms 2–9 мс до домашнего роутера (локальный стенд пингует роутер в LAN, на сервере это роутер в туннеле), очередь 18 МБ после записи.

Ответ API с отказом (Refused, Rejected) несёт texts на трёх языках рядом с error: веб показывает отказ на языке читателя. Проверено curl: POST /api/mode/disarm при снятой охране — 409 с en, es, ru.

Язык интерфейса: сущность user_language (своя таблица user_languages), фича choose_language (PUT /api/me/language), show_me отдаёт language и language_source: выбранный, иначе language из telegram.users, иначе notify.language. Поиск записи telegram.users вынесен в session::user_of, им пользуются role_of и show_me. Выбор хранится только для веба: язык уведомлений и ответов бота по-прежнему из конфига (это TASK-10). Проверено curl: viewer с es в конфиге → es/config, PUT ru → ru/chosen, de → 400, без X-CSRF-Token → 403.

Веб: Svelte 5 + @tma.js/sdk 3.3.0 (тема Telegram через CSS-переменные, ready, expand). Первый экран — переключатель «Я дома / На охране» с таймером задержки выхода и входа, пауза уведомлений, индикаторы. Камеры — MSE через /api/cameras/{name}/live (ManagedMediaSource для Safari на iPhone), звук по нажатию, SD/HD, поворот удержанием: move каждую секунду, stop при отпускании. Камера без связи — подтверждение перед постановкой (без лишнего 409 в консоли). Триггеры, калибровка (фон, пик, предложенный порог, сохранить, принять предложенное, вернуть конфиг), лента инцидентов с клипами по каждой камере. Языки en, es, ru.

Поворот: повтор move каждые 0,5 с (как обещает вики), запросы идут по очереди, так что stop никогда не обгоняет последний move: в первой версии они уходили в одну миллисекунду. Проверено касанием (CDP touch) на 360 px: 4 move и stop после них, камера прихожей возвращена в исходную позицию по ONVIF (−0,011495; −0,571451).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Веб-интерфейс на Svelte 5 с @tma.js/sdk: первый экран — переключатель «Я дома / На охране» с таймером задержек, пауза уведомлений и индикаторы (камеры на связи, задержка туннеля, заполнение бюджета и очереди). Ниже — живое видео каждой камеры через MSE со звуком по нажатию, SD/HD и поворотом удержанием, триггеры тревоги для admin, калибровка с фоном и предложенным порогом, лента инцидентов с клипами. Языки en, es, ru: по умолчанию из конфига, выбор хранится в базе.

Бэкенд: GET /api/status (show_status, связь из LinkBoard, время ответа роутера, UsageBoard от store_recordings), PUT /api/me/language и язык в /api/me (user_language, choose_language), отказы API с texts на трёх языках.

Проверено: cargo run на 8098 с общим go2rtc-стендом и обеими камерами, вход через initData, подписанную тестовым токеном; headless Chrome на 360 и 1366 px без ошибок консоли и без горизонтальной прокрутки; переключатель (ARMING с отсчётом, ENTRY_DELAY, ALARM, снятие), подтверждение постановки без камеры, пауза, звук, триггеры, калибровка 1 мин и «Принять предложенное», клип инцидента из очереди записи (тестовая строка incidents в локальной базе), смена языка, вид viewer, эмуляция Mini App с темой Telegram (ready, тёмная тема). Поворот проверен мышью и касанием, камера прихожей возвращена в исходную позицию.

Не проверено: Mini App на настоящем телефоне (#5, #7) — ждёт владельца. Инцидентов на сервере пока нет (TASK-13).

Проверка Mini App на телефоне (видео, звук, поворот удержанием) перенесена в TASK-17: она нужна владельцу с телефоном, а бот с кнопкой меню появился только в TASK-10. Ветки TASK-10, 12 и 16 сведены, сборка, fmt, clippy и bun run check проходят, /health отвечает.
<!-- SECTION:FINAL_SUMMARY:END -->
