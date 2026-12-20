---
id: TASK-40
title: 'Веб: полноэкранный просмотр камеры'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-20T23:05:08Z'
updated_date: '2026-12-20T23:24:18Z'
field_updated_at:
  content: '2026-12-20T23:24:18.149Z'
  status: '2026-12-20T23:24:18.149Z'
labels:
  - web
milestone: m-0
dependencies: []
modified_files:
  - web/src/components/CameraView.svelte
  - web/src/lib/telegram.ts
  - web/src/lib/i18n.svelte.ts
  - CHANGELOG.md
priority: high
ordinal: 16300
workflow_history:
  - at: '2026-12-20T23:05:08Z'
    status: In Progress
  - at: '2026-12-20T23:06:45Z'
    checked: {ac: [1, 2]}
  - at: '2026-12-20T23:24:18Z'
    from: In Progress
    status: Done
    checked: {ac: [3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Владелец 2026-12-21: живое видео камеры в вебе и Mini App маленькое, нужна кнопка на весь экран. В Telegram на iPhone полноэкранный режим элемента недоступен, поэтому внутри Mini App экран раскрывается самим приложением (Telegram fullscreen, Bot API 8.0) и видео растягивается на всю страницу.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 У каждой камеры есть кнопка «во весь экран», повторное нажатие или Esc возвращают обычный вид
- [x] #2 В браузере видео открывается во весь экран с кнопками звука, качества и поворота
- [x] #3 bun run check без замечаний, релиз на сервере, вики Web и CHANGELOG обновлены
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. telegram.ts: включение и выключение полноэкранного режима Mini App через viewport.
2. CameraView: кнопка ⛶ в правом нижнем углу. В браузере — Fullscreen API на блоке видео со стрелками и кнопками, на iPhone без него — полноэкранный плеер самого video. В Mini App — блок на всю страницу плюс полноэкранный режим Telegram. Esc и повторное нажатие выходят, по возможности ландшафт.
3. Проверка в headless Chrome на стенде, bun run check, CHANGELOG и вики Web, релиз 0.1.0-alpha.7.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-21, стенд (go2rtc с камерами, отладочная сборка), headless Chrome 844×390 как телефон боком: нажатие ⛶ (настоящий клик через CDP) — блок видео 844×390 на весь экран, видео 1280×720, звук, SD, стрелки и «✕» на месте, подпись «Свернуть». Esc — обычный вид, подпись «Во весь экран». То же с классом telegram (режим Mini App). Headless Chrome отказал Fullscreen API, и кнопка сама ушла в полноэкранный режим страницы — запасной путь тоже проверен. bun run check без замечаний.

2026-12-21, сервер: 0.1.0-alpha.7 задеплоен (release и ship прошли с первого раза), контейнер healthy, /health 0.1.0-alpha.7. Отданный сервером бандл (после входа владельца, затем sign-out 204) содержит кнопку: requestFullscreen и «Свернуть». Проверка на настоящем телефоне в Mini App перенесена в TASK-17.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
У каждой камеры в вебе и Mini App появилась кнопка «⛶» в правом нижнем углу картинки: видео на весь экран, со звуком, качеством и стрелками поворота. В браузере — через Fullscreen API, на iPhone в Safari — встроенный плеер, внутри Telegram — блок на всю страницу плюс полноэкранный режим Mini App (Bot API 8.0). «✕» или Esc возвращают обычный вид, телефон по возможности переходит в ландшафт. Проверено в headless Chrome на стенде с камерами, в обоих режимах; релиз 0.1.0-alpha.7 на сервере. Проверка на телефоне — в TASK-17.
<!-- SECTION:FINAL_SUMMARY:END -->
