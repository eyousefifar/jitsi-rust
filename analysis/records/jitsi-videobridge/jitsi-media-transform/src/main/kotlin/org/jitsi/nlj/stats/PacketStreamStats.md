---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketStreamStats.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketStreamStats.kt
lang: kt
loc: 96
kind: source
priority: 0
target: bridge
subsystem: media.observability
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: [RTP, RTCP]
rust_crates: [serde_json]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketStreamStatsNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
---
## Purpose

Rate and volume counters for one packet stream: current bitrate, current packet rate, total bytes, total packets (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketStreamStats.kt:29-96).

## In the system

`PacketStreamStatsNode` wraps it as a pipeline observer and is the main constructor site, one per direction (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketStreamStatsNode.kt:29-45). The rate trackers come from `BitrateCalculator`'s configured window and bucket size (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:274-285). Snapshots flow into `RtpReceiverStats` and `TransceiverStats` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:356-363; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:311-315; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:325). `Relay` reads the bitrate and packet-rate fields for relay load reporting (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:1007-1023).

## Behavior notes

1. `update(lengthInBytes)` advances both trackers with one wall-clock read, plus the two totals (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketStreamStats.kt:50-58).
2. Totals are `AtomicLong`, so updates are safe from any thread (PacketStreamStats.kt:43-48).
3. Snapshot JSON keys are exactly `bitrate_bps`, `packetrate`, `total_bytes`, `total_packets` (PacketStreamStats.kt:83-88).
4. `getBitrateBps` exists only to expose the inline `Bandwidth` class to Java callers (PacketStreamStats.kt:90-94).

## Rust design

Port as `PacketStreamStats { bitrate: RateTracker, packet_rate: RateTracker, bytes: AtomicU64, packets: AtomicU64 }` with the same `snapshot() -> Snapshot` and the same JSON keys for R-mx-010 parity. The rate trackers are the ones from the `BitrateCalculator` port (same window and bucket); keep one `now` parameter threading through `update` so the port can inject time in tests. Under endpoint-task ownership the atomics can become plain counters; keep `AtomicU64` only if the stats reader runs on another task.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): one call per packet; the cost is the tracker updates and one `System.currentTimeMillis` (fact 1).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Pass the receive timestamp from `PacketInfo` instead of reading the clock in `update` (fact 1) | Removes one clock syscall per packet per stats node | low | The timestamp already exists on the packet (`receivedTime`); a second read is duplicate work on the hot path (docs/10#5 item 4) |

## Tests and fixtures

No upstream unit test targets this file; it is covered indirectly through pipeline tests. The port adds a small table test for tracker windows and totals, and the JSON keys are asserted in the stats-endpoint tests. That is the written reason for an empty `tests_to_port` (docs/11 section 3.1 rule 2).

## Open questions

1. The default `windowSize` and `bucketSize` values behind `BitrateCalculator`'s config defaults. Resolve when the BitrateCalculator record is written; currently unverified. resolved: BitrateCalculator defaults are in reference.conf: bitrate-calculator default-window-size = 5 seconds / default-bucket-size = 100 ms; transient ones 1 second / 20 ms (jitsi-media-transform/src/main/resources/reference.conf:14-21)
