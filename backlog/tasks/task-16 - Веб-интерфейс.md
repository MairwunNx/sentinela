---
id: TASK-16
title: Веб-интерфейс
status: To Do
assignee: []
created_date: '2026-12-19T19:44:42Z'
updated_date: '2026-12-19T19:54:08Z'
field_updated_at:
  content: '2026-12-19T19:54:08.913Z'
labels:
  - web
milestone: m-0
dependencies:
  - TASK-15
  - TASK-9
documentation:
  - doc-2
decisions:
  - decision-11
priority: medium
type: feature
ordinal: 16000
workflow_history:
  - at: '2026-12-19T19:44:42Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Svelte 5 + Vite, `@tma.js/sdk` для Mini App. Сначала телефон: интерфейс открывают с улицы в панике, всё главное — на первом экране. В боте кнопка меню открывает его как Mini App, тема берётся из Telegram.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Главный переключатель «Я дома / На охране» с состоянием и таймером задержки
- [ ] #2 Две камеры с живым видео и звуком (MSE), звук включается по нажатию
- [ ] #3 Индикаторы: камеры в сети, задержка туннеля, заполнение бюджета диска
- [ ] #4 Лента инцидентов с просмотром клипов, кнопка калибровки
- [ ] #5 Проверено в браузере на 360 и 1366 px и в Mini App на телефоне, без ошибок консоли
- [ ] #6 Тексты на русском и английском
<!-- AC:END -->
