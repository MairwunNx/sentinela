---
id: TASK-11
title: Детекция движения и звука, калибровка
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-20T01:38:52Z'
field_updated_at:
  status: '2026-12-20T01:38:52.548Z'
  assignee: '2026-12-20T00:30:42.228Z'
  content: '2026-12-20T01:38:52.548Z'
labels:
  - detection
milestone: m-0
dependencies:
  - TASK-8
documentation:
  - doc-2
decisions:
  - decision-7
modified_files:
  - Cargo.toml
  - CHANGELOG.md
  - sentinela.example.toml
  - sentinela.schema.json
  - src/app/commands.rs
  - src/app/container.rs
  - src/app/mod.rs
  - src/app/routes.rs
  - src/entities/audit/model.rs
  - src/entities/calibration/
  - src/entities/camera/model.rs
  - src/entities/mod.rs
  - src/entities/sound_threshold/
  - src/features/calibrate_sound/
  - src/features/detect_motion/
  - src/features/detect_sound/
  - src/features/mod.rs
  - src/features/set_sound_threshold/
  - src/features/show_calibration/
  - src/shared/infra/config/mod.rs
  - src/shared/infra/config/model.rs
  - src/shared/infra/media.rs
  - src/shared/infra/mod.rs
  - src/shared/infra/notify/command.rs
  - src/shared/infra/scene.rs
  - src/shared/lib/loudness.rs
  - src/shared/lib/mod.rs
  - src/shared/lib/picture.rs
  - src/shared/lib/retry.rs
  - backlog/docs/Исследование-и-решения.md
priority: high
type: feature
ordinal: 4100
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
  - at: '2026-12-20T00:30:42Z'
    from: To Do
    status: In Progress
  - at: '2026-12-20T01:13:45Z'
    checked: {ac: [2, 3, 4, 5, 6, 7]}
  - at: '2026-12-20T01:13:54Z'
    unchecked: {ac: [3, 4]}
  - at: '2026-12-20T01:26:40Z'
    checked: {ac: [7]}
  - at: '2026-12-20T01:31:23Z'
    checked: {ac: [1]}
  - at: '2026-12-20T01:38:52Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Цель — поймать любой подозрительный шум или движение, когда в квартире должно быть пусто. Движение: ffmpeg декодирует субпоток в серые кадры 5 в секунду, Rust сравнивает их с фоном с учётом масок и зон из конфига (дверь, стеклянные двери террасы).

Звук: PCMA декодируется прямо в Rust, громкость (RMS, dBFS) считается окнами по 100 мс относительно фона. `/calibrate` слушает фон N минут (по умолчанию 30) и предлагает порог по перцентилям.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 События `Motion` с зоной и площадью, шум света и автоэкспозиции не даёт ложных срабатываний (проверено включением и выключением света)
- [x] #2 События `Sound` с уровнем и превышением над фоном, порог из калибровки сохраняется в базе
- [x] #3 CPU на две камеры замерен и записан в doc-2
- [x] #4 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [x] #5 API калибровки для веба: чтение и изменение порогов, менять может только admin (перенесено из TASK-15 #3)
- [x] #6 Детекция работает во всех режимах охраны (ARMING, ARMED, ENTRY_DELAY, ALARM) и выключена в DISARMED: во время тревоги события продолжают копиться для разбора (решение владельца 2026-12-20, было «только ARMING и ARMED»)
- [x] #7 Калибровка: команда /calibrate и API слушают фон и предлагают порог, admin подтверждает (проверка в боте — TASK-10, кнопка в вебе — TASK-16)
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

Сделано в ветке task-11 (worktree), 2026-12-20.

- Конвейер: go2rtc отдаёт субпоток по RTSP (go2rtc.rtsp_url, по умолчанию хост go2rtc.url и порт 8554), FFmpeg (порт shared/infra/media.rs) даёт серые кадры 320 × 180 по 5 в секунду и звук A-law 8 кГц. Математика — shared/lib/picture.rs (фон, подгонка яркости и контраста прямой, блоки 8 × 8, маски и зоны) и shared/lib/loudness.rs (A-law, dBFS, фон, перцентили), перезапуски — shared/lib/retry.rs.
- Фичи: detect_motion и detect_sound (действие + job, раз в 2 с читают режим, работают при Mode::guards(): ARMING, ARMED, ENTRY_DELAY, ALARM; в DISARMED FFmpeg не запущен), calibrate_sound, show_calibration, set_sound_threshold. Сущности calibration (таблица calibrations, запрос latest и правило running_until в lib) и sound_threshold (таблица sound_thresholds).
- Маршруты: GET/POST /local/calibration, PUT /local/calibration/thresholds; GET/POST /api/calibration, PUT /api/calibration/thresholds (менять — только admin). Бот: /calibrate [минуты], /calibrate apply. Итог калибровки уходит уведомлением.
- Конфиг: [detection] (motion, sound, fps, width, height, pixel_threshold, min_area_percent, frames, light_change_percent, settle_seconds, repeat_seconds, sound_threshold_db, calibration_minutes), у камеры mask и areas, go2rtc.rtsp_url. Схема и пример обновлены.
- Контракт с TASK-30: src/shared/infra/scene.rs байт в байт, pub mod scene; один SceneChanges в container.rs (let scene). detect_motion подписан: на changed(camera) сбрасывает фон и молчит settle_seconds; сам зовёт changed(), когда поток камеры оборвался и поднимается снова (камера после перезагрузки делает самопроверку поворотом). Связку с ONVIF-поворотом проверит координатор после слияния.
- Проверено вживую (Mac, локальный go2rtc 1.11.0, обе камеры): события Motion с зоной и площадью («3.3 % of zone living moved»), Sound с уровнем и превышением («−34.5 dBFS, 37.3 dB over the background of −71.9 dBFS»); после /local/disarm детекторы и их FFmpeg остановились за 1 с; калибровка в ARMED и в DISARMED, отказ второй калибровки, границы минут и порога, неизвестная камера, apply suggested, запись в audit; через /api: без сессии 401, viewer читает, PUT и POST viewer — 403, admin — 200.
- Свет: синтетика (окно прихожей cam-2, ffmpeg: резкое затемнение с переходом в серое и шумом, резкое включение, плавная автоэкспозиция туда и обратно) — 0 ложных Motion за два прохода, движущийся прямоугольник — 1 событие. Первая версия давала 2 ложных из 4: исправлено подгонкой прямой и правилом сдвига яркости 20 %. Живая проверка выключателем света не сделана: нужен владелец, скрипт готов.
- Находка: Tapo, которую go2rtc вызывает только за звуком (`?audio`), ничего не шлёт — калибровка в DISARMED слышала 0 окон. Звук теперь читается без фильтра дорожек (видео FFmpeg отбрасывает без декодирования).
- Память: FFmpeg видео без -threads 1 держал 88 МБ, с ним 37 МБ.
- CPU на две камеры: release на Mac M4 Max — 7,1 % одного ядра (подробно в doc-2), на сервере оценка 15–25 % одного vCPU, замер — после выкладки.
- Веб-кнопки нет: веб пока только страница /health, интерфейс — TASK-16. API для неё готово (Web в вики).
- Находка по ходу (отдельный коммит): go2rtc.url проверялся дважды, в validate и validate_web.

Критерии: отмечены #2, #5, #6, #7. Не отмечены: #1 — нет живой проверки выключателем света; #3 — веб-кнопки нет (TASK-16), команда /calibrate в боте не проверена вживую (запуск бота локально с боевым токеном перебил бы long polling сервера); #4 — детекция работает во всех режимах охраны (ARMING, ARMED, ENTRY_DELAY, ALARM), а не только в ARMING и ARMED, как в тексте критерия: нужен ответ владельца.

2026-12-20, после слияния с TASK-30 в main: связка с поворотом проверена вживую — шаг cam-2 в охране сбрасывает фон детектора, ложных Motion нет (подробности в TASK-30). Сценарий проверки светом для владельца теперь собирает main: /private/tmp/claude-502/s/125665149694/scratchpad/scripts11/light-test.sh.

2026-12-20, владелец: детекция остаётся во всех режимах охраны (критерий переписан); /calibrate в боте проверяется в TASK-10, тестовый бот не заводим.

2026-12-20 01:26–01:28 UTC, живая проверка светом с владельцем (main, debug-сборка на Маке, 120 с в охране). cam-2 (коридор): выключение 01:26:31 (изменилось 34 %, яркость −99 %) и включение 01:26:35 (+1764 %) распознаны как свет, событий Motion с cam-2 нет. 01:26:23 и 01:26:27 обе камеры одновременно дали «Light change» (−99 % и обратно) — похоже на первые кадры после старта потоков, а не на свет. cam-1 (гостиная): с 01:26:45 восемь событий Motion раз в 10 с, но на кадре 01:28:34 в гостиной у стола человек — это владелец, события настоящие; проверку светом гостиной без людей в кадре повторить. Лог: /private/tmp/claude-502/s/125665149694/scratchpad/t11/light-test-022610.log.

2026-12-20: владелец решил считать проверку светом достаточной: коридор проверен вживую без ложных Motion, гостиную без людей в кадре повторять не стали.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Детекция движения и звука в охране. FFmpeg читает субпоток из go2rtc: серые кадры 320 × 180 по 5 в секунду и звук A-law, остальное считает Rust. Motion — с зоной и долей кадра, свет, автоэкспозиция и поворот камеры становятся новым фоном, маски и areas у камеры. Sound — уровень и превышение над фоном. Калибровка слушает фон N минут (30 по умолчанию) и предлагает порог, подтверждённый admin порог хранится в базе, API: чтение для всех, запись только admin. Детекция во всех режимах охраны, в DISARMED выключена (решение владельца). Проверено: живые Sound с обеих камер, синтетика светом без ложных Motion, живая проверка светом в коридоре с владельцем, связка с поворотом TASK-30 без ложных Motion, CPU на Маке 7 % ядра и около 130 МБ. Проверка /calibrate в боте и кнопки в вебе перенесена в TASK-10 и TASK-16, замер на сервере — в TASK-35. Риск: гостиная без людей светом не проверялась.
<!-- SECTION:FINAL_SUMMARY:END -->
