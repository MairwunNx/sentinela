---
id: TASK-20
title: Архив и таймлайн в вебе
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-21T00:11:23Z'
field_updated_at:
  status: '2026-12-21T00:03:42.893Z'
  assignee: '2026-12-21T00:03:42.893Z'
  content: '2026-12-21T00:11:23.019Z'
labels:
  - web
  - recording
milestone: m-1
dependencies:
  - TASK-16
documentation:
  - doc-2
decisions:
  - decision-6
  - decision-11
priority: medium
type: feature
ordinal: 8200
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
  - at: '2026-12-21T00:03:42Z'
    from: To Do
    status: In Progress
  - at: '2026-12-21T00:11:23Z'
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Смотреть запись не только клипами инцидентов, а за любой отрезок. Сервис собирает HLS-плейлист из индекса сегментов, браузер играет его через hls.js или нативно в Safari.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Таймлайн по камере за сутки с метками инцидентов и пропусками записи
- [x] #2 Перемотка и воспроизведение со звуком, скачивание отрезка в MP4
- [ ] #3 Работает на 360 px и в Mini App
- [ ] #4 Команда бота `/archive` открывает Mini App на архиве записей (таймлайн) (перенесено из TASK-10 #10)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Сущность segment: find по id и чтение объекта (init или сегмент) из очереди или бакета, общее с клипами.
2. Фича play_recording: GET /api/cameras/{name}/archive.m3u8?from&to&stream — HLS-плейлист (VOD) из индекса сегментов, до 6 часов. Смена init или разрыв больше 1,5 с — EXT-X-DISCONTINUITY с новым EXT-X-MAP и EXT-X-PROGRAM-DATE-TIME. Журнал отмечает, кто смотрел.
3. Фича serve_segment: GET /api/recordings/segments/{id} и …/{id}/init — байты сегмента с проверкой SHA-256 и его init.
4. Веб: блок «Архив» — камера, день, таймлайн за сутки (записи, пропуски, метки инцидентов), нажатие на таймлайн играет с этой точки через hls.js (Safari и iPhone — нативный HLS), время записи под плеером, кнопки ±1 мин, SD/HD, «Скачать 5 мин» через существующий клип.
5. Бот: /archive открывает Mini App на архиве (#archive).
6. Стенд: запись с камер в охране, воспроизведение в headless Chrome; fmt, clippy, bun run check, faa-review; вики Web/Recording/Telegram-bot, CHANGELOG; релиз и проверка на сервере.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-21, локальный стенд (go2rtc 1.11.0 с обеими камерами, Sentinela :8094 без бакета и без Telegram, тестовый вход — сессия пользователя 1 в базе стенда):
- API: плейлист HLS (VOD, EXT-X-MAP и EXT-X-PROGRAM-DATE-TIME на каждый непрерывный отрезок, DISCONTINUITY между ними), сегменты 200 video/mp4 с кэшем на сутки, init 200; без входа 401, неизвестная камера 404, пустой отрезок 404, больше 6 часов 400. Сегмент, ушедший в бакет, которого нет, — 404.
- Headless Chrome 360×740 с классом telegram: ?view=archive прокручивает к архиву, полоса дня с записями и штриховкой будущего, масштаб 10 мин, нажатие играет hls.js (1280×720, currentTime идёт), часы под плеером совпадают с часами в кадре (01:07:41), «−1 мин» уходит в предыдущий отрезок, горизонтальной прокрутки нет. Ссылка «Скачать 5 мин» ведёт на существующий клип.
- Найдено и исправлено до коммита: дробные миллисекунды момента из клика давали 400 на плейлист — момент округляется.
- Звук: init+сегмент main — H.264 2304×1296 и AAC 8 кГц; клип 5 мин — 200, main, 8,6 МБ.
- На 360 px один пиксель полосы за сутки ≈ 5 минут, поэтому добавлены масштабы 24 ч / 1 ч / 10 мин и сдвиг ‹ ›.
- fmt, clippy -D warnings, bun run check — чисто. hls.js 1.7.5 (light-сборка, тип через web/src/hls-light.d.ts).
<!-- SECTION:NOTES:END -->
