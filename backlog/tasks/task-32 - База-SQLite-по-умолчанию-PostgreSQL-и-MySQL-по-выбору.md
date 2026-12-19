---
id: TASK-32
title: 'База: SQLite по умолчанию, PostgreSQL и MySQL по выбору'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-19T22:55:57Z'
updated_date: '2026-12-19T23:17:20Z'
field_updated_at:
  status: '2026-12-19T23:00:30.902Z'
  assignee: '2026-12-19T23:00:30.902Z'
  content: '2026-12-19T23:17:20.436Z'
labels:
  - core
milestone: m-0
dependencies:
  - TASK-29
documentation:
  - doc-2
decisions:
  - decision-2
  - decision-20
  - decision-19
modified_files:
  - .github/workflows/ci.yml
  - .gitignore
  - CHANGELOG.md
  - CLAUDE.md
  - Cargo.toml
  - Cargo.lock
  - deploy/compose.yaml
  - sentinela.example.toml
  - sentinela.schema.json
  - scripts/db-smoke.sh
  - src/app/container.rs
  - src/app/mod.rs
  - src/app/routes.rs
  - src/entities/arming/dal.rs
  - src/entities/arming/mod.rs
  - src/entities/arming/model.rs
  - src/entities/audit/dal.rs
  - src/entities/audit/model.rs
  - src/entities/camera/model.rs
  - src/entities/event/dal.rs
  - src/entities/event/model.rs
  - src/entities/incident/mod.rs
  - src/entities/segment/mod.rs
  - src/entities/service_state/mod.rs
  - src/entities/session/mod.rs
  - src/features/advance_mode/action.rs
  - src/features/advance_mode/job.rs
  - src/features/arm/action.rs
  - src/features/arm/api.rs
  - src/features/disarm/action.rs
  - src/features/disarm/api.rs
  - src/features/handle_event/action.rs
  - src/features/handle_event/consumer.rs
  - src/features/mod.rs
  - src/features/pause_alerts/action.rs
  - src/features/pause_alerts/api.rs
  - src/features/resume_guard/action.rs
  - src/features/show_mode/action.rs
  - src/features/show_mode/api.rs
  - src/features/stop_service/action.rs
  - src/features/snapshot_database/action.rs
  - src/features/snapshot_database/job.rs
  - src/features/snapshot_database/mod.rs
  - src/shared/infra/bucket.rs
  - src/shared/infra/config/mod.rs
  - src/shared/infra/config/model.rs
  - src/shared/infra/db.rs
  - src/shared/infra/mod.rs
  - src/shared/lib/errors.rs
  - src/shared/lib/mod.rs
  - src/shared/lib/time.rs
  - src/shared/lib/url.rs
priority: high
type: feature
ordinal: 2400
workflow_history:
  - at: '2026-12-19T22:55:57Z'
    status: To Do
  - at: '2026-12-19T23:00:30Z'
    from: To Do
    status: In Progress
  - at: '2026-12-19T23:14:45Z'
    checked: {ac: [1, 3, 4, 5, 6, 7]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Сейчас ядро (TASK-7) хранит режим, журнал и события в SQLite через rusqlite. Владелец хочет, чтобы установка могла взять любую базу: SQLite по умолчанию для одной машины, PostgreSQL или MySQL для тех, у кого база уже есть. Файл SQLite при этом лежит на подключённом томе, а не внутри контейнера.

Делать сейчас, пока кода над базой мало: дальше на неё лягут запись, инциденты, бот и веб.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `database.url` в конфиге: по умолчанию `sqlite://<data_dir>/sentinela.db`, также `postgres://…` и `mysql://…`; пароль базы — секрет из окружения, не из файла
- [ ] #2 Одна схема и одни миграции для всех баз, только вперёд и совместимы с прошлой версией; CI прогоняет их на SQLite, PostgreSQL и MySQL
- [x] #3 Ядро работает одинаково на каждой базе: режим, журнал, события, переживание перезапуска в ARMED проверены на всех трёх
- [x] #4 Файл SQLite лежит в `data_dir` на томе: пример compose монтирует его, вики предупреждает, что SQLite нельзя класть на сетевую ФС или в S3
- [x] #5 Снимок SQLite раз в N часов (настраивается) уходит в бакет из `[storage]`, восстановление из снимка описано в вики и проверено
- [x] #6 Выбор крейта (например sqlx) и замер памяти до и после записаны в notes
- [x] #7 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Крейт: sqlx 0.9.1 (any + sqlite + postgres + mysql, rustls на aws-lc-rs) вместо rusqlite: один AnyPool, URL выбирает драйвер при запуске. Бакет: object_store 0.14.3 (aws) — тот же клиент пригодится для видео в TASK-9/19.
2. shared/infra/db: Db (AnyPool + Backend + процессный замок транзакций, чтобы чтение-изменение строки режима не гонялось на PostgreSQL/MySQL), Tx с переписыванием «?» в «$n» для PostgreSQL; SQLite: WAL, busy_timeout, одно соединение, файл создаётся сам.
3. Одна схема для трёх баз: переносимые типы (BIGINT, VARCHAR(n), TEXT, DOUBLE PRECISION), один маркер {id} для автоинкремента; без зарезервированных в MySQL имён (key → name, trigger → cause), upsert как delete+insert. Миграции 0.1.0 переписаны: релиза ещё не было.
4. Конфиг [database]: url (по умолчанию sqlite://<data_dir>/sentinela.db), password из DATABASE_PASSWORD, snapshot_hours, snapshot_keep. Схема JSON и пример.
5. Сущности и фичи — async DAL поверх Tx, действия без изменения поведения.
6. Фича snapshot_database: раз в N часов VACUUM INTO во временный файл, загрузка в бакет [storage] под snapshots/, удаление старых сверх snapshot_keep. Порт бакета — shared/infra/bucket.rs.
7. Проверка: scripts/db-smoke.sh (миграции, режим, журнал, события, перезапуск в ARMED) на SQLite, PostgreSQL 19.0 и MySQL 9.7.4 в Docker локально; снимок и восстановление — с RustFS 1.1.0 в Docker. Замер памяти до и после (macOS и контейнер).
8. CI: задача database с service containers PostgreSQL и MySQL, тот же скрипт.
9. Вики: Configuration ([database]), новая страница Database (SQLite на томе, не на сетевой ФС и не в S3, снимки, восстановление); deploy/compose.yaml — сервис sentinela с томом для data_dir. CHANGELOG.
10. TASK-7 #11: [alarm] triggers в конфиге (person, contact), таблица alarm_triggers, действия show/set, /local/triggers, handle_event берёт набор из базы.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Выбор крейта (2026-12-20, проверено на crates.io): sqlx 0.9.1 с драйвером any (sqlite-bundled, postgres, mysql, runtime-tokio, tls-rustls-aws-lc-rs) — один пул AnyPool, база выбирается URL при запуске, один бинарник на все три. rusqlite убран: sqlx-sqlite 0.9.1 требует libsqlite3-sys < 0.41, а rusqlite 0.44 — 0.41. Отвергнуты: Diesel (бэкенд выбирается при сборке, MultiConnection громоздкий), SeaORM (ORM поверх того же sqlx, лишний слой). Бакет: object_store 0.14.3 (aws) — Apache Arrow, S3/R2/MinIO, потоковая загрузка частями, пригодится видео (TASK-9/19); rust-s3 0.39 тянет reqwest 0.12 и sysinfo, aws-sdk-s3 тяжелее.
Один диалект SQL: BIGINT, VARCHAR(n) для ключей и индексов, TEXT, DOUBLE PRECISION; {id} в миграции — единственное различие (INTEGER PRIMARY KEY / BIGINT GENERATED BY DEFAULT AS IDENTITY / BIGINT AUTO_INCREMENT). Плейсхолдеры «?», для PostgreSQL Tx::query переписывает в $1…; зарезервированные в MySQL имена убраны: service_state.key → name, arming.trigger → cause; upsert — delete+insert. Строка arming создаётся при первом старте (resume_guard), а не в миграции (unixepoch('subsec') есть только в SQLite). Миграции 0.1.0 переписаны с id 2026-12-20-*: релиза не было; старые базы dev-запусков TASK-7 надо удалить.
Транзакции в процессе идут по очереди (tokio Mutex в Db): чтение и запись строки режима не перемешиваются на PostgreSQL/MySQL. SQLite: одно соединение, WAL, synchronous=NORMAL, busy_timeout 5 с, файл и папка создаются сами (mode=rwc).
Память, release, простой и после arm и 200 событий (mem.sh в scratchpad): macOS RSS до 6,2/6,3 МБ, после 11,9/12,0 МБ, бинарник 4,2 → 10,8 МБ. В контейнере Linux (VmRSS PID 1 после arm и 100 событий): до 6,2 МБ, после 9,4 МБ; образ 741 → 752 МБ.
Проверено (2026-12-20): scripts/db-smoke.sh — миграции (первый старт applied=7, второй applied=0), DISARMED → ARMING → ARMED, motion не меняет режим, person вне entry → ALARM, disarm, снова ARMED, SIGTERM, рестарт → ARMED и «Streams start», журнал audit из 10 строк и events сверены запросами в базу — зелёный на SQLite, PostgreSQL 19.0 (postgres:19.0-trixie) и MySQL 9.7.4 (mysql:9.7.4 = lts) в Docker на Маке. Миграция «из будущего» 2099-01-01-future и лишняя колонка в arming на PostgreSQL и MySQL — предупреждение, старт в ARMED. Неверный DATABASE_PASSWORD — понятная ошибка без пароля; пароль и в URL, и в DATABASE_PASSWORD — отказ; config check маскирует пароль в URL; redis:// — отказ.
Снимки: RustFS 1.1.0 (rustfs/rustfs:1.1.0; образов MinIO на Docker Hub больше нет) — snapshot_hours=0.001, keep=2: четыре загрузки по 72 КБ в snapshots/sentinela-<UTC>.db, начиная с третьей dropped=1, в бакете остаются 2. Восстановление: скачать новейший, положить в data_dir, удалить -wal/-shm, старт → ARMED, audit на месте, integrity_check ok. Шаги вики (docker compose run --entrypoint sh … cp, start) проверены на проекте compose: после восстановления ARMED, «The last run didn't stop cleanly» — ожидаемо.
deploy/compose.yaml: сервис sentinela (build: .., том sentinela-data:/data, configs sentinela.toml, 127.0.0.1:8080, 9464 не публикуется); compose up, arm, down без -v, up → ARMED, applied=0, файлы базы на томе. deploy/sentinela.toml добавлен в .gitignore.
CI: задача database с service containers postgres:19.0-trixie и mysql:9.7.4 гоняет scripts/db-smoke.sh на трёх базах; синтаксис проверен (YAML, команды psql/mysql с MYSQL_PWD/PGPASSWORD прогнаны в контейнерах), но сам прогон в GitHub Actions будет только после push — критерий #2 ждёт его.
FAA: snapshot_database — фича (action + job), порт бакета shared/infra/bucket.rs, Db::snapshot_sqlite в shared/infra/db.rs, percent_encode переехал из entities/camera в shared/lib/url.rs (теперь его использует и db). faa-review по диффу: импорты только вниз, действия без SQL, DAL — CRUD своей таблицы, замечаний нет (PREFIX сделан приватным).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
База выбирается URL: SQLite по умолчанию (sqlite://<data_dir>/sentinela.db, WAL, одно соединение), PostgreSQL или MySQL с паролем из DATABASE_PASSWORD. sqlx 0.9.1 (any) вместо rusqlite, одна схема и одни миграции (правила диалекта — decision-20, proposed). SQLite раз в snapshot_hours уходит в бакет [storage] под snapshots/ (object_store 0.14.3), хранится snapshot_keep. Пример compose монтирует том /data, вики: Database (том, не сетевая ФС и не S3, снимки, восстановление) и Configuration. Проверено: scripts/db-smoke.sh зелёный на SQLite, PostgreSQL 19.0 и MySQL 9.7.4 локально в Docker; снимки и восстановление — с RustFS 1.1.0 и шагами вики через compose. Память: Linux VmRSS 6,2 → 9,4 МБ, бинарник 4,2 → 10,8 МБ. Открыт #2: задача CI database добавлена, но её первого прогона в GitHub Actions ещё нет — проверить после push.
<!-- SECTION:FINAL_SUMMARY:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-19T23:15:01Z by @claude

> decision-20 (proposed): одна схема SQL для трёх баз через sqlx any — правила диалекта, «?» в запросах, проверка новых таблиц на трёх базах. Принять? а) принять (рекомендую: иначе следующий запрос легко сломает PostgreSQL или MySQL); б) оставить SQLite единственной базой и убрать PostgreSQL/MySQL.
<!-- SECTION:QUESTIONS:END -->
