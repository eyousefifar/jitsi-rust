---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/OctoConfigTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/OctoConfigTest.kt
lang: kt
loc: 43
kind: test
priority: 2
target: focus
subsystem: focus.config
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/OctoConfig.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt]]"
---

## Purpose

Pins the Octo enabled flag: default off, configurable through `jicofo.octo.enabled`.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/OctoConfig.kt]]. The in-test comment is a cross-repo contract: the jicofo and JVB octo flags must stay in sync, or bridges crash on octo channels (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/OctoConfigTest.kt:25-27).

## Behavior notes

1. `OctoConfig.config.enabled` is false by default (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/OctoConfigTest.kt:28-30).
2. HOCON `jicofo.octo.enabled=true` enables it and `=false` keeps it disabled (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/OctoConfigTest.kt:31-40).
3. The flag must stay in sync with the matching JVB flag (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/OctoConfigTest.kt:25-27).

## Rust design

Port into the `crates/focus` config tests. The vector is the single HOCON key `jicofo.octo.enabled`; mirror the same key in `crates/bridge` config docs so the sync contract survives the port.

## Performance opportunities

None applies. Startup-time config read; no data path.

## Tests and fixtures

decision: port. Already listed in the source record's `tests_to_port`. Needs the same HOCON test harness as [[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt]].

## Open questions

none.
