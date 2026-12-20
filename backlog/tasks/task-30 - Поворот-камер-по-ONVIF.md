---
id: TASK-30
title: Поворот камер по ONVIF
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T22:49:52Z'
updated_date: '2026-12-20T01:38:52Z'
field_updated_at:
  status: '2026-12-20T01:38:52.680Z'
  assignee: '2026-12-20T00:29:07.166Z'
  content: '2026-12-20T01:38:52.681Z'
labels:
  - cameras
milestone: m-0
dependencies:
  - TASK-8
  - TASK-29
documentation:
  - doc-2
decisions:
  - decision-4
modified_files:
  - src/shared/infra/onvif.rs
  - src/shared/infra/scene.rs
  - src/shared/infra/mod.rs
  - src/features/turn_camera/action.rs
  - src/features/turn_camera/api.rs
  - src/features/turn_camera/mod.rs
  - src/features/mod.rs
  - src/entities/camera/model.rs
  - src/shared/infra/config/model.rs
  - src/shared/infra/config/mod.rs
  - src/shared/lib/errors.rs
  - src/shared/lib/time.rs
  - src/app/container.rs
  - src/app/routes.rs
  - src/app/mod.rs
  - sentinela.schema.json
  - sentinela.example.toml
  - CHANGELOG.md
priority: high
type: feature
ordinal: 4300
workflow_history:
  - at: '2026-12-19T22:49:52Z'
    status: To Do
  - at: '2026-12-20T00:29:07Z'
    from: To Do
    status: In Progress
  - at: '2026-12-20T00:39:57Z'
    checked: {ac: [1, 5, 6]}
  - at: '2026-12-20T01:18:08Z'
    checked: {ac: [4]}
  - at: '2026-12-20T01:38:52Z'
    from: In Progress
    status: Done
    checked: {ac: [2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Владелец хочет поворачивать камеры из браузера и из Telegram: влево, вправо, вверх, вниз, глядя на живое видео. Tapo C210 поворачивается по ONVIF (порт 2020): TASK-4 проверил `ContinuousMove` на обеих камерах 2026-12-19, камера вернулась на место. Пресеты по ONVIF у Tapo не работают (doc-2), поэтому только движение.

Это бэкенд и API. Кнопки в боте и в вебе — в TASK-10 и TASK-16.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 В конфиге у камеры флаг `ptz` (у профиля `tapo` по умолчанию включён), камера без поворота не показывает кнопок
- [x] #2 API: шаг в одну из четырёх сторон, движение, пока кнопка зажата (с остановкой по таймауту, если отпускание не пришло), и стоп; работает через туннель
- [x] #3 В охране поворот не ломает детекцию: маски зон и фон детектора движения сбрасываются после поворота, ложной тревоги от самого поворота нет
- [x] #4 Недоступная камера или ошибка ONVIF дают понятный ответ, а не зависший запрос
- [x] #5 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
- [x] #6 Поворачивать может только admin, каждый поворот пишется в журнал с источником и пользователем (веб проверен, бот — TASK-10)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Вживую разобрать ONVIF PTZ Tapo C210: узлы, пространства, RelativeMove, ContinuousMove с Timeout, направления по кадрам.
2. Порт shared/infra/onvif.rs: WS-Security digest (SHA-1 из aws-lc-rs, без новых крейтов), GetCapabilities → адрес PTZ и Media, GetProfiles → профиль, ContinuousMove с Timeout, Stop; таймауты запросов, понятные ошибки.
3. shared/infra/scene.rs по общему контракту с TASK-11, один экземпляр в container.rs.
4. Камера: адрес ONVIF (порт onvif_port, у tapo 2020, у generic 80) и учётная запись в entities/camera; конфиг, схема, пример.
5. Фича turn_camera: шаг, движение с продлением и остановкой по таймауту, стоп; только admin; журнал с источником и пользователем; SceneChanges.changed после шага, движения и стопа. Ошибка ONVIF — 503 с текстом.
6. Маршруты POST /api/cameras/{name}/turn/{step,move,stop}.
7. Проверка: cargo run с отдельной базой, сессия admin и viewer, curl на обе камеры, GetStatus до и после, возврат в исходное положение; недоступная камера.
8. Вики (Web, Configuration), CHANGELOG, faa-review, fmt и clippy.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-20, проверка с Мака напрямую (Wi-Fi), `cargo run` на :8093, отдельная SQLite, сессии admin и viewer вставлены в базу.

- ONVIF вживую: Relative +x = камера влево, Continuous +x = вправо, +y = вверх (кадры stream2). `Timeout` в ContinuousMove — только целые секунды (`PT2.5S` → 500). Подробности — doc-2, «Камеры».
- Шаг (скорость 0,3, 1,2 с): cam-2 GetStatus (−0,011552; −0,571451) → right (−0,080927) → left (−0,011810); up −0,389547 → down −0,563878. cam-1 (0,047064; −0,285725) → right −0,026488 → left 0,042410. Ответ 204 за 1,24–1,39 с.
- Движение с повтором каждые 0,5 с 3 с, затем stop: cam-2 −0,0118 → −0,2139 → обратно −0,0087; запросы 11–130 мс; в журнал — одна запись на движение, а не на повтор.
- Без отпускания: один move right — камера встала через ~1,5 с (GetStatus −0,0528 → −0,0930 и дальше не менялся), в логе «No release came for the turn: stopped».
- Ошибки: viewer — 403; generic без ptz — 409 «doesn't turn»; выключенная — 409; нет камеры — 404; нет direction — 400; плохой direction — 422 от axum с перечнем; неизвестный адрес в сети и 10.255.255.1 — 503 «no connection to …:2020» за 3,0 с; закрытый порт — 503 за 40 мс; неверный пароль — 503 «it refused the account» за 30 мс, камера не сдвинулась.
- SceneChanges.changed приходит после шага (дважды: старт и стоп), каждого move и stop, и после остановки по таймауту: debug-лог «The camera's view changed» в app. Подписку детектора (сброс фона и масок) делает TASK-11, связку проверит координатор после слияния.
- Журнал: `audit` action=turn, actor=web, detail «cam-2 right move, user 1001». Источник «бот» — тот же параметр Actor, кнопки бота подключит TASK-10.
- Обе камеры возвращены в исходное положение и сверены по GetStatus: cam-2 (−0,011552; −0,571451) ровно, cam-1 0,047072 против 0,047064 (−0,285725 без изменений).
- Через туннель не проверено: нужен деплой (TASK-14). Порт 2020 к камерам ACL роутера уже пропускает (doc-2, Tunnel в вики), sentinela в стеке живёт в namespace wg. После деплоя: шаг на каждую камеру через /api/cameras/{name}/turn/step и GetStatus до и после.
- faa-review: без замечаний (импорты только вниз, действие одно, порт ONVIF в shared/infra, журнал через DAL audit).

2026-12-20, владелец: скорость движения при зажатой кнопке оставить 0,3 (около 10° в секунду) — плавно, и в обе стороны камера проходит одинаковый угол. Камеры переименованы: cam-1 → terrace, cam-2 → hallway (делает TASK-14 в CAMERAS стека).

2026-12-20, после слияния с TASK-11 в main, проверка с Мака: охрана (ARMED), шаг cam-2 влево и через 10 с вправо через /api — оба 204, после каждого шага и автоматической остановки детектор пишет «The view changed: the motion detector learns it anew», событий Motion с cam-2 нет. Находка: шаг влево и шаг вправо несимметричны — pan −0,011616 → −0,016318 (около 0,85°). Камеру вернул ContinuousMove вручную: −0,011495. В ContinuousMove положительная скорость по pan уменьшает значение GetStatus.

2026-12-20, через туннель после деплоя TASK-14 (@claude): sentinela 0.1.0-alpha.1 на сервере, вход как admin, POST https://sec.mairwunnx.com/api/cameras/{name}/turn/step через Cloudflare → sentinela в пространстве wg → ONVIF :2020 камеры. GetStatus — с Мака по домашней сети. terrace (бывшая cam-1): 0,047072 → right 204 за 1,82 с → −0,026723 → left 204 за 1,68 с → 0,046724, наклон −0,285725 без изменений. hallway (бывшая cam-2): −0,011552 → right 204 за 1,88 с → −0,084409 → left 204 за 1,63 с → −0,011616, наклон −0,571451 без изменений. Обе камеры на месте с точностью до 0,0004. В журнале — четыре «Camera turned». Критерий #2 «работает через туннель» подтверждён.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Поворот камер по ONVIF: порт shared/infra/onvif (WS-Security digest, ContinuousMove и Stop), фича turn_camera, маршруты POST /api/cameras/{name}/turn/{step|move|stop}. Шаг около 12° по горизонтали и 10° по вертикали, движение 1,5 с без повтора, затем стоп по таймеру, скорость 0,3 (решение владельца). Только admin, каждый поворот в журнале. После поворота SceneChanges сбрасывает фон детектора движения. Проверено: с Мака на обеих камерах, через оба туннеля на сервере (TASK-14), в охране без ложных Motion (связка с TASK-11), недоступная камера — 503 за 3 с. Находка: шаг влево и вправо несимметричны примерно на 0,85°. Кнопки и источник «бот» — TASK-10, кнопки в вебе — TASK-16.
<!-- SECTION:FINAL_SUMMARY:END -->
