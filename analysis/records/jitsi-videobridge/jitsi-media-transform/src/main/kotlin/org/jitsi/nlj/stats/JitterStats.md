---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/JitterStats.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/JitterStats.kt
lang: kt
loc: 97
kind: source
priority: 0
target: bridge
subsystem: media.observability
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/JitterStatsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/PacketTransitStats.kt]]"
---
## Purpose

RFC 3550 interarrival jitter: `J(i) = J(i-1) + (|D| - J(i-1))/16` over consecutive packets in arrival order. `BridgeJitterStats` reuses the same filter to measure jitter added inside the bridge (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/JitterStats.kt:25-97).

## In the system

`IncomingStatisticsTracker` holds one `JitterStats` per receive pipeline and feeds it `packetSentTimestamp` and `packetReceivedTime` per packet; the value lands in the receiver statistics snapshot (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt:150, 218, 298-301). `PacketTransitStats` in `jvb` uses `BridgeJitterStats` for the in-bridge jitter metric (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/PacketTransitStats.kt:75).

## Behavior notes

1. The filter runs on the first packet's successors only; the first packet just seeds the previous timestamps (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/JitterStats.kt:38-50).
2. `D` is computed as the difference of two send-to-receive Duration offsets, in arrival order, not sequence order (JitterStats.kt:29-35, 60-69).
3. The arithmetic uses whole milliseconds: `abs(delta.toMillis())` truncates sub-millisecond precision (JitterStats.kt:82).
4. RTP timestamp wraps are not handled; upstream marks this with a TODO (JitterStats.kt:67).
5. The sent timestamp must already be converted to a millisecond-scale clock by the caller; upstream states this in the field docs (JitterStats.kt:29-34). The conversion lives in the caller (unverified).
6. `BridgeJitterStats.packetSent` uses the packet's bridge-arrival time (`receivedTime`) as "sent" and the send time as "received", so the filter measures internal delay variation (JitterStats.kt:90-97).

## Rust design

Port as `JitterStats { jitter: f64, prev_sent: Option<Instant>, prev_recv: Option<Instant> }` with a free function `calculate_jitter` for the filter, so the test ports directly. Keep facts 3 and 4 verbatim (millisecond truncation, no wrap handling) so reported jitter matches upstream bit for bit; both quirks are cosmetic for stats output, and matching them avoids re-answering open questions later. Use integer milliseconds internally (`i64`) to make the truncation explicit. No async, no I/O, no crates.

## Performance opportunities

None applies. A few arithmetic ops per packet, no allocation, no locks (docs/10-performance-playbook.md#5 items 1-4).

## Tests and fixtures

Port `JitterStatsTest` (jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/JitterStatsTest.kt). It covers the filter and the first-packet seeding. No fixture needed.

## Open questions

1. Where `packetSentTimestamp` is converted from the RTP timestamp to wall-clock milliseconds. Resolve by reading the `IncomingStatisticsTracker` call path once its record exists; currently unverified. resolved: the IncomingStatisticsTracker record exists in the corpus — its call path documents the ms conversion (corpus complete)
