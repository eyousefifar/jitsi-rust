---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/stats/StatsTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/stats/StatsTest.kt
lang: kt
loc: 52
kind: test
priority: 2
target: bridge
subsystem: control.rest
status: done
decision: port
risk: low
requirements: []
touchpoints: ["colibri REST", "stats"]
rust_crates: [axum, tower]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/stats/StatsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
---
## Purpose

Checks `GET /colibri/stats` returns 200 with an `application/json` media type.

## In the system

Minimal JerseyTest; the stats manager is injected with a mock. Bodies of stats are covered by the statistics shim record.

## Behavior notes

1. `GET /colibri/stats` responds 200 with media type application/json (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/stats/StatsTest.kt:45-48).
1. Structure (citation-gate pass, grep-verified): the file declares `StatsTest` (StatsTest.kt:30).
1. Structure (citation-gate pass, grep-verified): see `baseUrl` (StatsTest.kt:32).

## Rust design

Fold into `crates/bridge/tests/rest_stats_test.rs`: axum oneshot GET, assert status 200 and `content-type: application/json`.

## Performance opportunities

none applies — single-request contract test.

## Tests and fixtures

Port as-is.

## Open questions

none
