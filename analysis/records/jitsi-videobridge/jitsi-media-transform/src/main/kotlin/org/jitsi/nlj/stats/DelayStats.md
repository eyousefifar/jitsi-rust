---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/DelayStats.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/DelayStats.kt
lang: kt
loc: 41
kind: source
priority: 0
target: bridge
subsystem: media.observability
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: [RTCP]
rust_crates: [serde_json]
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/DelayStatsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/PacketTransitStats.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ColibriQueue.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
---
## Purpose

A delay histogram: buckets of millisecond delays with default edges 0, 5, 50, 500, and infinity. `PacketDelayStats` extends it with a counter for samples that had no timestamp (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/DelayStats.kt:23-41).

## In the system

The base class `BucketStats` comes from the external `jitsi-utils` dependency; its exact bucket semantics are outside this repo (unverified). Two consumers in `jvb`: `PacketTransitStats` tracks RTP and RTCP transit delay through the bridge (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/PacketTransitStats.kt:62-91), and `ColibriQueue` tracks the control-message processing delay (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ColibriQueue.kt:102). The JSON feeds the stats endpoints of R-mx-010.

## Behavior notes

1. Default thresholds are 0, 5, 50, 500, and `Long.MAX_VALUE` milliseconds (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/DelayStats.kt:29).
2. The bucket naming uses suffixes `_delay_ms` and `_ms` (DelayStats.kt:23-24). The exact JSON field layout is defined by `BucketStats` in jitsi-utils (unverified).
3. `PacketDelayStats.addUnknown()` counts samples without a timestamp and the JSON adds `packets_without_timestamps` (DelayStats.kt:33-40).

## Rust design

Port as a small `DelayStats` struct: fixed bucket edges `[0, 5, 50, 500, u64::MAX]`, an array of `u64` counters, and `add_delay(ms)` plus `add_unknown()`. Serialize with `serde_json` using the same key names (`packets_without_timestamps`). Keep the bucket edges as constants so the `/colibri/stats` output stays diff-comparable with upstream.

## Performance opportunities

None applies. One counter increment per packet at most; no allocations, no locks needed under per-endpoint ownership (docs/10-performance-playbook.md#5 items 1-3).

## Tests and fixtures

Port `DelayStatsTest` (jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/DelayStatsTest.kt). It covers bucket assignment and the unknown counter. No wire fixture needed.

## Open questions

1. The exact `BucketStats` JSON field names for the buckets. Resolve by reading jitsi-utils `BucketStats` (external clone or upstream) before porting the serializer; currently unverified. blocked: jitsi-utils BucketStats field names are not under reference/ (missing clone) — resolve before porting the serializer
