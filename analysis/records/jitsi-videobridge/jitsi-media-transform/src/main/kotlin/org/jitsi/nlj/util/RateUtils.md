---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RateUtils.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RateUtils.kt
lang: kt
loc: 40
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RateUtilsKtTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/DataSize.kt]]"
---

## Purpose

Four infix helpers that convert between `DataSize`, `Bandwidth`, and `Duration`: how long a payload takes to send at a rate, and how much can be sent in a time span. They exist for call-site readability (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RateUtils.kt:21-29).

## In the system

The only main-tree consumer is `KeyframeCost.intervalAt`, which computes the interval at which one keyframe costs a target fraction of the source bitrate: `keyframeSize atRate budget` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt:54). That interval feeds `KeyframeRequester.sourceWideLimit`, the 15 percent keyframe-budget discipline of docs/02-media-plane.md and docs/10-performance-playbook.md M5 (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt:302-306). The `Bandwidth in Duration` direction currently has no main-tree caller. unverified: no other consumer found by grep of the whole clone.

## Behavior notes

1. `howLongToSend(size)` returns `size` unchanged. It is readability sugar only (RateUtils.kt:30).
2. `DataSize.atRate(bw)` returns `Duration.ofNanos((bits / (bps / 1e9)).toLong())`. The division runs in `Double` (RateUtils.kt:32-35).
3. `howMuchCanISendAtRate(bw)` returns `bw` unchanged (RateUtils.kt:37).
4. `Bandwidth.in(time)` returns `DataSize((bps * (time.seconds + time.nano / 1e9)).toLong())`. Seconds and nanos are combined in `Double` before the truncating cast (RateUtils.kt:39-40).
5. Worked example from the test suite and `KeyframeRequesterTest`: 480000 bits at 15 percent of 1.2 Mbps yields a 2666 ms interval (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt:227-245).

## Rust design

Free functions on the `DataSize` and `Bandwidth` newtypes ported from their own records ([jitsi-videobridge:.../util/DataSize.kt], [jitsi-videobridge:.../util/Bandwidth.kt]):

- `fn at_rate(size: DataSize, bw: Bandwidth) -> std::time::Duration` computed with integer arithmetic `nanos = bits as u128 * 1_000_000_000 / bps as u128`, saturating to `Duration::MAX`. This matches the upstream `Double` formula for all realistic magnitudes (bits < 2^53) and cannot panic. The ported unit test must assert the 480000/1.2 Mbps example from fact 5.
- `fn in_span(bw: Bandwidth, t: Duration) -> DataSize` = `bits = bps as u128 * t.as_nanos() / 1_000_000_000`.
- The two identity helpers (`howLongToSend`, `howMuchCanISendAtRate`) are dropped. In Rust, `size.at_rate(bw)` reads clearly without them. This is safe because they are no-ops (facts 1, 3).

No async, no errors, no I/O.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) zero allocations, pure arithmetic. (2) zero copies. (3) no locks. (4) no syscalls. (5) at 10x scale nothing changes; the call runs once per keyframe-budget recalculation, not per packet. (6) none applies; this is not on the packet path.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | pure arithmetic off the packet path; no hot-path cost exists to remove (docs/10#5 item 6) |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RateUtilsKtTest.kt`. It is a pure-math test; no fixture needed.

## Open questions

- The exact sub-nanosecond rounding of the upstream `Double` division versus the Rust integer formula can differ on adversarial inputs. Resolve by asserting equality on the ported test vectors; if any differ, replicate the `Double` formula instead.
