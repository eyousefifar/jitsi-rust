---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/PacketTransitStats.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/stats/PacketTransitStats.kt
lang: kt
loc: 149
kind: source
priority: 1
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: ["RTP", "RTCP"]
rust_crates: [prometheus, serde_json]
perf_items: 1
tests_to_port: []
fixtures_needed: ["stats/transit-stats.json"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/PacketExtensions.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/JitterStats.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/PacketTransitStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/DelayStats.kt]]"
---

## Purpose

Bridge-wide end-to-end packet transit measurement. `packetSent(packetInfo)` is called at the last hop of the outgoing chains — `Endpoint.doSendSrtp` and `Relay`'s sender — and bins the time from `receivedTime` to send for RTP and RTCP separately (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/PacketTransitStats.kt:34-40, 77-102; Endpoint.kt:618; Relay.kt:672).

## In the system

Both callers sit at the egress boundary described in [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]] and the Relay record. The RTP/RTCP discrimination reuses the byte-probe helpers `looksLikeRtp`/`looksLikeRtcp` from PacketExtensions (PacketTransitStats.kt:84, 93; the PacketExtensions record cites exactly these lines). The JSON stats feed the legacy stats surface (`statsJson`), and Prometheus histograms feed `/metrics`. `BridgeJitterStats` and `PacketDelayStats` come from jitsi-media-transform.

## Behavior notes

1. All collection is behind three config switches (`videobridge.stats.transit-time.enable-json|enable-prometheus|enable-jitter`); when all are off, `packetSent` returns immediately (PacketTransitStats.kt:41-50, 79-81). Each stat object exists only when its switch is on (62-75).
2. Delay is computed from `packetInfo.receivedTime` to now in whole milliseconds; a null `receivedTime` counts as "unknown" in both the JSON and Prometheus stats (83, 89-92, 97-100).
3. Only packets that look like RTP or RTCP are binned; other packet types are ignored (84-101).
4. Jitter accounting (`bridgeJitterStats.packetSent`) runs only for RTP with a known delay (86-88). The jitter algorithm lives in `BridgeJitterStats` (jitsi-media-transform), not here.
5. `statsJson` emits `e2e_packet_delay` with cumulative-right RTP/RTCP histograms and optional `overall_bridge_jitter` (104-126).
6. Prometheus histograms have fixed buckets 0, 5, 50, 500 ms plus a counter for unknown-delay packets (129-148). The counter help text reads "Number of packets without an unknown delay" — an upstream wording bug (line 140).
7. The class comment fixes the contract: Endpoint and Relay are the last places aware of a PacketInfo; that is why this state is static/global (34-39).

## Rust design

A global `PacketTransitStats` with three lazily-created sub-stats gated by the same config keys. `packet_sent(&PacketInfo)` stays a free function called from the endpoint and relay egress paths. Bin delay with the same bucket edges: JSON side keeps upstream's `PacketDelayStats` bucket layout (port it), Prometheus side uses the four fixed buckets. Millisecond truncation (`toMillis`) is kept — changing to sub-ms would shift every histogram and break comparability with upstream dashboards. The clock is injected for tests.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the `enabled` early-out as a single `AtomicBool` load; skip the RTP/RTCP byte probes when disabled | Zero cost when stats off (JSON transit stats are ON by default (reference.conf:262 `enable-json = true`); only prometheus/jitter variants are off) | low | Checklist 3: this runs once per sent packet (Endpoint.kt:618); the probe is two byte reads, the clock read dominates — when enabled, keep exactly one `Instant::now` |

No allocation per packet in upstream (bucket update is an array increment); keep it that way. S1-S9 otherwise do not apply.

## Tests and fixtures

No upstream unit test. Acceptance: unit test with injected clock covering RTP/RTCP binning, null-receivedTime counting, the disabled fast path, and a golden `stats/transit-stats.json` matching `statsJson` (cumulative-right format).

## Open questions

none.
