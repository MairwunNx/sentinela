---
id: TASK-29
title: 'Конфиг: sentinela.toml с подстановками и переопределением из окружения'
status: To Do
assignee: []
created_date: '2026-12-19T22:24:46Z'
labels:
  - core
milestone: m-0
dependencies:
  - TASK-1
references:
  - >-
    https://github.com/allay-ai/server/blob/master/src/features/settings/config.ts
documentation:
  - doc-2
decisions:
  - decision-2
priority: high
type: feature
ordinal: 6500
workflow_history:
  - at: '2026-12-19T22:24:46Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Сейчас сервис читает только `SENTINELA_PORT` из окружения. Дальше настроек станет много: камеры, зоны, задержки, бюджеты, детекция, уведомления. Держать их только в переменных окружения неудобно, а самостоятельному хостеру нужен один понятный файл.

Образец — конфиг Allay Server (`src/features/settings/config.ts` и `allay.example.toml`): один TOML, подстановки `${…}` как в docker compose, переопределение любого ключа из окружения, профили, команда `check` и JSON Schema для редактора. Сюда же переезжает критерий про `sentinela.toml` из задачи ядра.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `sentinela.toml` — один файл для всех настроек: путь из `SENTINELA_CONFIG`, иначе `sentinela.toml` в рабочей папке, затем `/etc/sentinela/sentinela.toml`; без файла сервис стартует на значениях по умолчанию и окружении
- [ ] #2 Подстановки как в docker compose: `${NAME}`, `${NAME:-default}`, `${NAME-default}`, `${NAME:?message}`, `${NAME?message}`, `$${` — буквальный `${`; незаданная `${NAME}` без значения по умолчанию даёт пустую строку и предупреждение в журнале
- [ ] #3 Любой ключ переопределяется переменной `SENTINELA__<ПУТЬ>` (например `SENTINELA__RECORDING__BUDGET_GB=40`), порядок: значения в коде, затем файл, затем окружение
- [ ] #4 Профили: общая часть файла и выбранный профиль поверх неё (`SENTINELA_PROFILE`), таблицы сливаются по ключам, массивы заменяются
- [ ] #5 Строгая проверка: неизвестный ключ, неверный тип или диапазон останавливают старт, ошибка называет путь к полю (`cameras[1].url: …`)
- [ ] #6 Секреты (токен бота, пароли камер, ключи хранилища) берутся из окружения под своими именами без строки в файле или из любой переменной через `${…}`, их значения не попадают в журнал
- [ ] #7 Камеры — список `[[cameras]]`: имя, адрес или полный URL, профиль (`tapo` подставляет пути `stream1` и `stream2`), зоны, `enabled`; выключенная или недоступная камера не мешает остальным
- [ ] #8 `sentinela config check` печатает каждое значение и его источник (по умолчанию, файл, окружение), секреты — «задан …1234» или «не задан»; `sentinela config schema` выдаёт JSON Schema
- [ ] #9 `sentinela.example.toml` начинается со строки `#:schema` и описывает каждое поле, в вики — страница «Configuration»: источники, порядок, подстановки, пример
- [ ] #10 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
<!-- AC:END -->
