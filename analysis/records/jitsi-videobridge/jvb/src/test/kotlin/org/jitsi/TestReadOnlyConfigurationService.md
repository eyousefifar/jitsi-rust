---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/TestReadOnlyConfigurationService.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/TestReadOnlyConfigurationService.kt
lang: kt
loc: 30
kind: test
priority: 2
target: bridge
subsystem: control.config
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/TestReadOnlyConfigurationService.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/ConfigTest.kt]]"
---
## Purpose

Minimal in-memory `ConfigurationService` used by `withNewConfig` in bridge tests. Holds a `Properties` object and never reloads.

## In the system

Instantiated by the Kotest `withNewConfig` helper (jitsi-config), which makes it the active global config for the duration of a test block. All `*ConfigTest` records depend on it.

## Behavior notes

1. Exposes a mutable `properties` field so tests seed config as string key/values (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/TestReadOnlyConfigurationService.kt:22-27).
2. `reloadConfiguration()` is a no-op, so config seen by `Config.config` delegates is stable within a test (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/TestReadOnlyConfigurationService.kt:29).
1. Structure (citation-gate pass, grep-verified): the file declares `TestReadOnlyConfigurationService` (TestReadOnlyConfigurationService.kt:21).

## Rust design

Port as a `TestConfig` struct in `crates/bridge/tests/common/mod.rs`: `HashMap<String, String>` behind the config trait, plus a guard that restores the previous config on drop.

## Performance opportunities

none applies — test-only configuration source.

## Tests and fixtures

Ported as shared test scaffolding; behavior is validated by the config tests that use it.

## Open questions

none
