---
updated_date: '2026-12-19T22:04:17Z'
id: decision-3
title: Свой конвейер на Rust вместо Frigate
date: '2026-12-19T19:52:16Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
На сервере свободно около 4 ГБ RAM рядом с соседними сервисами. Frigate на CPU берёт 1,5–2 ГБ. RustNVR под PolyForm Noncommercial, его код нельзя взять в MIT-проект. Moonfire NVR не пишет звук.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Пишем свой узкий конвейер на Rust (последний stable, edition 2024): запись, детекция движения, звука и людей, стейт-машина, уведомления, веб. Целевое потребление стека 300–500 МБ.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Больше своего кода, зато память и CPU под контролем. Frigate позже можно подключить как необязательный источник событий.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Frigate с апгрейдом сервера, Frigate дома на мини-ПК, RustNVR, Moonfire NVR.
<!-- SECTION:ALTERNATIVES:END -->

