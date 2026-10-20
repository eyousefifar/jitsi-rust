---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeBudgetConfig.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeBudgetConfig.kt
lang: kt
loc: 42
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: [PLI, FIR]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt]]"
---

## Purpose

Three config values that bound the source-wide keyframe request interval by the measured cost of a keyframe to the source. Shared by [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]] (applies the bound) and the receive side (measures the cost), so no measurement runs when the bound is off (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeBudgetConfig.kt:22-26).

## In the system

`KeyframeRequester.sourceWideLimit` reads `maxBitrateFraction` and `maxInterval` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt:286-305). `VideoBitrateCalculator` gates its per-SSRC cost trackers and `getKeyframeCost` on `enabled` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:119-123, 167-170). docs/10-performance-playbook.md#4 M5 requires porting this budget discipline exactly; docs/02-media-plane.md:141 states the rule (rate limits and a keyframe-cost budget per receiver and per source).

## Behavior notes

1. Keys: `jmt.keyframe.budget.enabled` (Boolean), `jmt.keyframe.budget.max-bitrate-fraction` (Double), `jmt.keyframe.budget.max-interval` (Duration), read from `JitsiConfig.newConfig` via metaconfig (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeBudgetConfig.kt:27-42).
2. Defaults: `enabled = false`, `max-bitrate-fraction = 0.15`, `max-interval = 4 s` (jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:88-100).
3. The interval is never shorter than `source-wide-min-interval` and never longer than `max-interval`, unless the floor itself is longer (reference.conf:92-95).

## Rust design

A `KeyframeBudgetConfig` struct loaded once at startup from the bridge config (docs/07 section 3.2 `config` crate), passed by reference to the keyframe requester and the bitrate calculator. Upstream reads the properties lazily through metaconfig delegates; the port snapshots them at startup. This is safe because there is no runtime-reload requirement for these keys (unverified whether upstream expects hot reload; the values are only consulted when a request is sent, KeyframeRequester.kt:286).

## Performance opportunities

None applies. Three scalar reads, consulted once per keyframe request sent, not per packet.

## Tests and fixtures

No dedicated upstream test; behavior is covered by the budget contexts of `KeyframeRequesterTest.kt` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]). `decision: port` with an empty `tests_to_port` is covered there: the port acceptance test is that the config keys and defaults of facts 1-2 load identically.

## Open questions

none
