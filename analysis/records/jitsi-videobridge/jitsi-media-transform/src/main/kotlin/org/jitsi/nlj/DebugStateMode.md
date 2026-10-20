---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/DebugStateMode.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/DebugStateMode.kt
lang: kt
loc: 27
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: [serde]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]"
---

## Purpose

Three-value enum that selects how much detail `debugState` dumps produce: FULL for manual debugging, STATS for stats/metric collection such as rtcstats, SHORT for the most important information only (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/DebugStateMode.kt:18-27).

## In the system

It parameterizes every `debugState(mode)` method in the tree: the transceiver aggregates its parts with it (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:346-352), the sender gates queue and running state behind FULL (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:349-361), and the receiver, stream store, probing sender, and node visitors branch on it (DebugStateMode usages in those files). The jvb layer threads it from `AbstractEndpoint.debugState` up through conferences and the debug REST surfaces (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt). It feeds the operations surface of R-mx-010.

## Behavior notes

1. Exactly three values: FULL, STATS, SHORT, with the meanings above (DebugStateMode.kt:18-27).
2. Producers choose detail per mode; for example the sender emits queue state and the running flag only in FULL (RtpSenderImpl.kt:350-354). The transceiver itself passes the mode through unchanged (Transceiver.kt:346-352).

## Rust design

`enum DebugStateMode { Full, Stats, Short }` in `bridge::pipeline`, `Copy + Clone`. Debug output serializes with `serde_json` only when a dump is requested; it never runs per packet (R-mx-010). Keep the three-way split because rtcstats consumers depend on STATS containing what they read; SHORT backs the conference/endpoint listing.

## Performance opportunities

None applies. The enum is not on the data path; only the dump builders consult it (docs/10-performance-playbook.md#5 item 6). The rule worth keeping: dump building is pull-only.

## Tests and fixtures

No upstream test targets the enum itself. `decision: port` with empty `tests_to_port`: acceptance is covered by the debug/stats REST surface tests written for the R-mx-010 records, which assert the FULL/STATS/SHORT shapes.

## Open questions

none
