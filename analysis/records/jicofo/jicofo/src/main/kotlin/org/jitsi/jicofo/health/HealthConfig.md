---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/health/HealthConfig.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/health/HealthConfig.kt
lang: kt
loc: 51
kind: source
priority: 2
target: focus
subsystem: control.health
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/health/JicofoHealthChecker.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/JicofoConfig.kt]]"
---

## Purpose

Config holder for the jicofo health subsystem: `enabled`, `interval`, `timeout`, `maxCheckDuration`, `roomNamePrefix` (HealthConfig.kt:25-45). Singleton `HealthConfig.config`.

## In the system

Read by `JicofoServices` for the enable gate (JicofoServices.kt:128) and by `JicofoHealthChecker` for all four tuning values (JicofoHealthChecker.kt:58-66, 82, 187).

## Behavior notes

1. `enabled` has a legacy fallback: old key `org.jitsi.jicofo.health.ENABLE_HEALTH_CHECKS` from the legacy config, new key `jicofo.health.enabled` (HealthConfig.kt:26-29). This is the only legacy-prefixed key in this file.
2. `interval`, `timeout`, `maxCheckDuration` are `Duration` values under `jicofo.health.*` (HealthConfig.kt:31-41).
3. `roomNamePrefix` feeds the random test-room name (HealthConfig.kt:43-45, used at JicofoHealthChecker.kt:187).
4. Defaults live in the reference.conf of the repo, not here; the record for this file does not restate them.

## Rust design

Fields of the `focus` crate config struct, loaded by the `config` crate. Keep the legacy `ENABLE_HEALTH_CHECKS` fallback: deployments set it (parity surface). Duration parsing follows the upstream HOCON duration syntax accepted by our loader.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Read-once config holder. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port`. Acceptance follows the JicofoHealthChecker record's test coverage.

No upstream test. Cover legacy-key fallback plus new-key precedence in a config unit test.

## Open questions

- The reference.conf defaults for these four durations and the prefix were not read here (unverified); take them from `reference/jicofo/jicofo/src/main/resources/reference.conf` at port time.
