---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/VideobridgeConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/VideobridgeConfig.kt
lang: kt
kind: source
loc: 38
priority: 1
target: bridge
subsystem: control.config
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
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetrics.kt]]"
---

## Purpose

Holds three bridge-wide switches: the initial drain mode, and two log-redaction flags for remote addresses and colibri HTTP headers.

## In the system

`initialDrainMode` seeds `Videobridge.drainMode` at construction (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java:431) and seeds the drain gauge in `VideobridgeMetrics` (metrics/VideobridgeMetrics.kt:36). `redactRemoteAddresses` and `redactColibriHttpHeaders` gate what `Conference` writes into the colibri2 `endpoint-stats` blocks it builds (Conference.java:371-376).

## Behavior notes

1. `initialDrainMode` reads `videobridge.initial-drain-mode`, default `false` (VideobridgeConfig.kt:24-26; reference.conf:419).
2. `redactRemoteAddresses` reads `videobridge.redact-remote-addresses`, default `true` (VideobridgeConfig.kt:29-31; reference.conf:425-426).
3. `redactColibriHttpHeaders` reads `videobridge.redact-colibri-http-headers`, default `true` (VideobridgeConfig.kt:34-36; reference.conf:428-429).
4. All three are companion `val` delegates: one cached read per process (VideobridgeConfig.kt:23-37).

## Rust design

Three fields on the bridge config struct: `initial_drain_mode: bool`, `redact_remote_addresses: bool`, `redact_colibri_http_headers: bool`, with the upstream defaults. Drain mode then becomes runtime state seeded from it. Redaction is a logging and stats-field concern only; it changes no wire compatibility surface because stats are for operators, and the port keeps the same default (on) for privacy parity.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Three constants; no data path (docs/10-performance-playbook.md#5) |

## Tests and fixtures

No upstream test targets this file (worklist has no `test_of` entry; unverified beyond the worklist). The port test asserts the three defaults. No fixture.

## Open questions

- None.
