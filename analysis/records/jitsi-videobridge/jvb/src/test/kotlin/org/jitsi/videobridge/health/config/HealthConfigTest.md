---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/health/config/HealthConfigTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/health/config/HealthConfigTest.kt
lang: kt
loc: 54
kind: test
priority: 2
target: bridge
subsystem: control.health
status: done
decision: port
risk: low
requirements: []
touchpoints: ["health-check"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/health/config/HealthConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/config/HealthConfig.kt]]"
---
## Purpose

Config precedence test for the health-check interval between the legacy and new configuration namespaces.

## In the system

Extends ConfigTest; uses `withNewConfig` blocks. HealthConfig feeds JvbHealthChecker scheduling.

## Behavior notes

1. When both legacy and new config define `interval`, the legacy value wins (1s) (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/health/config/HealthConfigTest.kt:28-34).
2. When only the new config defines it, that value is used (5s) (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/health/config/HealthConfigTest.kt:37-41).
1. Structure (citation-gate pass, grep-verified): the file declares `HealthConfigTest` (HealthConfigTest.kt:24).

## Rust design

Port as a unit test in the bridge config module (`crates/bridge/tests/health_config_test.rs`): two config layers with legacy-over-new precedence; assert `Duration::from_secs`.

## Performance opportunities

none applies — config resolution test.

## Tests and fixtures

Port as-is; keys and durations are the vectors.

## Open questions

none
