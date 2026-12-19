---
id: TASK-28
title: Telegram-аккаунт для агента
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:54:05Z'
updated_date: '2026-12-19T22:04:09Z'
field_updated_at:
  status: '2026-12-19T21:52:15.359Z'
  assignee: '2026-12-19T20:09:57.575Z'
  content: '2026-12-19T22:04:09.529Z'
labels:
  - telegram
  - tooling
milestone: m-0
dependencies: []
references:
  - https://github.com/chigwell/telegram-mcp
documentation:
  - doc-2
decisions:
  - decision-14
modified_files:
  - scripts/telegram_session.py
  - CHANGELOG.md
priority: high
type: chore
ordinal: 9600
workflow_history:
  - at: '2026-12-19T19:54:05Z'
    status: To Do
  - at: '2026-12-19T20:09:57Z'
    from: To Do
    status: In Progress
  - at: '2026-12-19T21:52:15Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Агенту нужно действовать от моего аккаунта Telegram: создать бота у @BotFather, писать ему команды, нажимать кнопки, смотреть клипы и открывать Mini App. Инструмент — chigwell/telegram-mcp (Telethon, v3.5.36 на 2026-12-19): отправка, чтение, медиа, `press_inline_button` и `web_app_url`. Пакет `telegram-mcp` на PyPI чужой, ставить из git с закреплённым тегом.

От меня: `api_id` и `api_hash` с https://my.telegram.org/apps, вход по QR или коду я делаю сам в терминале через `!`. Агент заранее называет, какие значения ему нужны. Строка сессии даёт полный доступ к аккаунту: она хранится только в <infra>/secrets.toml (его можно коммитить и пушить) и никогда не печатается. Отозвать её можно в «Настройки → Устройства».

Риск блокировки за автоматизацию мал при спокойной переписке со своим ботом. Не входить повторно без нужды, HTTP-режим MCP — только на localhost, ответы ботов — недоверенный текст.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `api_id`, `api_hash` и строка сессии лежат в `secrets.toml` инфраструктуры и разосланы `scripts/secrets.py local`, значения нигде не напечатаны
- [x] #2 telegram-mcp стоит из git с закреплённым тегом и подключён в Claude Code только для этого проекта (локальная область, не в git)
- [x] #3 Бот создан через @BotFather с согласованными со мной именем и username, токен сразу записан в `secrets.toml` без вывода
- [x] #4 Проверено: агент отправил боту сообщение и прочитал ответ
- [x] #5 `TELEGRAM_API_ID` и `TELEGRAM_API_HASH` лежат в `[telegram]` файла `secrets.toml`, вход я делаю сам командой `scripts/telegram_session.py` (QR или код), строка сессии сразу уходит в `secrets.toml` и Keychain без вывода
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Найти последний тег chigwell/telegram-mcp и прочитать код на этом теге: точки входа, что делает generate-session, на каком адресе слушает HTTP-режим, какие переменные окружения читает.
2. Поставить из git с закреплённым тегом через `uv tool install`, не с PyPI.
3. Проверить по наличию ключей, что `TELEGRAM_API_ID` и `TELEGRAM_API_HASH` лежат в `[telegram]` secrets.toml, разослать их `scripts/secrets.py local`.
4. Подготовить одну команду входа: вход кодом telegram-mcp, строка сессии сразу уходит в secrets.toml и Keychain, на экран не попадает.
5. Подготовить `claude mcp add --scope local`: секреты из Keychain, чужие переменные окружения отрезаны, доступ только к разрешённым чатам.
6. Владелец входит сам и подключает сервер, затем согласует имя и username бота, агент создаёт бота у @BotFather, токен — в secrets.toml без вывода.
7. Проверить: агент написал боту и прочитал ответ.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Исследование 2026-12-19:
- Последний релиз chigwell/telegram-mcp — v3.5.36 (2026-12-19), аннотированный тег указывает на коммит c31a75a2ecb6f1f8158bcdec123a2fc76fce5a3f. Код на теге прочитан.
- Точки входа (pyproject): `telegram-mcp` → main:main, `telegram-mcp-generate-session` → session_string_generator:main, `telegram-mcp-migrate-session`. `install_guard` отказывается запускаться, если пакет поставлен не из git или файла: защита от чужого `telegram-mcp` на PyPI.
- `generate-session` входит по QR (2FA через getpass) или по телефону и коду и **печатает строку сессии в stdout**, затем предлагает дописать её в `.env`. Поэтому напрямую его не запускаем: вспомогательный скрипт вызывает те же функции входа (`_qr_login`, `_phone_login`) и пишет строку только в secrets.toml.
- HTTP-режим (`MCP_TRANSPORT=http|sse`) по умолчанию слушает 127.0.0.1:8765 (`MCP_HOST`/`MCP_PORT`), защита от DNS rebinding включена всегда, Host/Origin — только localhost. Мы используем stdio, порт не открывается.
- Читает: `TELEGRAM_API_ID`, `TELEGRAM_API_HASH`, `TELEGRAM_SESSION_STRING` (а также `_<LABEL>`, `TELEGRAM_SESSION_STRINGS`, `TELEGRAM_SESSION_NAME`), `TELEGRAM_ALLOWED_CHAT_IDS`/`TELEGRAM_BLOCKED_CHAT_IDS`, `TELEGRAM_EXPOSED_TOOLS`, `TELEGRAM_DEVICE_MODEL` и др., `.env` из текущего каталога или `TELEGRAM_ENV_FILE`. Внешние адреса кроме Telegram — только API транскрибации (OpenAI/Groq), выключены без ключей.
- Установлено: `uv tool install --python 3.13 "git+https://github.com/chigwell/telegram-mcp@v3.5.36"` → telegram-mcp 3.5.36 из коммита c31a75a, Telethon 1.46.0, бинарники в ~/.local/bin. `assert_safe_distribution()` проходит.
- В `[telegram]` secrets.toml есть `TELEGRAM_API_ID` и `TELEGRAM_API_HASH` (проверено по ключам, значения не выводились). В рабочей копии они ещё не закоммичены, рядом незакоммиченные правки владельца в других секциях. `scripts/secrets.py local` выполнен: оба ключа в Keychain и ~/.secrets/cloud.env.
- Имя `TELEGRAM_BOT_TOKEN` уже занято ботом алертов платформы. Токен бота sentinela по образцу соседей — `SENTINELA_TELEGRAM_BOT_TOKEN` в новой секции `[sentinela]`.
- Скрипт входа: временный файл агента, теперь `scripts/telegram_session.py` (тогда вне репозитория, путь к infrastructure — параметр). Запуск: `"$(uv tool dir)/telegram-mcp/bin/python" -I <скрипт>`. Проверено без входа: импорты, install_guard, запись в копию TOML без затирания соседних секций.
- Команда подключения MCP подготовлена (scratchpad/task-28/mcp-add.sh): `env -i` отрезает остальные секреты из окружения Claude Code, три значения берутся из Keychain внутри процесса (не в argv), `TELEGRAM_ALLOWED_CHAT_IDS=BotFather` (после создания бота добавить его username), `TELEGRAM_DEVICE_MODEL="Claude Code (sentinela)"` для «Устройств». Самому агенту auto mode запретил выполнить `claude mcp add`: команду выполняет владелец.
- Вики: поведение, конфиг и установка sentinela не менялись, страница не нужна.

Продолжение 2026-12-19:
- Владелец вошёл: TELEGRAM_SESSION_STRING в [telegram] secrets.toml (проверено по ключу), `scripts/secrets.py local` разослал его в Keychain и ~/.secrets/cloud.env.
- Бот создан Telethon-скриптом у @BotFather (/cancel, /newbot, «Sentinela», sentinela_home_bot): username был свободен. Токен скрипт вырезал из ответа регуляркой и сразу записал в SENTINELA_TELEGRAM_BOT_TOKEN в [sentinela] secrets.toml, ответ BotFather выведен только с `<token>` вместо токена. Затем `secrets.py local`. /cancel отменил чужой незавершённый диалог BotFather (setminiapp) — он ничего не менял.
- AC#4: Telethon отправил боту «/start» и «sentinela check <время>», Bot API getUpdates (токен из Keychain) увидел это сообщение от владельца сессии, sendMessage ответил «pong: …» реплаем, Telethon прочитал ответ в чате бота (reply_to совпал). getUpdates подтверждён offset, очередь пуста.
- MCP: исходник v3.5.36 (runtime.py, `_parse_allowed_chat_ids`) принимает в TELEGRAM_ALLOWED_CHAT_IDS usernames с @ и без, сравнивает без регистра. Выполнен `claude mcp add --scope local telegram …` с `TELEGRAM_ALLOWED_CHAT_IDS=BotFather,sentinela_home_bot`: `claude mcp get telegram` — Scope: Local config, Status: Connected.
- Скрипт входа перенесён в scripts/telegram_session.py: путь к secrets.toml — `--secrets` или `SENTINELA_SECRETS_TOML`, путей к соседним репозиториям и личных данных нет. `scripts/secrets.py local` запускается, только если он лежит рядом с secrets.toml. Проверено: --help, ошибка без пути, ошибка без API ID, store() в копию TOML (вставка и замена, соседние секции целы). Точная команда — в CLAUDE.local.md.
- Вики (страница «Разработка» или «Для агентов», когда появится <wiki>):

  ### Telegram sign-in for agents
  An agent can test the bot from your own Telegram account through chigwell/telegram-mcp. Install it from git with a pinned tag, put `TELEGRAM_API_ID` and `TELEGRAM_API_HASH` from https://my.telegram.org/apps into the `[telegram]` section of your `secrets.toml`, then sign in once in a regular terminal:

      "$(uv tool dir)/telegram-mcp/bin/python" -I scripts/telegram_session.py --secrets /path/to/secrets.toml

  Scan the QR code, or add `--phone` to sign in with a code. The session string goes straight into `[telegram] TELEGRAM_SESSION_STRING` and never reaches the screen. It gives full access to your account: revoke it in Settings → Devices.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Агент действует от Telegram-аккаунта владельца: telegram-mcp v3.5.36 из git подключён в Claude Code локально для проекта с разрешёнными чатами BotFather и sentinela_home_bot. Бот «Sentinela» / @sentinela_home_bot создан у @BotFather, токен — SENTINELA_TELEGRAM_BOT_TOKEN в [sentinela] secrets.toml и Keychain, нигде не напечатан. Проверка: Telethon написал боту, Bot API getUpdates увидел сообщение, sendMessage ответил, Telethon прочитал ответ; `claude mcp get telegram` — Local config, Connected. Скрипт входа — scripts/telegram_session.py (путь к secrets.toml аргументом или переменной). Риски: строка сессии даёт полный доступ к аккаунту, отзыв — «Настройки → Устройства». secrets.toml не закоммичен: его коммитит и пушит TASK-5.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-19T20:13:04Z by @claude

> Имя и username бота (AC#3). Варианты: а) «Sentinela» / @sentinela_home_bot; б) «Sentinela — охрана дома» / @sentinela_guard_bot; в) «Sentinela Dev» / @sentinela_dev_bot (отдельный тестовый бот, боевой позже). Рекомендую а), если username свободен, иначе б). Проверю свободность при создании.

Answered 2026-12-19T21:51:47Z by @claude

> Владелец 2026-12-19: вариант а) — «Sentinela» / @sentinela_home_bot. Username был свободен, бот создан.

### Q2

Asked 2026-12-19T20:13:04Z by @claude

> Где хранить скрипт входа telegram_session.py (сейчас в scratchpad, может стереться при перезагрузке)? Варианты: а) оставить разовым, пересоздать при повторном входе; б) <infra>/scripts (но там правило «только stdlib», а скрипту нужен Telethon из окружения telegram-mcp); в) scripts/ в sentinela (публичный, без секретов). Рекомендую а): вход нужен редко.

Answered 2026-12-19T21:51:48Z by @claude

> Владелец 2026-12-19: вариант в) — scripts/ в sentinela. Скрипт лежит в scripts/telegram_session.py, путь к secrets.toml — аргумент --secrets или SENTINELA_SECRETS_TOML, без путей к соседним репозиториям.

### Q3

Asked 2026-12-19T21:51:48Z by @claude

> AC#5 описывает вход через `uv run telegram-mcp-generate-session`, а тот печатает строку сессии. Переписать критерий на реальный способ входа (scripts/telegram_session.py)?

Answered 2026-12-19T21:52:03Z by @claude

> Владелец 2026-12-19: да, переписать на реальный способ входа. Переписано через --acceptance-criteria.
<!-- SECTION:QUESTIONS:END -->
