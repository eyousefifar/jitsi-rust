---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusConfig.kt
lang: kt
loc: 47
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
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitor.kt]]"
---

## Purpose

Config for the endpoint connection-status monitor: first-transfer timeout, max inactivity limit, and check interval (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusConfig.kt:24-42). Notable: two keys still read the **legacy** config source first (`org.jitsi.videobridge.EndpointConnectionStatus.*`, milliseconds) before the new keys.

## In the system

The only consumer is `EndpointConnectionStatusMonitor` (singleton object; its record covers the timer logic). Values are read at class-init/first-access time and back the monitor's constants.

## Behavior notes

1. `firstTransferTimeout`: legacy key `org.jitsi.videobridge.EndpointConnectionStatus.FIRST_TRANSFER_TIMEOUT` (Long millis from `legacyConfig`) takes precedence, then `videobridge.ep-connection-status.first-transfer-timeout` (Duration) (EndpointConnectionStatusConfig.kt:24-30).
2. `maxInactivityLimit`: same dual-source pattern with `MAX_INACTIVITY_LIMIT` (EndpointConnectionStatusConfig.kt:31-37).
3. `intervalMs`: new key only, `videobridge.ep-connection-status.check-interval` (Duration converted to millis) (EndpointConnectionStatusConfig.kt:38-42).
4. Singleton `config` instance (EndpointConnectionStatusConfig.kt:43-46).

## Rust design

Three fields on the bridge config. The port must keep the legacy-key precedence for the first two (fact 1-2): deployments in the wild set the legacy dotted keys. Parse legacy as millis into the same `Duration`. No defaults in-file; mirror upstream's missing-key error.

## Performance opportunities

None applies. Read-once config (docs/10-performance-playbook.md#5 items 1-6).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

## Tests and fixtures

No upstream test. Add config tests: legacy key wins over new key for the first two properties (facts 1-2); Duration-to-millis conversion on `check-interval` (fact 3).

## Open questions

none
