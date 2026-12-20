---
id: TASK-9
title: 'Запись: кольцевой буфер, сегменты и бюджет диска'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-20T02:11:54Z'
field_updated_at:
  status: '2026-12-20T02:11:54.664Z'
  assignee: '2026-12-20T00:44:19.033Z'
  content: '2026-12-20T02:11:54.665Z'
labels:
  - recording
milestone: m-0
dependencies:
  - TASK-8
documentation:
  - doc-2
decisions:
  - decision-6
  - decision-19
modified_files:
  - src/shared/lib/fmp4.rs
  - src/shared/infra/go2rtc.rs
  - src/shared/infra/bucket.rs
  - src/shared/infra/remux.rs
  - src/shared/infra/streams.rs
  - src/shared/infra/mod.rs
  - src/shared/lib/mod.rs
  - src/entities/segment/mod.rs
  - src/entities/segment/model.rs
  - src/entities/segment/dal.rs
  - src/features/record_video
  - src/features/store_recordings
  - src/features/pin_recordings
  - src/features/list_recordings
  - src/features/export_clip
  - src/features/mod.rs
  - src/features/deliver_notification/action.rs
  - src/app/container.rs
  - src/app/routes.rs
  - src/app/mod.rs
  - Cargo.toml
  - CHANGELOG.md
  - scripts/smoke.sh
  - .github/workflows/ci.yml
  - backlog/docs/Исследование-и-решения.md
priority: high
type: feature
ordinal: 4000
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
  - at: '2026-12-20T00:44:19Z'
    from: To Do
    status: In Progress
  - at: '2026-12-20T01:48:20Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 9, 11, 12]}
  - at: '2026-12-20T02:11:54Z'
    from: In Progress
    status: Done
    checked: {ac: [8, 10]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Пишем только в охране (doc-2, «Хранение»). Основной поток идёт в кольцевой буфер на 15 минут, субпоток пишется непрерывно в пределах общего бюджета, инцидент закрепляет сегменты от −60 с до +60 с после конца.

Сначала спайк: сравнить два пути на сервере по CPU и RAM. Первый — читать fMP4 из go2rtc (`/api/stream.mp4`, AAC из PCMA без FFmpeg в 1.11) и резать по ключевым кадрам в Rust. Второй — `ffmpeg -c:v copy -c:a aac -f segment`. Выбор и цифры записать в notes. Бюджет по умолчанию 25 ГБ, уточнить по замерам задачи камер.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Сегменты fMP4 по 2–4 с с init-сегментом, звук AAC, пишутся в локальную очередь и выгружаются в S3-совместимый бакет по ключам `<камера>/<поток>/<дата>/…`, после выгрузки удаляются с диска
- [x] #2 Индекс в SQLite: начало, конец, байты, SHA-256 и цепочка хешей по камере
- [x] #3 Бюджет — в бакете, по умолчанию 30 ГБ (настраивается): сначала удаляются старые незакреплённые сегменты, закреплённые хранятся 90 дней (настраивается)
- [x] #4 Экспорт клипа за отрезок: MP4 с faststart без перекодирования видео, не больше 50 МБ (иначе берётся субпоток)
- [x] #5 Обрыв потока не теряет уже записанное, после возврата запись продолжается в новый сегмент
- [x] #6 CPU, RAM и ГБ в час записи двух камер замерены на сервере и записаны в doc-2
- [x] #7 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [x] #8 Лёгкий smoke в CI, не дольше 3 минут: образ стартует с go2rtc и тестовой камерой (ffmpeg testsrc со звуком), `/health` отвечает, после постановки на охрану появляется первый сегмент, база прошлого релиза открывается новой версией (перенесено из TASK-2)
- [x] #9 Хранилище недоступно: очередь на диске растёт до потолка из конфига, затем теряет самые старые незакреплённые сегменты, владелец получает тревогу, после возврата выгрузка догоняет сама
- [x] #10 Работает с R2 и любым S3-совместимым хранилищем: endpoint, бакет, регион и ключи — из конфига или окружения, проверено на R2
- [x] #11 По SIGTERM текущие сегменты дописываются и выгружаются или остаются в очереди, сервис выходит за 10 с (перенесено из TASK-7 #7)
- [x] #12 API клипов для веба: список и выдача клипа только вошедшим (перенесено из TASK-15 #3)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Спайк на сервере: fMP4 из go2rtc (/api/stream.mp4) против ffmpeg -c:v copy -c:a aac -f hls (fmp4), 4 потока по 5 минут, CPU, RAM, байты. Выбор и цифры — в notes и doc-2.
2. shared: разбор fMP4 по ключевым кадрам (shared/lib/fmp4.rs), поток MP4 из go2rtc (go2rtc.rs), get/put в бакете (bucket.rs), порт перепаковки FFmpeg для клипов (remux.rs), сигнал «охрана включена» в StreamControl.
3. entities/segment: модель, DAL своей таблицы, миграция с init_path и uploaded_at.
4. features/record_video: задание тянет потоки в охране, режет сегменты 2–4 с, действие пишет сегмент в очередь, SHA-256 и цепочку хешей в индекс. Обрыв закрывает текущий сегмент, после возврата — новый.
5. features/store_recordings: выгрузка очереди в бакет по ключам <камера>/<поток>/<дата>/…, потолок очереди, тревога о недоступном хранилище и её снятие, кольцевой буфер основного потока, бюджет бакета, срок закреплённых.
6. features/pin_recordings (/local), list_recordings (/api и /local), export_clip (/api, MP4 faststart без перекодирования, ≤ 50 МБ, иначе субпоток).
7. SIGTERM: текущие сегменты дописываются, последняя выгрузка в пределах 10 с, остальное остаётся в очереди.
8. Проверка вживую: MinIO в Docker на Маке и камеры через go2rtc; обрыв потока, недоступное хранилище, SIGTERM. R2 — когда будут бакет и ключи.
9. CI: job smoke (go2rtc + testsrc со звуком + MinIO, /health, охрана, первый сегмент, база прошлого релиза).
10. Замер CPU, RAM, ГБ в час на сервере — в doc-2. Вики: страница записи и хранилища. faa-review, CHANGELOG.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-19: владелец решил хранить видео не на диске сервера, а в S3 (decision-19): критерии #1 и #3 переписаны, добавлены очередь при недоступном хранилище и совместимость с S3.

Из TASK-15 (2026-12-20): веб-API ждёт клипы — добавить маршрут под /api/ (за сессией, см. features/take_snapshot как образец) и закрыть часть критерия #3 TASK-15.

Спайк 2026-12-20, 00:31–00:42 UTC (ночь, 01:31 по местному), сервер, throwaway-контейнеры в сетевом пространстве wg стека, по 300 с на четыре потока (cam-1, cam-1-sub, cam-2, cam-2-sub). docker stats каждые ~15 с, CPU — % одного ядра.
- A, fMP4 из go2rtc (GET /api/stream.mp4?src=<поток>, curl в файл): go2rtc 5,6–11,3 %, в среднем 8,1 %, RAM 11–12 МиБ. Сам curl — 1,2–1,7 %, 6–9 МиБ. На выходе H.264 + AAC 8 кГц: go2rtc 1.11 сам кодирует PCMA в AAC без FFmpeg (ffprobe). Каждый кадр — свой moof+mdat, ключевой кадр видно по default_sample_flags в tfhd (0x2000000 — sync, 0x1010000 — нет).
- B, FFmpeg 9.1 (mwader/static-ffmpeg:9.1) из RTSP go2rtc: -c:v copy -c:a aac -f hls -hls_segment_type fmp4 -hls_time 2: go2rtc 4,9–7,7 %, в среднем 6,3 %, четыре FFmpeg по 1,8–3,3 %, вместе около 10 %, RAM 4 × 7,5–9,5 МиБ. Сегменты: основной поток ровно по 2,0 с (150 за 300 с), субпоток — 139 за 300 с, в среднем 2,16 с.
- Итого A ≈ 9,5 % ядра и ≈ 20 МиБ против B ≈ 16 % и ≈ 45 МиБ, плюс B — это четыре внешних процесса, которыми надо управлять. Выбран A: Rust читает fMP4 из go2rtc и режет по ключевым кадрам. FFmpeg остаётся только для экспорта клипа (перепаковка с faststart).
- Байты за 300 с (A): cam-1 42,5 МБ, cam-2 42,0 МБ, cam-1-sub 11,2 МБ, cam-2-sub 6,1 МБ: основной поток 0,51 ГБ/ч на камеру, субпоток 0,07–0,13 ГБ/ч, обе камеры с обоими потоками — 1,22 ГБ/ч. B дал столько же (cam-1 43,5 МБ).
- После замера контейнеры удалены, каталог /tmp/sentinela-spike-9 и образ mwader/static-ffmpeg:9.1 удалены, стек не трогал.

Реализация (2026-12-20):
- shared/lib/fmp4.rs режет поток go2rtc по ключевым кадрам (сегмент кончается на первом ключевом кадре не раньше 1,8 с: основной поток — ровно 2 с, субпоток — 2–3 с). go2rtc.rs: Mp4 через /api/stream.mp4 (отдельный клиент без общего таймаута, 10 с тишины — обрыв). bucket.rs: get и 3 повтора за 20 с вместо 10 за 180 с. remux.rs: FFmpeg -c copy -movflags +faststart для клипа. StreamControl::guarded() — сигнал «охрана включена» для записи.
- entities/segment: модель, DAL (create, find_by_path, set_uploaded, delete), миграция 2026-12-20-segments-upload (init_path, uploaded_at).
- features: record_video (задание + действие, файл в очередь, затем строка с SHA-256 и prev_sha256 камеры), store_recordings (выгрузка, потолок очереди, кольцевой буфер, бюджет, тревога и отбой «storage»), pin_recordings (/local/recordings/pin, ±60 с, incident_retention_days), list_recordings (/api/recordings и /local/recordings), export_clip (/api/cameras/{name}/clip, ≤ 50 МБ, иначе субпоток, проверка SHA-256 каждого сегмента).
- app: при SIGTERM запись закрывает сегменты (до 3 с), последняя выгрузка — до 8,5 с от сигнала, параллельно с остановкой HTTP.
- Конфиг не менялся: storage.budget_gb, incident_retention_days, upload_queue_gb и recording.buffer_minutes уже были.
- Находка, отдельный коммит: уведомление без канала нигде не появлялось, хотя лог обещал «reach only the log» — теперь пишется в лог.

Проверка на Маке (go2rtc 1.11.0 с ffmpeg testsrc + sine в PCMA, RustFS 1.1.0 вместо MinIO: образов minio/minio на Docker Hub больше нет):
- Сегменты по 2,0 с (основной) и 2,2 с (суб), ключи test/main/2026-12-20/005400-594.m4s и test/main/init/<hash>.mp4, после выгрузки файл из очереди удаляется.
- Цепочка: из 129 оставшихся строк у 127 prev_sha256 совпадает с sha256 предыдущей строки камеры (две — после удалённых бюджетом).
- Клип: без сессии — 401, с сессией — 200, video/mp4, H.264 + AAC, moov перед mdat (faststart). Основной поток с шумом шёл ~90 Мбит/с, 14 с не влезали в 50 МБ — клип взят из субпотока (X-Sentinela-Stream: sub), 15,5 с и 42 с.
- Обрыв: docker restart go2rtc — запись до 174400, «go2rtc's MP4 broke off», через 2 с новый сегмент с 175998, ничего не потеряно.
- Кольцевой буфер (buffer_minutes = 2): основной поток старше 2 минут удаляется из бакета, закреплённые (pin, 67 сегментов) остаются.
- Бюджет (budget_gb = 1): stored_bytes держится ≤ 1e9 (996 МБ, в бакете 996 206 140 байт), вытесняются старые незакреплённые, закреплённые остаются.
- Хранилище недоступно (docker stop RustFS, 150–200 с): очередь растёт до 0,1 ГБ, затем «The upload queue is full», вебхук получил «Recordings can't reach the storage», после docker start — «The bucket takes uploads again uploaded=151/111», вебхук — «The storage is back … Segments lost: 32», очередь пуста.
- SIGTERM при записи: 13 мс, 66 мс, 520 мс (с недоступным бакетом: 8 сегментов остались в очереди и ушли после старта). Старт в ARMED сразу пишет снова.
- scripts/smoke.sh на локальном образе (arm64): /health, первый сегмент в бакете, SIGTERM < 1 с. На Маке диск Docker заполнен (70 ГБ, 0 свободно, не мои тома и образы), поэтому локальный прогон — копия скрипта с tmpfs вместо тома. Шаг «база прошлого релиза» пропущен локально: тег v0.1.0-alpha.1 появился, его проверит CI.

Замер на сервере (01:36–01:46 UTC, 606 с, hallway и terrace с обоими потоками, бинарник x86_64 собран cargo-zigbuild, контейнеры в сетевом пространстве wg, выгрузка в временный RustFS): Sentinela 2,8 % ядра (1,4–5,8), 5–12 МиБ, go2rtc 7,9 % (5,1–10,5), 11–13 МиБ; 1,01 ГБ в час (hallway main 0,34, terrace main 0,51, sub 0,06 и 0,10). Стек в это время был DISARMED, preload до и после — {}. Временные контейнеры, каталог /tmp/sentinela-measure-9, образы rustfs и debian удалены. Цифры — в doc-2, «Запись».

Важно для других агентов: в окружении шелла Мака есть TELEGRAM_BOT_TOKEN (бот алертов платформы). Sentinela берёт его как telegram.bot_token и начинает getUpdates от имени чужого бота. Мой первый запуск так проработал ~40 с, дальше — только с env -u TELEGRAM_BOT_TOKEN -u TELEGRAM_CHAT_ID.

Осталось: #10 — проверка на R2 (нет бакета и ключей), #8 — job smoke написан и проверен локально, но не прогонялся в CI (ветка не запушена).

faa-review (2026-12-20) по диффу ветки: импорты только вниз (фичи — entities и shared, entities/segment — shared), фича в фичу не импортируется; обработчики только разбирают запрос, зовут действие и отвечают; DAL segment — create, find_by_path (уникальный ключ), set_uploaded, delete; каждый запрос с фильтром — в db/ своей фичи; всё собрано в app/container.rs. Нарушений нет. Замечание: record_video, store_recordings и export_clip работают с файлами очереди через tokio::fs прямо в действии, как уже делает snapshot_database. Unit-тестов нет по правилу проекта.

2026-12-20, после слияния в main и релиза 0.1.0-alpha.2: CI на 0ab9bf8 зелёный, job smoke — шаг теста 23 с (сборка образа отдельно, около 6 мин): база v0.1.0-alpha.1 открылась новой сборкой, /health отвечает, первый сегмент в бакете, SIGTERM — 0 с. На сервере (R2, бакет sentinela-video) охрана 02:06–02:11 UTC: sentinela_recording_stored_bytes 57 656 128, очередь 0. Нагрузка вместе с детекцией TASK-11 (docker stats, 8 замеров по 30 с): sentinela 12,9–17,4 % одного ядра, 109–112 МиБ из 256; go2rtc 6,3–8,7 %, 12–14 МиБ.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Запись в охране: fMP4 прямо из go2rtc (AAC из PCMA делает go2rtc, FFmpeg только для клипов), сегменты 2–4 с основного потока и субпотока, выгрузка в S3-совместимый бакет, индекс в базе с SHA-256 и цепочкой хешей. Основной поток — 15 минут, субпоток — в пределах бюджета 30 ГБ, закреплённое — 90 дней. Очередь на диске при недоступном бакете с потолком и тревогой, догоняет сама; SIGTERM дописывает сегменты; API записей и клипов MP4 до 50 МБ. Спайк на сервере: go2rtc fMP4 9,5 % ядра и 20 МиБ против FFmpeg 16 % и 45 МиБ; две камеры пишут 1,01 ГБ в час. Проверено локально на RustFS и вживую на R2 в 0.1.0-alpha.2, smoke в CI проходит. Ограничение для TASK-13: закрепление держит только уже записанные сегменты, инцидент должен закреплять ещё раз при закрытии.
<!-- SECTION:FINAL_SUMMARY:END -->
