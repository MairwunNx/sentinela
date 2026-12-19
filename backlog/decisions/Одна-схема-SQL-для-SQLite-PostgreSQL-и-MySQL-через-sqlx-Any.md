---
updated_date: '2026-12-19T23:24:39Z'
id: decision-20
title: Одна схема SQL для SQLite, PostgreSQL и MySQL через sqlx Any
date: '2026-12-19T23:14:57Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Владелец 2026-12-19: установка берёт любую базу, SQLite по умолчанию (TASK-32). Дальше на базу лягут запись, инциденты, бот и веб, и каждый новый запрос должен работать на всех трёх.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Доступ к базе — sqlx (драйвер any) через Db/Tx из shared/infra/db.rs. Запросы пишутся с «?», для PostgreSQL их нумерует Tx::query. Миграции — одни на все базы: типы BIGINT, VARCHAR(n) для ключей и индексированного текста, TEXT, DOUBLE PRECISION, {id} для автоинкремента; без имён, зарезервированных в MySQL (key, trigger и т. п.), без ON CONFLICT/INSERT OR IGNORE/RETURNING (upsert — delete+insert в транзакции), время — миллисекунды в BIGINT. Транзакции внутри процесса идут по очереди. Каждая новая таблица или запрос проверяется scripts/db-smoke.sh или его расширением на трёх базах (CI, задача database).
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Один бинарник на все базы, выбор при запуске. Нельзя пользоваться особенностями одной базы без ветки по Db::backend(). Снимки в бакет — только для SQLite.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Diesel (бэкенд при сборке), SeaORM/sea-query (лишний слой поверх sqlx), только SQLite (не то, что просил владелец).
<!-- SECTION:ALTERNATIVES:END -->

