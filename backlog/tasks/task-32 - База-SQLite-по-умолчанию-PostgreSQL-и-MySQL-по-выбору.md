---
id: TASK-32
title: 'База: SQLite по умолчанию, PostgreSQL и MySQL по выбору'
status: To Do
assignee: []
created_date: '2026-12-19T22:55:57Z'
labels:
  - core
milestone: m-0
dependencies:
  - TASK-29
documentation:
  - doc-2
decisions:
  - decision-2
priority: high
type: feature
ordinal: 3400
workflow_history:
  - at: '2026-12-19T22:55:57Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Сейчас ядро (TASK-7) хранит режим, журнал и события в SQLite через rusqlite. Владелец хочет, чтобы установка могла взять любую базу: SQLite по умолчанию для одной машины, PostgreSQL или MySQL для тех, у кого база уже есть. Файл SQLite при этом лежит на подключённом томе, а не внутри контейнера.

Делать сейчас, пока кода над базой мало: дальше на неё лягут запись, инциденты, бот и веб.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `database.url` в конфиге: по умолчанию `sqlite://<data_dir>/sentinela.db`, также `postgres://…` и `mysql://…`; пароль базы — секрет из окружения, не из файла
- [ ] #2 Одна схема и одни миграции для всех баз, только вперёд и совместимы с прошлой версией; CI прогоняет их на SQLite, PostgreSQL и MySQL
- [ ] #3 Ядро работает одинаково на каждой базе: режим, журнал, события, переживание перезапуска в ARMED проверены на всех трёх
- [ ] #4 Файл SQLite лежит в `data_dir` на томе: пример compose монтирует его, вики предупреждает, что SQLite нельзя класть на сетевую ФС или в S3
- [ ] #5 Снимок SQLite раз в N часов (настраивается) уходит в бакет из `[storage]`, восстановление из снимка описано в вики и проверено
- [ ] #6 Выбор крейта (например sqlx) и замер памяти до и после записаны в notes
- [ ] #7 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
<!-- AC:END -->
