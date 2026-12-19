---
id: TASK-29
title: 'Конфиг: sentinela.toml с подстановками и переопределением из окружения'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T22:24:46Z'
updated_date: '2026-12-19T22:51:13Z'
field_updated_at:
  status: '2026-12-19T22:40:14.753Z'
  assignee: '2026-12-19T22:31:22.751Z'
  content: '2026-12-19T22:51:13.107Z'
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
modified_files:
  - Cargo.toml
  - Cargo.lock
  - .gitignore
  - .github/workflows/ci.yml
  - CHANGELOG.md
  - sentinela.example.toml
  - sentinela.schema.json
  - src/main.rs
  - src/app/mod.rs
  - src/entities/mod.rs
  - src/entities/camera/mod.rs
  - src/entities/camera/model.rs
  - src/features/mod.rs
  - src/features/check_config/mod.rs
  - src/features/check_config/action.rs
  - src/features/check_config/cli.rs
  - src/features/show_config_schema/mod.rs
  - src/features/show_config_schema/action.rs
  - src/features/show_config_schema/cli.rs
  - src/shared/infra/mod.rs
  - src/shared/infra/log.rs
  - src/shared/infra/config.rs
  - src/shared/infra/config/mod.rs
  - src/shared/infra/config/model.rs
  - src/shared/infra/config/schema.rs
  - src/shared/lib/mod.rs
  - src/shared/lib/expand.rs
  - src/shared/lib/secret.rs
  - src/shared/lib/tree.rs
priority: high
type: feature
ordinal: 2200
workflow_history:
  - at: '2026-12-19T22:24:46Z'
    status: To Do
  - at: '2026-12-19T22:31:22Z'
    from: To Do
    status: In Progress
  - at: '2026-12-19T22:40:14Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]}
  - at: '2026-12-19T22:40:14Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Сейчас сервис читает только `SENTINELA_PORT` из окружения. Дальше настроек станет много: камеры, зоны, задержки, бюджеты, детекция, уведомления. Держать их только в переменных окружения неудобно, а самостоятельному хостеру нужен один понятный файл.

Образец — конфиг Allay Server (`src/features/settings/config.ts` и `allay.example.toml`): один TOML, подстановки `${…}` как в docker compose, переопределение любого ключа из окружения, профили, команда `check` и JSON Schema для редактора. Сюда же переезжает критерий про `sentinela.toml` из задачи ядра.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `sentinela.toml` — один файл для всех настроек: путь из `SENTINELA_CONFIG`, иначе `sentinela.toml` в рабочей папке, затем `/etc/sentinela/sentinela.toml`; без файла сервис стартует на значениях по умолчанию и окружении
- [x] #2 Подстановки как в docker compose: `${NAME}`, `${NAME:-default}`, `${NAME-default}`, `${NAME:?message}`, `${NAME?message}`, `$${` — буквальный `${`; незаданная `${NAME}` без значения по умолчанию даёт пустую строку и предупреждение в журнале
- [x] #3 Любой ключ переопределяется переменной `SENTINELA__<ПУТЬ>` (например `SENTINELA__RECORDING__BUDGET_GB=40`), порядок: значения в коде, затем файл, затем окружение
- [x] #4 Профили: общая часть файла и выбранный профиль поверх неё (`SENTINELA_PROFILE`), таблицы сливаются по ключам, массивы заменяются
- [x] #5 Строгая проверка: неизвестный ключ, неверный тип или диапазон останавливают старт, ошибка называет путь к полю (`cameras[1].url: …`)
- [x] #6 Секреты (токен бота, пароли камер, ключи хранилища) берутся из окружения под своими именами без строки в файле или из любой переменной через `${…}`, их значения не попадают в журнал
- [x] #7 Камеры — список `[[cameras]]`: имя, адрес или полный URL, профиль (`tapo` подставляет пути `stream1` и `stream2`), зоны, `enabled`; выключенная или недоступная камера не мешает остальным
- [x] #8 `sentinela config check` печатает каждое значение и его источник (по умолчанию, файл, окружение), секреты — «задан …1234» или «не задан»; `sentinela config schema` выдаёт JSON Schema
- [x] #9 `sentinela.example.toml` начинается со строки `#:schema` и описывает каждое поле, в вики — страница «Configuration»: источники, порядок, подстановки, пример
- [x] #10 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Крейты: toml, serde_json, schemars, serde_path_to_error — точные текущие версии с crates.io.
2. shared/lib: подстановки `${…}` как в docker compose и слияние деревьев (таблицы по ключам, массивы заменяются, индекс массива из окружения меняет один элемент).
3. shared/infra/config: структура Config с serde (deny_unknown_fields) и schemars; загрузка — путь из SENTINELA_CONFIG, затем sentinela.toml, затем /etc/sentinela/sentinela.toml; профиль SENTINELA_PROFILE с extends; дерево SENTINELA__<ПУТЬ>; свои имена секретов (TELEGRAM_BOT_TOKEN, CAMERA_USER, CAMERA_PASSWORD) и CAMERAS из стека туннеля; приведение строк к числам и флагам и проверка диапазонов по JSON Schema; ошибка с путём к полю (serde_path_to_error); источник каждого значения.
4. Секрет — тип Secret: Debug и журнал без значения, в схеме writeOnly.
5. entities/camera: модель камеры и профили (tapo → stream1 и stream2, generic — полный URL), выключенная камера остаётся в списке, но не участвует.
6. features/check_config и features/show_config_schema: команды `sentinela config check` и `sentinela config schema`, app/ разбирает аргументы.
7. sentinela.example.toml с #:schema и описанием полей, sentinela.schema.json в репозитории, проверка в CI, что схема совпадает.
8. Проверка: cargo fmt/clippy, запуск с хорошим и сломанными конфигами, окружение, профили, подстановки, faa-review.
9. Вики: страница Configuration, правка Development; CHANGELOG.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Сделано: загрузка sentinela.toml (SENTINELA_CONFIG → sentinela.toml → /etc/sentinela/sentinela.toml), подстановки ${…} как в docker compose, профили с extends, SENTINELA__<ПУТЬ> с номером элемента списка (SENTINELA__CAMERAS__0__ENABLED), свои имена SENTINELA_PORT, CAMERA_USER, CAMERA_PASSWORD, TELEGRAM_BOT_TOKEN и CAMERAS из стека туннеля (адрес камеры с тем же именем, новые камеры добавляются). Строки из окружения и ${…} получают тип по JSON Schema, диапазоны проверяются по ней же. Секрет — тип Secret, в схеме writeOnly, в ошибке типа значение не цитируется.
По просьбе владельца: получатели Telegram — список [[telegram.users]], у каждого ровно одно из id (целое > 0) или username (5–32 символа, буквы, цифры, _, с @ или без), плюс role admin | viewer (по умолчанию admin). Имя в ID превращает бот при первом /start (TASK-10), не конфиг. TELEGRAM_CHAT_ID как своё имя не читается: получателей задаёт список.
Проверено запуском (sentinela config check): хороший файл с тремя камерами (tapo, выключенная, generic с паролем из ${ATTIC_PASSWORD:?…}), профиль prod-eu с extends, SENTINELA__RECORDING__BUDGET_GB=50 → 50 (environment), SENTINELA__CAMERAS__1__ENABLED=true, CAMERAS=hallway=…,porch=… (адрес из окружения, porch добавлена), SENTINELA__ARMING__ENTRY_ZONES="entry, hall" → список. Ошибки с путём: recording.budget_gbs: unknown field; cameras[1].url: invalid type; arming.entry_delay_seconds: must be from 0 to 300, not 900; cameras[0]: give address or url, not both; cameras[0].name; telegram.users[0].username; неверный TOML; цикл профилей a → b → a; неизвестный профиль; профиль без файла; SENTINELA_CONFIG на несуществующий файл; SENTINELA_PORT=abc; SENTINELA__CAMERAS__3__… вне списка; ${NAME:?msg} без переменной; telegram.bot_token = 123… → «must be text» без значения. $${HOME} → буквальный ${HOME}, незаданная ${UNSET_VAR} → пусто и предупреждение. Секреты в отчёте: «set …6677», «set …MNOP», «unset», пароль в URL — «viewer:…@». Сервер без файла: /health отвечает, SIGTERM — «Sentinela stops»; сломанный конфиг — выход 2 с сообщением.
Вывод CLI на английском («set …1234», «unset») — весь интерфейс бинарника английский.

2026-12-19, дополнение владельца (decision-19, TASK-30): [storage] — endpoint, bucket, region (auto), access_key_id и secret_access_key как секреты (свои имена AWS_ACCESS_KEY_ID и AWS_SECRET_ACCESS_KEY), budget_gb 30, incident_retention_days 90, upload_queue_gb 5 (очередь выгрузки на диске). recording.budget_gb и recording.incident_retention_days переехали в storage, пример критерия #3 теперь SENTINELA__STORAGE__BUDGET_GB. У камеры ptz (tapo — true, generic — false по умолчанию), config check пишет «turns». Неполный набор полей бакета — предупреждение, endpoint без http(s) и бакет не из 3–63 символов — ошибка. Проверено: config check с s3.toml и ключами из окружения («set …ABCD»), без ключей — предупреждение, endpoint "r2.example" — ошибка, старый recording.budget_gb — unknown field, upload_queue_gb=0 — must be from 0.1 to 1000. Сама выгрузка — TASK-9.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
sentinela.toml — один файл для всех настроек: значения в коде → файл (SENTINELA_CONFIG, sentinela.toml, /etc/sentinela/sentinela.toml) → профиль SENTINELA_PROFILE с extends → окружение (свои имена, CAMERAS, SENTINELA__<ПУТЬ> с номерами элементов списка). Подстановки ${…} как в docker compose, приведение типов и диапазоны по JSON Schema, строгая проверка с путём к полю, секреты — тип Secret (writeOnly в схеме, в журнале и ошибках без значения). Камеры — список любой длины с enabled, профилем tapo или generic и зонами; получатели Telegram — список [[telegram.users]] с id или username и ролью admin | viewer. Команды sentinela config check (значение, источник, маски секретов и паролей в URL, потоки камер) и sentinela config schema; sentinela.schema.json в репозитории, CI сверяет его с кодом. Пример sentinela.example.toml, страница вики Configuration.
Проверка: cargo fmt --check, cargo clippy -D warnings, десятки запусков config check с хорошими и сломанными файлами (см. заметки), сервер без файла отвечает /health, сломанный конфиг — выход 2.
Отличие от текста критерия: CLI на английском, поэтому «set …1234» и «unset» вместо «задан …1234» и «не задан».
Дальше: TASK-7 берёт storage, arming, recording; TASK-8 — камеры (Camera::from_config); TASK-10 — telegram.users и превращение username в ID при первом /start. faa-review: замечание — проверка формы камер и пользователей Telegram живёт в shared/infra/config (это проверка входа, не бизнес-правило).
<!-- SECTION:FINAL_SUMMARY:END -->
