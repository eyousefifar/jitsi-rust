---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/RestConfig.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/RestConfig.kt
lang: kt
loc: 62
kind: source
priority: 2
target: focus
subsystem: control.rest
status: done
decision: port
risk: low
requirements: [R-fc-010]
touchpoints: []
rust_crates: [config]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
---

## Purpose

Config for the ktor REST interface: `port`, `host`, `enabled`, and five per-route-group flags (RestConfig.kt:23-56).

## In the system

Singleton `RestConfig.config`, read by `JicofoServices` for the server gate (JicofoServices.kt:141) and by `Application` for each route group gate (Application.kt:113, 153, 205, 244, 288).

## Behavior notes

1. Keys: `jicofo.rest.port`, `jicofo.rest.host`, `jicofo.rest.enabled`, `jicofo.rest.prometheus.enabled`, `jicofo.rest.conference-request.enabled`, `jicofo.rest.move-endpoints.enabled`, `jicofo.rest.debug.enabled`, `jicofo.rest.pin.enabled` (RestConfig.kt:24-56).
2. The server is enabled only when `enabledProp && port > 0` (RestConfig.kt:36). A configured port of 0 disables it. Contrast with the jvb RestConfig, where the OR of the per-API flags also participates (jitsi-videobridge RestConfig record) — jicofo has no such OR here.
3. Defaults come from reference.conf, not this file.

## Rust design

Plain fields on the `focus` config struct; `enabled = enabled && port > 0` computed at load. Keep the `port > 0` escape hatch for parity.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Read-once config. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port`. Acceptance is via the ktor Application record's route-gate tests.

No upstream test. One unit test: `port=0` disables the server even with `enabled=true`.

## Open questions

none
