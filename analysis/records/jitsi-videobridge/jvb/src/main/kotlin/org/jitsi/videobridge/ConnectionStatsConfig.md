---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ConnectionStatsConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/ConnectionStatsConfig.kt
lang: kt
loc: 32
kind: source
priority: 1
target: bridge
subsystem: control.endpoint
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ConnectionStatsConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
---

## Purpose

Config for periodic connection-statistics messages to endpoints: `videobridge.connection-stats.enabled` and `.interval` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ConnectionStatsConfig.kt:23-27). Companion-object properties, metaconfig-cached.

## In the system

`Endpoint` reads both: when `enabled`, it schedules a `PeriodicRunnable` at `interval` that sends `EndpointConnectionStats` JSON to the endpoint over the bridge channel (Endpoint.kt:416-418). The stats content itself lives in nlj (`EndpointConnectionStats`, own record). No other consumers found in main (grep: Endpoint.kt only).

## Behavior notes

1. Two properties: `enabled` (Boolean), `interval` (Duration), from `videobridge.connection-stats.*` in `JitsiConfig.newConfig` (ConnectionStatsConfig.kt:23-27).
2. No defaults declared in the file; absence surfaces as a metaconfig error at first access (ConnectionStatsConfig.kt:23-27, unverified for the exact error surface).
3. The gate is checked once when the endpoint's transport connects and the runnable is created (Endpoint.kt:416-418); toggling config later does not affect running endpoints.

## Rust design

Two fields on the bridge config struct (`connection_stats_enabled: bool`, `connection_stats_interval: Duration`), read at endpoint setup; the periodic sender is a timer branch on the endpoint task (R-mx-010). Keep the exact config keys for deployment parity.

## Performance opportunities

None applies. Read-once config gate (docs/10-performance-playbook.md#5 items 1-6).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

## Tests and fixtures

No upstream test. Cover key parsing in config tests. The interval behavior is covered by the EndpointConnectionStats record's tests.

## Open questions

none
