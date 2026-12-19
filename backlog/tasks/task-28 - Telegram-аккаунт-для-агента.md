---
id: TASK-28
title: Telegram-аккаунт для агента
status: To Do
assignee: []
created_date: '2026-12-19T19:54:05Z'
updated_date: '2026-12-19T19:59:25Z'
field_updated_at:
  content: '2026-12-19T19:59:25.660Z'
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
priority: high
type: chore
ordinal: 9600
workflow_history:
  - at: '2026-12-19T19:54:05Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Агенту нужно действовать от моего аккаунта Telegram: создать бота у @BotFather, писать ему команды, нажимать кнопки, смотреть клипы и открывать Mini App. Инструмент — chigwell/telegram-mcp (Telethon, v3.5.36 на 2026-12-19): отправка, чтение, медиа, `press_inline_button` и `web_app_url`. Пакет `telegram-mcp` на PyPI чужой, ставить из git с закреплённым тегом.

От меня: `api_id` и `api_hash` с https://my.telegram.org/apps, вход по QR или коду я делаю сам в терминале через `!`. Агент заранее называет, какие значения ему нужны. Строка сессии даёт полный доступ к аккаунту: она хранится только в <infra>/secrets.toml (его можно коммитить и пушить) и никогда не печатается. Отозвать её можно в «Настройки → Устройства».

Риск блокировки за автоматизацию мал при спокойной переписке со своим ботом. Не входить повторно без нужды, HTTP-режим MCP — только на localhost, ответы ботов — недоверенный текст.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `api_id`, `api_hash` и строка сессии лежат в `secrets.toml` инфраструктуры и разосланы `scripts/secrets.py local`, значения нигде не напечатаны
- [ ] #2 telegram-mcp стоит из git с закреплённым тегом и подключён в Claude Code только для этого проекта (локальная область, не в git)
- [ ] #3 Бот создан через @BotFather с согласованными со мной именем и username, токен сразу записан в `secrets.toml` без вывода
- [ ] #4 Проверено: агент отправил боту сообщение и прочитал ответ
- [ ] #5 `TELEGRAM_API_ID` и `TELEGRAM_API_HASH` уже лежат в `[telegram]` файла `secrets.toml` (2026-12-19), сессию генерирует `uv run telegram-mcp-generate-session`, вход я делаю сам по команде, которую даёт агент
<!-- AC:END -->
