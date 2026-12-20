---
id: TASK-12
title: Распознавание людей
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:44:41Z'
updated_date: '2026-12-20T18:37:06Z'
field_updated_at:
  status: '2026-12-20T18:37:06.504Z'
  assignee: '2026-12-20T18:06:41.908Z'
  content: '2026-12-20T18:37:06.504Z'
labels:
  - detection
milestone: m-0
dependencies:
  - TASK-11
documentation:
  - doc-2
decisions:
  - decision-8
modified_files:
  - Cargo.toml
  - Cargo.lock
  - build.rs
  - Dockerfile
  - NOTICE
  - README.md
  - CHANGELOG.md
  - sentinela.example.toml
  - sentinela.schema.json
  - deploy/compose.yaml
  - models/coco-labels.txt
  - scripts/export_detector.py
  - src/app/container.rs
  - src/app/mod.rs
  - src/entities/camera/model.rs
  - src/features/mod.rs
  - src/features/detect_people/mod.rs
  - src/features/detect_people/action.rs
  - src/features/detect_people/job.rs
  - src/features/detect_motion/action.rs
  - src/features/detect_sound/action.rs
  - src/features/check_link/action.rs
  - src/features/report_event/action.rs
  - src/features/handle_event/action.rs
  - src/shared/infra/mod.rs
  - src/shared/infra/activity.rs
  - src/shared/infra/snapshots.rs
  - src/shared/infra/detector/mod.rs
  - src/shared/infra/detector/onnx.rs
  - src/shared/infra/media.rs
  - src/shared/infra/events.rs
  - src/shared/infra/notify/mod.rs
  - src/shared/infra/config/model.rs
  - src/shared/infra/config/mod.rs
  - src/shared/lib/mod.rs
  - src/shared/lib/rgb.rs
priority: medium
type: feature
ordinal: 5100
workflow_history:
  - at: '2026-12-19T19:44:41Z'
    status: To Do
  - at: '2026-12-20T18:06:41Z'
    from: To Do
    status: In Progress
  - at: '2026-12-20T18:37:06Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Детектор включается только при движении: 2–4 кадра в секунду из субпотока. Модель — DEIM-D-FINE-N или D-FINE-N (Apache-2.0). Модели Ultralytics не берём: AGPL.

Сначала спайк на <server>: `ort` 2.0.0-rc.15 против `tract` на входе 320, 416 и 640. Мерим задержку на одном ядре, RSS и размер образа. Выбор и цифры записать в doc-2.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Трейт `Detector`, модель и её labelmap задаются в конфиге, по умолчанию модель скачивается при сборке образа со сверкой SHA-256
- [x] #2 Событие `Person` подтверждается N срабатываниями из M кадров, порог уверенности настраивается
- [x] #3 Снимок в тревоге — с рамками найденных людей
- [x] #4 Задержка и потребление записаны, детектор не занимает больше одного ядра
- [x] #5 Лицензия весов указана в README и NOTICE
- [x] #6 Код по FAA: сценарий — действие в `features/`, данные — в `entities/`, порты — в `shared/infra/`, `faa-review` без замечаний
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Спайк: экспортировать D-FINE-N из порта Hugging Face (ustc-community/dfine-nano-coco, Apache-2.0) в ONNX с динамическим входом — готовый onnx-community/dfine_n_coco-ONNX даёт людям 0,5 вместо 0,8 и теряет их на 640. Сравнить ort 2.0.0-rc.15 и tract 0.23.12 на сервере в контейнере с --cpus=1: вход 320, 416, 640, задержка, RSS, прирост образа. Итог — в doc-2.
2. Порт Detector в shared/infra/detector (трейт, адаптер ONNX), labelmap и модель — из [people] конфига, по умолчанию модель лежит в образе, Dockerfile скачивает её со сверкой SHA-256.
3. Порт активности: детектор движения сообщает, где двигалось, фича detect_people включает распознавание только на движение: кадры RGB субпотока 2–4 в секунду, N из M, порог уверенности, зоны и маски камеры.
4. Событие Person несёт снимок с рамками (JPEG на диске), handle_event прикладывает его к уведомлению как фото — канал (TASK-10) берёт его без знания о фиче.
5. Лицензии весов и рантайма — README и NOTICE. Вики — страница Detection, Configuration.
6. Проверка: cargo run на Маке со стендом go2rtc и живыми камерами, замер CPU и памяти, faa-review, fmt, clippy.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Спайк и выбор — в doc-2, «Распознавание людей». Готовый onnx-community/dfine_n_coco-ONNX испорчен (людям 0,44–0,56, на 640 — никого), поэтому свой экспорт из порта Hugging Face: scripts/export_detector.py, веса сверяются по SHA-256. ONNX между платформами не повторяется байт в байт (amd64 и arm64 расходятся на 2·10⁻⁴), поэтому сверяются веса, а не ONNX.
Сервер, --cpus=1: ort 70/84/185 мс на 320/416/640, tract 809/818/995 мс. Выбран ort, вход 640, 3 кадра/с, 2 из 4, порог 50 %. Временные контейнеры t12-* и образы rust, python, debian удалены, каталог ~/t12bench удалён, стек не трогал.
Устройство: детектор движения сообщает о движении через порт Activity (shared/infra/activity.rs), фича detect_people смотрит камеру, пока есть движение, и ещё watch_seconds. Порт Detector (shared/infra/detector) с адаптером ONNX Runtime: одна сессия, один поток, кадры по одному. Зона — под ногами человека (Camera::zone_at), маска камеры отсекает людей. Снимок с рамками — Snapshots (shared/infra/snapshots.rs) в <data_dir>/snapshots на неделю, путь едет в Event.picture, handle_event прикладывает его к уведомлению как фото. Адаптер Telegram (TASK-27) уже шлёт первое фото из уведомления — бот TASK-10 о детекторе не знает.
Проверено на Маке с живыми камерами через общий стенд go2rtc (127.0.0.1:18411): движение в гостиной → детектор смотрит → ALARM через 3,4–4 с, в логе «The alert carries a still … bytes=136662», снимок 1280 × 720 с рамкой. Кадр 67 мс, процесс 20–30 % ядра на одну камеру, RSS 170 МБ. Стресс 10 кадров/с на 960 — 91 % одного ядра. docker build на Маке: стадия модели прошла сверку, образ грузит модель из /usr/local/share/sentinela.
deploy/compose.yaml: mem_limit sentinela 256m → 512m. В стеке на сервере (<infra>/stacks/sentinela/compose.yaml) тоже 256m — менять с выкладкой, это перезапуск стека.
Без проверки: ночь (ИК), реальная отправка фото в Telegram (TASK-10), точность на проходах (TASK-35).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Люди распознаются только там, где детектор движения видит движение: фича detect_people читает субпоток в цвете 3 кадра/с и спрашивает порт Detector (D-FINE-N в ONNX через ort 2.0.0-rc.15, один поток, кадры по одному — не больше одного ядра). Человек в 2 из 4 кадров с уверенностью от 50 % — событие Person с зоной под ногами и снимком 1280 × 720 с рамками, который тревога несёт как фото. Всё настраивается в [people]: модель, labelmap, метка, вход, порог, N из M. Образ собирает модель из весов Hugging Face со сверкой SHA-256, лицензии — в README и NOTICE.
Спайк на сервере (--cpus=1): ort 70/84/185 мс на 320/416/640, tract 809/818/995 мс — выбран ort, вход 640; цифры и причины — в doc-2. Проверено на Маке живыми камерами: ALARM через 3,4–4 с после движения, снимок приложен к уведомлению, 20–30 % ядра на камеру, RSS 170 МБ, стресс упирается в 91 % одного ядра. fmt, clippy, faa-review — чисто.
Риски и хвосты: mem_limit sentinela в стеке на сервере 256m — нужно 512m (как в deploy/compose.yaml), это перезапуск стека; ночь (ИК) и точность на проходах — TASK-35; реальная отправка фото ботом — TASK-10.
<!-- SECTION:FINAL_SUMMARY:END -->
