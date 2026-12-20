---
id: TASK-14
title: Стек в инфраструктуре и сторож сторожа
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-20T02:11:54Z'
field_updated_at:
  status: '2026-12-20T02:11:54.804Z'
  assignee: '2026-12-20T00:31:00.675Z'
  content: '2026-12-20T02:11:54.804Z'
labels:
  - infra
milestone: m-0
dependencies:
  - TASK-3
  - TASK-5
references:
  - <infra>/docs/add-a-project.md
  - <infra>/stacks/coinbeat/compose.yaml
documentation:
  - doc-2
decisions:
  - decision-5
  - decision-11
  - decision-15
priority: high
type: task
ordinal: 4200
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
  - at: '2026-12-20T00:31:00Z'
    from: To Do
    status: In Progress
  - at: '2026-12-20T00:37:28Z'
    checked: {ac: [7]}
  - at: '2026-12-20T01:25:36Z'
    checked: {ac: [1, 3, 4, 5, 6, 8, 9, 11]}
  - at: '2026-12-20T01:31:23Z'
    checked: {ac: [10]}
  - at: '2026-12-20T02:11:54Z'
    from: In Progress
    status: Done
    checked: {ac: [2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Сервис встаёт рядом с `wg` и `go2rtc` в `stacks/sentinela/` инфраструктуры по <infra>/docs/add-a-project.md. Образ закрепляет `ship.yml`. Сервис `sentinela` выходит на `edge` только ради Traefik и Prometheus, go2rtc туда не попадает.

Адрес `sec.mairwunnx.com` идёт через туннель Cloudflare. Это изменение DNS в зоне — из списка «Ask me first», поэтому спроси перед `scripts/cloudflare.py`. Cloudflare Access на этот адрес не ставим (doc-2, «Вход»).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `stacks/sentinela/compose.yaml`: три сервиса с `mem_limit`, данные в `/srv/sentinela`, сервис на `edge` с меткой Traefik и меткой Prometheus
- [x] #2 Секреты (`SENTINELA_TELEGRAM_BOT_TOKEN` и остальные) — в `secrets.toml`, в стек приходят через Komodo, вебхук на `ship` работает
- [x] #3 `sec.mairwunnx.com` в `cloudflare.toml` после моего согласия, сайт открывается
- [x] #4 Правило Grafana: sentinela не отвечает или Prometheus не видит её 2 минуты — алерт в Telegram, проверено остановкой контейнера
- [x] #5 Ночной бэкап SQLite в R2 (`sentinela-backups`) процедурой Komodo по образцу coinbeat, медиа не бэкапится
- [x] #6 Строка в таблице стеков README и CLAUDE.md инфраструктуры, карточка на странице ops
- [x] #7 go2rtc и wg в `stacks/sentinela/` обновляет автопилот инфраструктуры по своим правилам, отдельной проверки стека не нужно
- [x] #8 Проверка связи из TASK-8 в стеке видит обе камеры через туннель: TCP 554, свежие кадр и звук (перенесено из TASK-8 #1)
- [x] #9 Живое видео через прокси MSE открывается на sec.mairwunnx.com через туннель Cloudflare (перенесено из TASK-15 #4)
- [x] #10 Вход в браузере на sec.mairwunnx.com проходит целиком: Telegram возвращает код, sentinela проверяет id_token и выдаёт сессию; TELEGRAM_LOGIN_SECRET из SENTINELA_TELEGRAM_LOGIN_SECRET (перенесено из TASK-15 #1)
- [x] #11 Первый релиз через release.yml: образ ghcr.io/mairwunnx/sentinela:<версия> для amd64 и arm64 в GHCR, пакет публичный, ship.yml его доставляет (перенесено из TASK-3 #2)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Стек в <infra> (ветка sentinela-stack): сервис sentinela в сетевом пространстве wg (ему нужны туннель и API go2rtc на 127.0.0.1), образ ghcr.io/mairwunnx/sentinela:0.1.0, данные в /srv/sentinela (сервис data делает chown на uid образа), свой sentinela.toml. На edge выходит не он, а ретранслятор sentinela-edge (socat, 8080 и 9464 до wg): так go2rtc и туннель не попадают на edge (decision-5). Метки Traefik (sec.mairwunnx.com) и Prometheus (job sentinela) — на ретрансляторе. mem_limit у всех.
2. Секреты в komodo/stacks.toml: бот, вход в браузере, R2, restic; новые ключи называю владельцу, сам не завожу.
3. Бэкап: сервис backup (sqlite3 .backup + restic в sentinela-backups) и процедура Komodo sentinela-backup, медиа не бэкапится.
4. Правило Grafana sentinela-down: up{job="sentinela"} < 1 или нет данных 2 минуты.
5. cloudflare.toml: sec.mairwunnx.com, только --plan до согласия. README, CLAUDE.md, карточка ops, «Not yours» в update-deps.
6. Проверка стека локально в Docker на Маке (свой образ, каталог данных в scratchpad): ретранслятор, /health, /metrics, go2rtc, камеры.
7. Всё, что меняет живое (релиз, публичность пакета, вебхук, DNS, пуш infra, остановка контейнера), — списком шагов для владельца.
8. Вики: страница про запуск за обратным прокси и в стеке с ретранслятором, если меняется поведение или установка.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Heartbeat (2026-12-20): владелец согласен. URL проверки (healthchecks.io или похожий) он заведёт сам как SENTINELA_HEARTBEAT_URL в <infra>/secrets.toml. Эта задача передаёт его в стек как HEARTBEAT_URL (deploy/compose.yaml уже читает HEARTBEAT_URL).

2026-12-20, @claude: подготовлено всё, что не меняет живое. В <infra> — ветка sentinela-stack (не запушена, пуш деплоит), пять коммитов:
- stacks/sentinela/compose.yaml: сервисы wg (32m), go2rtc (256m), sentinela (256m, в пространстве wg, данные /srv/sentinela → /data), data (chown на uid 10001), ретранслятор sentinela-edge (alpine/socat 1.8.1.3, 32m) — единственный на edge, с метками Traefik (Host sec.mairwunnx.com, порт 8080) и Prometheus (9464, job sentinela). Свой stacks/sentinela/sentinela.toml: go2rtc на 127.0.0.1:1984, бакет sentinela-video, web.public_url и notify.web_url — https://sec.mairwunnx.com, client_ip_header CF-Connecting-IP, владелец — admin с языком ru, cam-2 в зоне entry.
- komodo/stacks.toml: секреты бота, входа в браузере, R2 и restic через [[…]], ignore_services data, процедура sentinela-backup в 05:15 (Europe/Madrid), failure_alert.
- stacks/sentinela/backup/Dockerfile и сервис backup (sqlite3 .backup + restic в sentinela-backups, 14/8/12), медиа не бэкапится.
- platform/monitoring/grafana/provisioning/alerting/sentinela.yml: правило sentinela-down — up{job="sentinela"} < 1 или нет данных 2 минуты.
- cloudflare.toml: sec.mairwunnx.com (cloudflare.py --plan: одна новая CNAME на туннель, ничего не применено). README (строка стека и машины), CLAUDE.md, карточка Sentinela на странице ops, образ sentinela в «Not yours» update-deps.

Проверка: локальный стек в Docker на Маке с образом из этой ветки (docker build), тот же compose с заменой образа, каталога данных и имени сети edge. Все сервисы поднялись, data вышел с 0, sentinela healthy. С отдельного контейнера в сети edge: /health через ретранслятор — {"status":"ok","version":"0.1.0"}, /metrics — sentinela_mode, sentinela_camera_up 1 для обеих камер, wg:1984 по имени не находится, 1984 на ретрансляторе закрыт. go2rtc из пространства sentinela отдал кадр cam-2-sub (200, 35 КБ). Пересоздание wg, go2rtc и sentinela — ретранслятор отвечает без перезапуска. Остановка sentinela — /metrics через ретранслятор рвётся (curl exit 52), старт — снова 200. Сервис backup с локальным репозиторием restic: снимок базы, forget по политике. Стек остановлен и удалён. config check с файлом стека проходит.

Нет в R2: бакетов sentinela-video и sentinela-backups. Нет вебхука GitHub для стека sentinela в <infra> (есть у allay-chat, bytekodex, coinbeat). Образа ghcr.io/mairwunnx/sentinela и релизов ещё нет. Ключа SENTINELA_HEARTBEAT_URL в secrets.toml нет. SENTINELA_TELEGRAM_LOGIN_SECRET и SENTINELA_TELEGRAM_LOGIN_CLIENT_ID есть только в незакоммиченном secrets.toml основного checkout <infra>.

Ждёт владельца, по порядку: новый секрет SENTINELA_RESTIC_PASSWORD, бакет sentinela-video, релиз 0.1.0 с ship=false и публичный пакет, пуш ветки <infra> и первый deploy стека, вебхук стека, DNS через cloudflare.py. После этого — проверки #2–#5 и #8–#11 на сервере.

#7: .claude/skills/update-deps/SKILL.md в <infra> обновляет image: в stacks/*/compose.yaml и FROM в их Dockerfile (wg, go2rtc, socat, restic, alpine), образ ghcr.io/mairwunnx/sentinela добавлен в «Not yours» — его двигает только ship.yml.

2026-12-20, владелец: согласие на деплой стека, бакет sentinela-video (около $0,30 в месяц сверх бесплатных 10 ГБ R2) подтверждён, камеры переименовать: cam-1 → terrace, cam-2 → hallway.

2026-12-20, деплой с согласия владельца (@claude):
- Секреты: SENTINELA_RESTIC_PASSWORD сгенерирован случайно и записан в secrets.toml (не печатался), закоммичен вместе с SENTINELA_TELEGRAM_LOGIN_CLIENT_ID и SENTINELA_TELEGRAM_LOGIN_SECRET, scripts/secrets.py local. Бакеты R2 sentinela-video и sentinela-backups созданы через API Cloudflare.
- Релиз 0.1.0-alpha.1 (release.yml, ship=false) после зелёного CI на b6ac714: образ для amd64 и arm64, docker manifest inspect с сервера проходит, пакет GHCR уже публичный (API: visibility public). Ветка <infra> закреплена на 0.1.0-alpha.1, камеры переименованы в terrace и hallway (ответ владельца), запушено в main <infra>: platform.yml перезапустил только grafana и komodo-core, Komodo синхронизирован. Первый запуск стека — komodo.py deploy sentinela.
- Вебхук стека на <infra> создан (push, KOMODO_WEBHOOK_SECRET), ping — 200. Доставка настоящего push ещё не случилась: её покажет следующий пуш в <infra> или релиз с ship=true.
- DNS: cloudflare.py --plan — маршрут туннеля и одна новая CNAME sec.mairwunnx.com, применено. https://sec.mairwunnx.com/health через Cloudflare — {"status":"ok","version":"0.1.0-alpha.1"}, / — 200 text/html, /metrics снаружи — страница приложения, /local/mode — 404.
- Сервер: sentinela healthy, data вышел с 0, /srv/sentinela принадлежит 10001, link.lost_seconds — 180 по умолчанию (sentinela.toml его не задаёт). Prometheus: up{job="sentinela",instance="sentinela"} = 1. Снимок базы ушёл в sentinela-video (snapshots/…db, 90 КБ). Память: 3,6 + 5,8 + 1,2 + 2,7 МБ (docker stats) = 13,1 МБ у cAdvisor.
- #8: постановка через /local/arm на 60 с: preload четырёх потоков, в go2rtc растут пакеты H264 и PCMA у всех четырёх, /metrics — rtsp_up 1, frame_age 0, sound_age 0 у обеих камер, link_lost 0. Снято через /local/disarm, preload пуст, потребителей нет. Владельцу пришли уведомления о постановке и снятии.
- #9: вход по initData Mini App, подписанной токеном бота (от ID владельца, «Agent check»), WebSocket wss://sec.mairwunnx.com/api/cameras/hallway/live через Cloudflare: 101, MIME video/mp4 avc1.640029,mp4a.40.2, 172 бинарных фрейма, 1,1 МБ за 8 с, первый через 0,34 с. Сессия закрыта /api/auth/sign-out.
- #4: docker stop sentinela-sentinela-1 в 01:18:37 UTC, up = 0, правило sentinela-down firing с 01:21:00, Telegram-уведомление ушло в 01:21:38 (без ошибки у контакт-точки). Старт в 01:23:14, правило снова inactive.
- #5: процедура Komodo sentinela-backup запущена вручную, успешно: в sentinela-backups репозиторий restic (config, keys, data, index, один снимок), видео там нет.
- #10 ждёт владельца: открыть https://sec.mairwunnx.com в браузере, нажать вход через Telegram, подтвердить в Telegram, вернуться на сайт — должен открыться интерфейс с ролью admin.

2026-12-20 01:28:13 UTC: владелец вошёл в браузере на sec.mairwunnx.com через Telegram, лог сервера: «Signed in through a browser user_id=… role=admin». Страница после входа — текущая заглушка веба (интерфейс — TASK-16). Остался #2: доставка настоящего push через вебхук — при следующем релизе с ship=true.

2026-12-20 02:05 UTC: релиз 0.1.0-alpha.2 с ship=true — ship.yml запинил образ (acf79e6 в <infra>), вебхук стека получил push (доставка 200), Komodo задеплоил: sentinela-sentinela-1 на 0.1.0-alpha.2, healthy, /health через Cloudflare отвечает новой версией.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Стек sentinela на сервере: wg, go2rtc, sentinela и ретранслятор sentinela-edge (socat) на edge с метками Traefik и Prometheus, mem_limit у всех, данные в /srv/sentinela. Секреты через Komodo, вебхук доставляет релизы (ship.yml → push → деплой), sec.mairwunnx.com через туннель Cloudflare, правило Grafana на 2 минуты без sentinela (проверено остановкой), ночной бэкап SQLite restic в sentinela-backups. Проверены камеры через туннель, живое видео MSE, вход владельца в браузере, первый и второй релизы. HEARTBEAT_URL ждёт SENTINELA_HEARTBEAT_URL от владельца.
<!-- SECTION:FINAL_SUMMARY:END -->
