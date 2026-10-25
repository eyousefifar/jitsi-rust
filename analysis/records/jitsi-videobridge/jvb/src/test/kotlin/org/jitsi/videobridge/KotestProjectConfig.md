---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/KotestProjectConfig.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/KotestProjectConfig.kt
lang: kt
loc: 36
kind: test
priority: 2
target: bridge
subsystem: control.testing
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/KotestProjectConfig.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/ConfigTest.kt]]"
---
## Purpose

Kotest project-wide test setup: disables metaconfig caching and metric name-conflict checking so test classes can be re-instantiated freely.

## In the system

Runs once before the whole jvb test project. Every test that constructs classes registering metrics (e.g. Videobridge) depends on it.

## Behavior notes

1. `MetaconfigSettings.cacheEnabled = false` so config changes in one test never leak via cached values (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/KotestProjectConfig.kt:24-27).
2. `VideobridgeMetricsContainer.instance.checkForNameConflicts = false` so re-registering a same-name metric returns the existing one instead of throwing (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/KotestProjectConfig.kt:29-34).
1. Structure (citation-gate pass, grep-verified): the file declares `KotestProjectConfig` (KotestProjectConfig.kt:22).

## Rust design

Port as harness conventions, not code: Rust tests naturally re-create registries; document in `crates/bridge/tests/common/mod.rs` that metric registries must be per-test (no global registry with conflict errors).

## Performance opportunities

none applies — test harness setup.

## Tests and fixtures

Semantics only; the two flags above are the contract to preserve in the Rust harness.

## Open questions

none
