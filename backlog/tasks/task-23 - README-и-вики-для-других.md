---
id: TASK-23
title: README и вики для других
status: To Do
assignee: []
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-20T18:56:55Z'
field_updated_at:
  content: '2026-12-20T18:56:55.073Z'
labels:
  - docs
milestone: m-1
dependencies:
  - TASK-16
  - TASK-21
references:
  - https://github.com/MairwunNx/minecraft-worldapi/blob/master/README.md
  - https://github.com/MairwunNx/minecraft-worldapi/wiki
documentation:
  - doc-2
decisions:
  - decision-1
  - decision-16
priority: medium
type: docs
ordinal: 9000
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Решение decision-16: README продаёт, документация — в вики. Образец — https://github.com/MairwunNx/minecraft-worldapi/blob/master/README.md и https://github.com/MairwunNx/minecraft-worldapi/wiki.

README.md и README.RU.md: картинка, значки (релиз, сборка, лицензия), одна фраза о сути, «What you get», скриншоты интерфейса и бота, «Get started» в три шага, ссылки на страницы вики для пользователей и для разработчиков, связанные проекты, «Content disclosures». Никаких длинных инструкций.

Вики (отдельный git-репозиторий `sentinela.wiki`, клон рядом: <wiki>). Читатель — человек, который хочет так же защитить свой дом.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 README.md и README.RU.md по образцу WorldAPI, со скриншотами интерфейса и бота, без длинных инструкций
- [ ] #2 Страницы для пользователей: установка на VPS с WireGuard и дома на мини-ПК или NAS, роутеры (Keenetic, OpenWrt, MikroTik, Fritz!Box), камеры (Tapo и любая RTSP), конфигурация, Telegram и другие каналы, хранение и улики, правовые заметки, FAQ
- [ ] #3 Страницы для разработчиков: архитектура (FAA), сборка из исходников, новый канал уведомлений, новый источник событий, релизы
- [ ] #4 В README и вики нет моих адресов, ID, города и путей
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Сверка 2026-12-20: вики уже включена, клон в <wiki>, есть Home и _Sidebar. Готовые страницы: Configuration, Database, Detection, Development, Guard, Notifications, Recording, Telegram-bot, Telegram-sign-in-for-agents, Tunnel, Web. Задача — дописать недостающие страницы для пользователей и разработчиков и README, а не создавать вики заново.
<!-- SECTION:NOTES:END -->
