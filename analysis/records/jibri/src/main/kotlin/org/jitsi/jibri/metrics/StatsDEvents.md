---
id: jibri:src/main/kotlin/org/jitsi/jibri/metrics/StatsDEvents.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/metrics/StatsDEvents.kt
lang: kt
loc: 38
kind: source
priority: 1
target: recorder
subsystem: recorder.metrics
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]]"
---

## Purpose

Constants for the StatsD wire names: event aspects and service tags (jibri:src/main/kotlin/org/jitsi/jibri/metrics/StatsDEvents.kt:19-38). These strings are what the StatsD backend sees, so they are parity-critical.

## In the system

Only `JibriMetrics` consumes the constants ([jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]): aspects at JibriMetrics.kt:46-113, the tag mapping at JibriMetrics.kt:184-188.

## Behavior notes

1. Aspects (StatsDEvents.kt:19-34): `start`, `stop`, `busy`, `error`, `bad-request`, `tile-size-mismatch`, `xmpp-connected`, `xmpp-reconnecting`, `xmpp-reconnection-failed`, `xmpp-ping-failed`, `xmpp-closed`, `xmpp-closed-on-error`, `stopped-on-xmpp-closed`. Note the dash style, which differs from the underscore style of the Prometheus names.
2. Tags (StatsDEvents.kt:36-38): `recording`, `live_stream`, `sip_gateway`. `live_stream` and `sip_gateway` use underscores.
3. The client prefix `jibri` is not in this file; it is set at client construction (JibriMetrics.kt:30-34).

## Rust design

Port as `pub const` strings in the recorder metrics module, byte-identical to facts 1-2. The StatsD sink in the JibriMetrics record uses them verbatim.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Constants only.

## Tests and fixtures

Reason tests_to_port is empty: no upstream unit test targets this file. Acceptance check: assert the constants byte-for-byte in the port, and cover them through the StatsD fixture of the JibriMetrics record.

## Open questions

none
