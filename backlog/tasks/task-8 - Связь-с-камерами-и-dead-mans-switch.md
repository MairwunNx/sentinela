---
id: TASK-8
title: Связь с камерами и dead man's switch
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-20T00:21:20Z'
field_updated_at:
  status: '2026-12-20T00:21:20.426Z'
  assignee: '2026-12-19T23:31:31.368Z'
  content: '2026-12-20T00:21:20.426Z'
labels:
  - core
  - network
milestone: m-0
dependencies:
  - TASK-6
  - TASK-7
  - TASK-32
documentation:
  - doc-2
decisions:
  - decision-4
  - decision-6
modified_files:
  - CHANGELOG.md
  - Cargo.toml
  - Cargo.lock
  - deploy/compose.yaml
  - sentinela.example.toml
  - sentinela.schema.json
  - src/app/container.rs
  - src/app/mod.rs
  - src/entities/camera/model.rs
  - src/entities/event/dal.rs
  - src/entities/event/model.rs
  - src/entities/link/mod.rs
  - src/entities/link/model.rs
  - src/entities/link/board.rs
  - src/entities/link/lib/watch.rs
  - src/features/arm/action.rs
  - src/features/arm/api.rs
  - src/features/check_link/action.rs
  - src/features/check_link/job.rs
  - src/features/check_link/db/outages.rs
  - src/features/send_heartbeat/action.rs
  - src/features/send_heartbeat/job.rs
  - src/features/report_event/action.rs
  - src/shared/infra/config/model.rs
  - src/shared/infra/config/mod.rs
  - src/shared/infra/events.rs
  - src/shared/infra/metrics.rs
  - src/shared/infra/go2rtc.rs
  - src/shared/infra/heartbeat.rs
  - src/shared/infra/probe.rs
  - src/shared/infra/streams.rs
priority: high
type: feature
ordinal: 3100
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
  - at: '2026-12-19T23:31:31Z'
    from: To Do
    status: In Progress
  - at: '2026-12-19T23:48:41Z'
    checked: {ac: [2, 3, 4, 5, 6, 7, 9]}
  - at: '2026-12-20T00:13:36Z'
    checked: {ac: [8]}
  - at: '2026-12-20T00:17:04Z'
    checked: {ac: [2]}
  - at: '2026-12-20T00:21:09Z'
    checked: {ac: [9]}
  - at: '2026-12-20T00:21:20Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Без ИБП отключение щитка гасит камеры и роутер одновременно. Последние кадры к этому моменту уже на сервере (задача записи), а сервис должен сразу сказать об обрыве. Различить свет, оптику и глушилку Wi-Fi нельзя, поэтому в охране любой полный обрыв — тревога.

Сервис управляет потоками через API go2rtc: в `ARMING` и `ARMED` открывает их, в `DISARMED` закрывает всех потребителей, и камеры не стримят.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 В охране пропали все камеры (и роутер, если `link.router` задан) больше чем на 30 с — событие CRITICAL «нет связи или питания», одна камера — событие высокой важности
- [x] #2 Возврат связи — событие с длительностью обрыва
- [x] #3 Постановка на охрану с выключенной камерой предупреждает и всё равно ставит, если я подтвердил
- [x] #4 Необязательный исходящий пинг на URL из конфига (для healthchecks-подобных сервисов) каждые N секунд, пока сервис жив
- [x] #5 Состояние связи видно в `/metrics`
- [x] #6 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [x] #7 После перезапуска сервиса в `ARMED` потоки поднимаются сразу (перенесено из TASK-7 #3: ядро уже сохраняет режим и вызывает подъём потоков)
- [x] #8 Собственный перезапуск сервиса (метка штатной остановки из ядра) не поднимает dead man's switch (перенесено из TASK-7 #7)
- [x] #9 Каждые 10 с: время последнего кадра и пакета звука по каждой камере и TCP-проверка 554. Роутер не проверяем: его конфиг ведёт sing-box, записи в него вручную запрещены, полный обрыв определяется только по камерам (ответ на Q2)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Конфиг: раздел [link] — адрес API go2rtc, период проверки (10 с), порог обрыва (30 с), адрес роутера в туннеле, URL и период исходящего пинга. Пример, схема и страница Configuration в вики.
2. shared/infra: клиент API go2rtc (preload и статистика пакетов по потокам), драйвер потоков Go2rtcStreams вместо NoStreams (сверяет preload с режимом), проверки TCP и ICMP без привилегий, исходящий пинг, общие gauge в Metrics. Важность и подробность у Event, миграция колонок events.
3. entities/link: модель цели (камера, роутер), чистая логика обрыва и возврата (30 с, CRITICAL при полном обрыве, высокая важность для одной камеры, длительность при возврате), хранилище состояния в памяти. Начатые обрывы — в service_state, чтобы перезапуск не давал ложных событий.
4. features/check_link: действие и job каждые 10 с: сверить потоки с режимом, снять пробы, обновить состояние и метрики, события — в шину.
5. features/send_heartbeat: действие и job, GET на URL из конфига каждые N секунд.
6. arm: при выключенной камере 409 с предупреждением, ?confirm=true ставит всё равно, в журнале — какие камеры были без связи.
7. deploy/compose.yaml: sentinela в сетевом пространстве wg, чтобы видеть камеры и роутер через туннель.
8. Проверка вживую: камеры из домашней сети (TCP 554), роутер (ICMP), go2rtc сервера только на чтение, cargo run + curl /metrics, /local/arm, перезапуск в ARMED. CHANGELOG, вики, faa-review.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Сделано:
- Порт потоков — драйвер go2rtc через preload (`Go2rtcStreams` вместо `NoStreams`): `ARMING`/`ARMED` открывают `<камера>` и `<камера>-sub`, `DISARMED` закрывает, штатная остановка для перезапуска потоки не трогает. Каждая проверка сверяет preload с режимом.
- `features/check_link`: каждые `link.check_seconds` (10 с) — счётчики пакетов видео и звука из `/api/streams`, TCP 554 каждой камеры, ping роутера (ICMP DGRAM без root). Логика обрыва — `entities/link` (`follow`): камера молчит `lost_seconds` (30 с) — событие `offline` важности high, все камеры и роутер — одно событие critical «No link or no power at home», возврат — `online` с длительностью. Обрыв кончается только по доказательству (порт отвечает и пришёл новый кадр), начатые обрывы лежат в `service_state` (`link_outage:…`), поэтому перезапуск не даёт ни второго события, ни ложного возврата.
- У `Event` появились `severity` и `detail`, в `events` — колонки (миграция `2026-12-20-events-severity`, обнуляемые).
- `POST /local/arm` при камере с закрытым RTSP-портом отвечает 409 «no link to …», `?confirm=true` ставит, в журнале «confirmed without …».
- `features/send_heartbeat`: GET на `link.heartbeat_url` (`HEARTBEAT_URL`) каждые `heartbeat_seconds`.
- `/metrics`: `sentinela_camera_up`, `sentinela_camera_rtsp_up`, `sentinela_camera_frame_age_seconds`, `sentinela_camera_sound_age_seconds`, `sentinela_router_up`, `sentinela_link_lost`, `sentinela_heartbeat_up`.
- `deploy/compose.yaml`: sentinela в сетевом пространстве wg (иначе не видит камеры и роутер), порт 8080 публикует wg.

Проверка 2026-12-20, cargo run на Маке в домашней сети, go2rtc — свой мок API по исходникам go2rtc 1.11.0 (`/api/preload`, `/api/streams`, PUT отвечает 500 как при конфиге только для чтения):
- Живые камеры: TCP 554 обеих — 1 в `sentinela_camera_rtsp_up`. Роутер по LAN-адресу: ping отвечает, `sentinela_router_up 1`.
- Arm при выключенной третьей (локальный порт закрыт): 409 «no link to cam-3: confirm to arm without it», с `?confirm=true` — ARMED, в журнале «confirmed without cam-3». После arm — PUT preload всех пяти потоков.
- Порт закрыт 30 с: offline high «Camera cam-3 is lost for 39 s: its RTSP port doesn't answer», возврат — online «Camera cam-3 is back after 1 min 9 s». Кадры остановлены: offline high «no frame came», затем SIGTERM и старт в ARMED посреди обрыва: нового offline и ложного возврата нет, после возврата кадров — «Camera cam-2 is back after 1 min 20 s».
- Отдельный экземпляр (check 5 с, lost 15 с): роутер молчит — offline high, затем обе камеры — одно critical «No link or no power at home: every camera and the router are silent for 19 s», `sentinela_link_lost 1`, части записаны молча. Камеры вернулись — «The link home is back after 29 s».
- Свежий go2rtc без preload и старт в ARMED: PUT всех потоков в ту же секунду, событий нет. Disarm — DELETE всех потоков.
- Heartbeat: GET на мок каждые 10 с, `sentinela_heartbeat_up 1`.
- Настоящий go2rtc сервера только на чтение (SSH-туннель к API, режим DISARMED, preload пуст — запросов на запись не было): `/api/preload` и `/api/streams` разобраны без ошибок, после — `{}` в preload.

Не проверено вживую: PUT и DELETE preload в настоящем go2rtc (запуск go2rtc на Маке заблокирован автопроверкой, писать в go2rtc сервера без согласия нельзя), TCP 554 и ping через сам туннель (sentinela ещё не в стеке, ACL роутера не пускает ICMP).

Адрес go2rtc взят из `[go2rtc] url` (та же структура и проверка, что в TASK-15), а не из своего `link.go2rtc_url`: при слиянии веток одна настройка. Без него потоки не открываются, проверяются только порты камер (предупреждение при старте). Проверено повторно на моке: arm — 5 PUT, disarm — 5 DELETE.

Исправление после слияния с TASK-27 (2026-12-20): события Offline и Online из check_link доходили только до handle_event, а тот строит уведомление лишь для вторжения — dead man's switch молчал. Теперь check_link сам отдаёт уведомление в Outbox как шаг своего действия (FAA: побочный эффект через порт, handle_event не трогается, код доставки общий — deliver_notification).
- Маппинг: high → Warning (в модели Notification нет high, Warning — «камера замолчала»), critical → Critical, возврат — Info с длительностью обрыва. Тексты на en, es, ru, длительность тоже локализована («12 с»).
- Ключ инцидента link:<цель>:<начало обрыва>, возврат идёт с closes = true: Telegram закрывает сообщение об обрыве, вебхук получает событие close. Notice получил поле since.
- Пауза глушит потерю камеры и роутера, но не полный обрыв (цель Home) и его возврат: дом, замолчавший целиком, может значить, что вор обесточил квартиру, и других сигналов не будет. Пауза — от ложных тревог детекторов, связь к ним не относится.
- Вне охраны — только лог, как было (check_link не строит обрывов в DISARMED).
- Текст полного обрыва без роутера — «Every camera has been silent…», с роутером — «Every camera and the router…».
- Проверено cargo run (конфиг в scratchpad, check 2 с, lost 10 с, cam-a = 192.0.2.10, cam-b и cam-c — локальные TCP-слушатели, вебхук на локальный приёмник): DISARMED 16 с и после disarm — ни одного POST. ARMED: warning «Camera cam-a is lost», после остановки cam-b и cam-c — critical «No link to the home», после возврата — close/info «The link to the home is back… after 16 s» с тем же ключом. Под паузой 30 мин: потеря и возврат cam-c — только в логе («Notifications are paused»), полный обрыв и возврат — дошли. Второй прогон с language = "ru": «Камера cam-a пропала», «Нет связи с домом / Все камеры молчат уже 12 с…», «Связь с домом вернулась».
- Telegram в этом прогоне не проверен: бинарник на Маке не смог открыть TCP к api.telegram.org (таймаут connect 11 с и в getUpdates, и в sendMessage), хотя curl из той же оболочки доходит. Похоже на ограничение среды запуска, а не на код — проверить в стеке.

Проверка вживую 2026-12-20, 00:09–00:13 UTC (ответ на Q1 — «поднять»): настоящий go2rtc — образ alexxit/go2rtc:1.11.0 в Docker Desktop на Маке, потоки как в deploy/compose.yaml (cam-1, cam-1-sub, cam-2, cam-2-sub), конфиг смонтирован только для чтения, как в стеке. Виртуальная машина Docker Desktop не видит домашнюю сеть (dial tcp …:554: i/o timeout, и с --network host тоже), поэтому go2rtc ходил к камерам через TCP-реле на Маке (127.0.0.1:15541 и 15542 → 554 камер), RTSP шёл по TCP без изменений. cargo run с go2rtc.url на этот go2rtc, check 5 с, lost 15 с, exit delay 20 с.
- arm → ARMING: «Streams start», PUT preload всех четырёх потоков. go2rtc отвечает 500 «read-only file system» (пишет конфиг после открытия), поток при этом открыт — sentinela это учитывает. В /api/preload — четыре потребителя preload с видео H.264 (2304×1296 и 1280×720) и звуком pcm_alaw 8 кГц.
- Счётчики пакетов растут: cam-1 видео 1290 → 2605, звук 137 → 281 за 10 с, cam-2 1262 → 2573 и 136 → 280. sentinela_camera_frame_age_seconds — 0 у обеих.
- Найдена и исправлена ошибка: go2rtc 1.11 называет кодеки по FFmpeg (pcm_alaw, h264) и пишет codec_type, а разбор знал только PCMA/H264 — звук не считался, sentinela_camera_sound_age_seconds оставался NaN. Теперь тип берётся из codec_type: после исправления sound_age 0 у обеих камер.
- Штатная остановка (SIGTERM) в ARMED — «Streams stay open over the restart», preload остался. Затем go2rtc перезапущен (preload пуст), sentinela запущена в ARMED: «Guard resumed mode=ARMED», «Streams start» в ту же миллисекунду, при первом опросе (не позже 4 с после старта) в preload все четыре потока, через 12 с frame_age и sound_age — 0. Критерий #8 доказан.
- disarm → «Streams stop», /api/preload — {}, у потоков нет продюсеров.
- Пока камеры были недоступны из Docker, сработал настоящий dead man's switch: «No link or no power at home: every camera is silent for 20 s» (critical), затем «The link home is back after 34 s» — уведомления ушли владельцу в Telegram.
- Не проверено: TCP 554 через сам туннель (нужна sentinela в стеке, TASK-3/TASK-14).

Роутер (ответ на Q2 — «б», 2026-12-20): роутер не проверяем, полный обрыв определяется только по камерам. Записи в роутер вручную запрещены — его конфиг ведёт sing-box. В sentinela.example.toml `link.router` закомментирован с пояснением, в стеке он не задан. Код не менялся: без `link.router` проверяются только камеры (полный обрыв «every camera is silent» проверен вживую в этот же день, см. выше). Критерий #1 переписан, #2 уточнён. Вики: Configuration и Guard.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Связь с домом под охраной: в ARMING/ARMED потоки камер открываются через preload go2rtc (`go2rtc.url`), в DISARMED закрываются, после перезапуска в ARMED поднимаются сразу. Каждые 10 с `check_link` читает счётчики кадров и звука и TCP 554 камер, `entities/link` решает: одна камера молчит 30 с — предупреждение, все камеры — CRITICAL «нет связи или питания», возврат — с длительностью обрыва. В охране это уходит уведомлением во все каналы, пауза не глушит полный обрыв. Обрывы хранятся в `service_state`, поэтому собственный перезапуск не даёт ни повторной тревоги, ни ложного возврата. Постановка с недоступной камерой — 409, `?confirm=true` ставит. Heartbeat на `HEARTBEAT_URL`, состояние связи в `/metrics`.

Проверено `cargo run` с живыми камерами и настоящим go2rtc 1.11.0 в Docker на Маке: preload четырёх потоков, рост пакетов, свежие кадр и звук, снятие preload, подъём после перезапуска. Роутер не проверяем (ответ на Q2). Проверка через сам туннель перенесена в TASK-14, кнопка подтверждения постановки в боте — в TASK-10.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-19T23:48:41Z by @claude

> Проверить go2rtc и туннель вживую — нужно ваше согласие на одно из: (а) запустить на Маке закреплённый образ alexxit/go2rtc:1.11.0 против камер (автопроверка заблокировала запуск скачанного бинарника) — рекомендую; (б) вызвать PUT и DELETE /api/preload в go2rtc на сервере (камеры начнут стримить на сервер на минуту); (в) отложить до выкладки sentinela в стек (TASK-3).

Answered 2026-12-20T00:13:36Z by @MairwunNx

> а) — поднять alexxit/go2rtc:1.11.0 на Маке против камер. Сделано 2026-12-20, результаты в notes.

### Q2

Asked 2026-12-19T23:48:41Z by @claude

> Ping роутера в туннеле: ACL _WEBADMIN_Wireguard0 пускает только TCP 554 и 2020. Нужна запись в роутер — правило permit icmp от 10.77.0.1 к 10.77.0.2 перед deny. Варианты: (а) добавить правило — рекомендую, иначе критерий «доступность роутера» не работает; (б) не проверять роутер (link.router пустой), полный обрыв — по одним камерам.

Answered 2026-12-20T00:17:04Z by @MairwunNx

> б) — роутер не проверяем, полный обрыв определяется только по камерам. Записи в роутер вручную нельзя: его конфиг ведёт sing-box.
<!-- SECTION:QUESTIONS:END -->
