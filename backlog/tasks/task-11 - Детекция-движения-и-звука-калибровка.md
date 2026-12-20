---
id: TASK-11
title: Детекция движения и звука, калибровка
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-20T00:30:42Z'
field_updated_at:
  content: '2026-12-20T00:30:42.228Z'
  status: '2026-12-20T00:30:42.228Z'
  assignee: '2026-12-20T00:30:42.228Z'
labels:
  - detection
milestone: m-0
dependencies:
  - TASK-8
documentation:
  - doc-2
decisions:
  - decision-7
priority: high
type: feature
ordinal: 4100
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
  - at: '2026-12-20T00:30:42Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Цель — поймать любой подозрительный шум или движение, когда в квартире должно быть пусто. Движение: ffmpeg декодирует субпоток в серые кадры 5 в секунду, Rust сравнивает их с фоном с учётом масок и зон из конфига (дверь, стеклянные двери террасы).

Звук: PCMA декодируется прямо в Rust, громкость (RMS, dBFS) считается окнами по 100 мс относительно фона. `/calibrate` слушает фон N минут (по умолчанию 30) и предлагает порог по перцентилям.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 События `Motion` с зоной и площадью, шум света и автоэкспозиции не даёт ложных срабатываний (проверено включением и выключением света)
- [ ] #2 События `Sound` с уровнем и превышением над фоном, порог из калибровки сохраняется в базе
- [ ] #3 `/calibrate` и кнопка в вебе показывают фон и предложенный порог, я подтверждаю или правлю
- [ ] #4 Детекция работает только в `ARMING` и `ARMED`
- [ ] #5 CPU на две камеры замерен и записан в doc-2
- [ ] #6 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [ ] #7 API калибровки для веба: чтение и изменение порогов, менять может только admin (перенесено из TASK-15 #3)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Общий файл src/shared/infra/scene.rs (контракт с TASK-30, байт в байт) и pub mod scene.
2. Порт shared/infra/media.rs: ffmpeg читает рестрим go2rtc (RTSP :8554, <камера>-sub) — серые кадры 5 в секунду и звук A-law 8 кГц; процессы убиваются при остановке.
3. shared/lib: чистая математика — фон и разница кадров с компенсацией яркости, маски и зоны прямоугольниками; декодер A-law, RMS в dBFS окнами по 100 мс, перцентили.
4. Конфиг [detection] (fps, размер кадра, пороги, площадь, кадры подряд, доля смены света, время успокоения, пауза между событиями, минуты калибровки, порог звука по умолчанию) и у камеры mask и areas; схема и пример.
5. Сущности sound_threshold (порог по камере) и calibration (замеры фона) со своими миграциями и DAL.
6. Фичи detect_motion и detect_sound: действие на камеру и job, который включает их только в охране (ARMING, ARMED и дальше, не в DISARMED), сбрасывает фон по SceneChanges и после скачка света.
7. Фичи calibrate_sound (слушает N минут, перцентили, предложенный порог, уведомление), show_calibration и set_sound_threshold (только admin): /api/calibration, /local/calibration; команда /calibrate в Telegram.
8. Проверка вживую: локальный go2rtc 1.11.0 на две камеры, события Motion и Sound в /local и в базе, синтетика света в ffmpeg, окно записи; замер CPU на две камеры в doc-2.
9. Вики (Configuration, Guard), CHANGELOG, faa-review, fmt, clippy.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Из TASK-15 (2026-12-20): веб-API ждёт калибровку — добавить маршрут под /api/ (за сессией, менять только admin через session::require_admin) и закрыть часть критерия #3 TASK-15.
<!-- SECTION:NOTES:END -->
