---
id: TASK-5
title: 'Туннель: сторона сервера'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-19T22:04:09Z'
field_updated_at:
  status: '2026-12-19T22:00:13.214Z'
  assignee: '2026-12-19T20:09:55.684Z'
  content: '2026-12-19T22:04:09.375Z'
labels:
  - network
  - infra
milestone: m-0
dependencies: []
references:
  - <infra>/docs/add-a-project.md
  - <infra>/hosts/<server>/host.toml
documentation:
  - doc-2
decisions:
  - decision-5
  - decision-4
  - decision-17
modified_files:
  - deploy/compose.yaml
  - deploy/go2rtc.example.yaml
  - CHANGELOG.md
  - <infra>/hosts/<server>/host.toml
  - <infra>/scripts/provision.py
  - <infra>/scripts/platform.py
  - <infra>/stacks/sentinela/compose.yaml
  - <infra>/stacks/sentinela/go2rtc.yaml
  - <infra>/komodo/stacks.toml
  - <infra>/README.md
  - <infra>/secrets.toml
priority: high
type: task
ordinal: 1200
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
  - at: '2026-12-19T20:09:55Z'
    from: To Do
    status: In Progress
  - at: '2026-12-19T20:27:10Z'
    checked: {ac: [6]}
  - at: '2026-12-19T22:00:13Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Туннеля между домом и <server> нет. WireGuard и go2rtc живут в стеке `sentinela` в своём сетевом пространстве: домашнюю сеть видят только они, а `edge` и другие стеки — нет. UDP 51820 на <server> я разрешил открыть (2026-12-19).

В <infra>: порт в `hosts/<server>/host.toml` (`[firewall]`) и применение по README, ключ сервера в `secrets.toml`, `stacks/sentinela/compose.yaml` и стек в `komodo/stacks.toml`. Подсеть туннеля не должна пересекаться с домашней сетью и сетями Docker (например 10.77.0.0/30). Тот же compose без моей специфики ляжет примером в репозиторий sentinela, чтобы другие подняли стек одной командой.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 UDP 51820 открыт в `host.toml` и применён, SSH на 22 после этого работает
- [x] #2 Сервис `wg` в стеке поднимает интерфейс с ключом из `secrets.toml` (`SENTINELA_WG_PRIVATE_KEY`), у пира роутера `AllowedIPs` — только его адрес в туннеле и IP камер
- [x] #3 `go2rtc` 1.11.0 (тег проверен `docker manifest inspect`) работает в сетевом пространстве `wg`, его API и RTSP не опубликованы и не на `edge`
- [x] #4 Пароль Camera Account лежит в `secrets.toml` и доходит до go2rtc через Komodo, а не через git
- [x] #5 У каждого сервиса `mem_limit`, после деплоя проверены `free -m` и страница ops
- [x] #6 Пример `deploy/compose.yaml` и `deploy/go2rtc.example.yaml` в репозитории sentinela
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Проверить вживую: сети Docker на <server>, домашнюю подсеть (<router-notes>), модуль WireGuard, теги образов через `docker manifest inspect`.
2. Подсеть туннеля 10.77.0.0/24: сервер 10.77.0.1, роутер 10.77.0.2.
3. Ключ сервера и Camera Account сгенерировать сразу в secrets.toml, не печатая, затем `scripts/secrets.py local`.
4. UDP 51820 в host.toml, поддержка udp в `scripts/provision.py`, применить и проверить SSH вторым соединением.
5. stacks/sentinela/compose.yaml и go2rtc.yaml, стек в komodo/stacks.toml, строка в README инфраструктуры. Пробный запуск на сервере отдельным проектом без порта.
6. `platform.py --plan`: если пуш перезапустит существующий сервис, не пушить, а сообщить.
7. deploy/compose.yaml и deploy/go2rtc.example.yaml в sentinela со строкой в CHANGELOG.md.

8. (2026-12-19, новое требование) Камеры списком: одна переменная CAMERAS (имя=IP через запятую), из неё wg строит AllowedIPs пира (адрес роутера + /32 каждой камеры), go2rtc — по два потока на камеру. Недоступная камера роняет только свои потоки. То же в deploy/ sentinela, решение — в backlog decision.

9. Дождаться SENTINELA_TELEGRAM_BOT_TOKEN (TASK-28), закоммитить его и TELEGRAM_SESSION_STRING одним коммитом, --plan, пуш, деплой стека, логи, free -m, страница ops.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Проверено вживую 2026-12-19:
- Подсеть туннеля 10.77.0.0/24 не пересекается ни с домашней сетью, ни с сетями Docker на сервере (проверено `docker network inspect`, подробности — в CLAUDE.local.md).
- `docker manifest inspect` на сервере: alexxit/go2rtc:1.11.0 и linuxserver/wireguard:1.0.20260223-r0-ls134 существуют.
- Модуль wireguard на хосте не загружен заранее, но контейнер с NET_ADMIN создаёт wg0 сам.
- Пробный запуск `sentinela-smoke` на сервере (без опубликованного порта, с одноразовым ключом, затем удалён): wg0 поднимается с 10.77.0.1/24 и без пира, если ключа роутера нет. С пиром `allowed-ips` = 10.77.0.2/32 и адреса камер, маршруты к камерам идут через wg0. Входящие с wg0 — только ESTABLISHED,RELATED. go2rtc 1.11.0 в пространстве wg слушает :1984 и :8554, API отвечает со своей сети стека. Память: wg 1,2 МиБ из 32, go2rtc 3,2 МиБ из 256.
- Секреты в secrets.toml (не печатались): SENTINELA_WG_PRIVATE_KEY, SENTINELA_CAMERA_USER, SENTINELA_CAMERA_PASSWORD. `scripts/secrets.py local` выполнен. Публичный ключ сервера — в комментарии стека в komodo/stacks.toml.

Не сделано:
- Применение фаервола (`scripts/provision.py <server>`) заблокировал автоматический режим проверки: нужно согласие владельца. План: «open прежние порты, 51820/udp, icmp», DNS без изменений.
- Пуш инфраструктуры не сделан: `platform.py --plan` показывает «Would restart: komodo-core» (новые секреты меняют core.config.toml). Пять коммитов лежат локально.
- Ключ роутера (TASK-6) и адреса камер (камеры ещё не в Wi-Fi, TASK-4) не известны: WG_PEER_PUBLIC_KEY и CAMERA_*_HOST в stacks.toml пустые.
- Попутно исправлено: `scripts/platform.py` копировал локальный __pycache__ и из-за него перезапустил бы alerts.

Текст для вики (страница «Tunnel»), когда появится <wiki>:
Sentinela reaches your cameras through a WireGuard tunnel that your router opens to the server, so you open no port at home. `deploy/compose.yaml` runs WireGuard (`wg`) and go2rtc in one network namespace: only they see your home network. The server publishes one port, UDP 51820.
1. Generate the server's key with `wg genkey` and put it in `.env` as `WG_PRIVATE_KEY`. Give the server the tunnel address `WG_ADDRESS` (10.77.0.1/24 by default) from a subnet that neither your home network nor Docker uses.
2. Copy `deploy/go2rtc.example.yaml` to `go2rtc.yaml`. Set `CAMERA_USER`, `CAMERA_PASSWORD`, `CAMERA_1_HOST` and `CAMERA_2_HOST` in `.env`: the cameras' local RTSP account and addresses.
3. Configure your router as a WireGuard client of the server, then set `WG_PEER_PUBLIC_KEY` to its public key and `WG_PEER_ALLOWED_IPS` to its tunnel address and the cameras' addresses, nothing more.
4. Run `docker compose up -d`. Until the router's key is set, wg0 comes up without a peer.

2026-12-19: фаервол применён (provision.py <server>, согласие владельца — Q1). API хостера: в правилах <server> — прежние порты, 51820/udp и icmp, применён к серверу. Повторный --plan изменений фаервола не показывает. SSH новым соединением после применения: оба пользователя SSH входят.

2026-12-19, камеры списком (новое требование владельца, decision-17): CAMERA_1_HOST/CAMERA_2_HOST и WG_PEER_ALLOWED_IPS заменены одной переменной CAMERAS («имя=адрес» через запятую) и WG_PEER_ADDRESS. wg строит AllowedIPs = адрес роутера + /32 каждой камеры, go2rtc генерирует при старте /tmp/streams.yaml (два потока на камеру) и читает его вторым -config. Имена пока cam-1 и cam-2: какая камера прихожая, а какая терраса, ещё не известно (TASK-4), адреса — в komodo/stacks.toml и CLAUDE.local.md.
Пробный стек sentinela-smoke на сервере (без порта, одноразовые ключи, потом удалён):
- wg show allowed-ips: 10.77.0.2/32 и /32 обеих камер, маршруты к камерам через wg0.
- /api/streams: cam-1, cam-1-sub, cam-2, cam-2-sub, логин и пароль подставлены (маскируются ***), в ps пароля нет, /tmp/streams.yaml с правами 600 и без пароля.
- Независимость: в одном go2rtc недоступная камера даёт ошибку «no route to host» только на свой поток, соседний поток (ffmpeg:virtual) отдаёт кадр 35 КБ, API живо.
- CAMERAS пустой: go2rtc стартует без потоков. Ошибка в списке («Cam 2=x»): wg падает с «CAMERAS: bad name in Cam» и стек не поднимается — ошибку видно сразу.
- Два -config сливают streams: потоки из go2rtc.yaml и из CAMERAS видны вместе.
- Память: wg 1,2 МиБ из 32, go2rtc 3,4 МиБ из 256.
Коммит в <infra>: b5ea97b.

Текст для вики (страница «Tunnel», заменяет прежний):
Sentinela reaches your cameras through a WireGuard tunnel that your router opens to the server, so you open no port at home. `deploy/compose.yaml` runs WireGuard (`wg`) and go2rtc in one network namespace: only they see your home network. The server publishes one port, UDP 51820.
1. Generate the server's key with `wg genkey` and put it in `.env` as `WG_PRIVATE_KEY`. The server takes the tunnel address `WG_ADDRESS` (10.77.0.1/24 by default), the router `WG_PEER_ADDRESS` (10.77.0.2/32). Pick a subnet that neither your home network nor Docker uses.
2. Copy `deploy/go2rtc.example.yaml` to `go2rtc.yaml`. Set `CAMERA_USER` and `CAMERA_PASSWORD` in `.env`: the cameras' local RTSP account.
3. List your cameras in `CAMERAS` as name=address pairs: `CAMERAS=hallway=192.168.1.20,garden=192.168.1.21`. Each camera gets two streams, `hallway` and `hallway-sub`. The tunnel lets exactly these addresses through. To add or drop a camera, change the list and run `docker compose up -d` again. A camera that is off fails only its own streams.
4. A camera with RTSP paths other than Tapo's `stream1` and `stream2` goes into `go2rtc.yaml` under `streams:`, and its address into `CAMERAS` too.
5. Configure your router as a WireGuard client of the server, then set `WG_PEER_PUBLIC_KEY` to its public key.
6. Run `docker compose up -d`. Until the router's key is set, wg0 comes up without a peer.

2026-12-19, пуш и деплой (согласие владельца — Q2):
- <infra>: коммит 98f146f добавил ровно две строки secrets.toml — SENTINELA_TELEGRAM_BOT_TOKEN (TASK-28) и TELEGRAM_SESSION_STRING; остальные незакоммиченные правки владельца в secrets.toml не тронуты. scripts/secrets.py local выполнен. platform.py --plan: «Would restart: komodo-core». Пуш 104e2ff..98f146f, platform.yml (run 50544798058) зелёный: «Restarted: komodo-core», «Synced komodo/ from git», другие сервисы не перезапускались.
- scripts/komodo.py <server> deploy sentinela: «Deployed sentinela». sentinela-wg-1 Up (healthy), опубликован только 51820/udp; sentinela-go2rtc-1 Up. Лог wg: «No router key yet: wg0 has no peer», wg0 10.77.0.1/24, слушает 51820 — пира нет до TASK-6, как и ожидалось. go2rtc 1.11.0: потоки cam-1, cam-1-sub, cam-2, cam-2-sub, логин и пароль подставлены (***), CAMERA_USER и CAMERA_PASSWORD в контейнере заданы (проверено без печати значений), в git — только [[SENTINELA_CAMERA_PASSWORD]].
- Изоляция: wg только в сети sentinela_default; с edge API go2rtc не отвечает (curl по имени — таймаут), из сети стека отвечает.
- Память: docker stats — wg 1,2 МиБ из 32, go2rtc 3,0 МиБ из 256. free -m: used 11248 из 15613, available 4365, swap 4013 из 6143 (было так и до деплоя, основное — соседний сервис, 8,5 ГБ). Данные страницы ops из Prometheus: стек sentinela — 2 контейнера, 4 MB; MemAvailable 28 %. В Loki появился stack=sentinela.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Серверная сторона туннеля работает на <server>: фаервол открывает UDP 51820 (SSH проверен вторым соединением), стек sentinela в Komodo поднимает wg0 (10.77.0.1/24, ключ из secrets.toml, без пира до TASK-6) и go2rtc 1.11.0 в его сетевом пространстве, ничего, кроме 51820/udp, не опубликовано и не на edge. По новому требованию камеры заданы одним списком CAMERAS (decision-17): AllowedIPs пира — адрес роутера и /32 каждой камеры, по два потока на камеру, выключенная камера роняет только свои потоки (проверено пробным стеком). Пароль Camera Account идёт из secrets.toml через Komodo. Память: 4 МБ на стек, free -m и данные ops проверены. Пример deploy/ в sentinela повторяет схему с общими адресами. Дальше: TASK-6 — ключ роутера в WG_PEER_PUBLIC_KEY; переименовать cam-1/cam-2, когда TASK-4 определит, какая камера где; текст страницы вики «Tunnel» — в заметках, перенести, когда появится <wiki>.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-19T20:27:10Z by @claude

> Применить фаервол <server> (UDP 51820) командой `python3 -I scripts/provision.py <server>`? Автоматический режим заблокировал её. План: «open прежние порты, 51820/udp, icmp», DNS без изменений. Варианты: а) разрешить мне запустить — рекомендую; б) запустить самим.

Answered 2026-12-19T21:50:07Z by @user

> а) Разрешено: владелец разрешил мне запустить provision.py <server> (2026-12-19).

### Q2

Asked 2026-12-19T20:27:10Z by @claude

> Пушить пять коммитов инфраструктуры (de428b9…025af24)? `platform.py --plan`: «Would restart: komodo-core» — новые секреты попадают в core.config.toml, соседние сервисы и стеки не затронуты. Варианты: а) пушить сейчас, Komodo Core перезапустится на несколько секунд — рекомендую; б) отложить до TASK-6, когда будет ключ роутера и адреса камер.

Answered 2026-12-19T21:50:07Z by @user

> а) Пушить сейчас (владелец, 2026-12-19), затем задеплоить стек sentinela.
<!-- SECTION:QUESTIONS:END -->
