---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketCacher.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketCacher.kt
lang: kt
loc: 42
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTP, RTCP, NACK]
rust_crates: [bytes]
perf_items: 2
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt]]"
---
## Purpose

The send-pipeline observer that records every forwarded video packet into a retransmission cache. When a NACK arrives, the handler reads the missing packets back out of this cache and resends them as RTX. The node itself is a thin `ObserverNode` wrapper around the util `PacketCache`.

## In the system

Constructed once in `RtpSenderImpl` and placed in `outgoingRtpRoot` between the header-extension stripper and abs-send-time (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:139, 174-176). Two consumers read the same underlying cache: `NackHandler`, built from `outgoingPacketCache.getPacketCache()` (RtpSenderImpl.kt:196), and `ProbingDataSender`, constructed with `packetCache = outgoingPacketCache.getPacketCache()` (RtpSenderImpl.kt:236). docs/02-media-plane.md#3.4 lists this pair as the bridge's NACK answer ("`PacketCacher` + `RetransmissionRequesterNode`").

## Behavior notes

1. It is an `ObserverNode`: observe, never modify, always forward (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketCacher.kt:22-27; Node.kt:453-460).
2. `observe` inserts the packet as a `VideoRtpPacket` view into `PacketCache`, which clones the packet and owns the clone; by default it caches only video packets, 500 per SSRC (PacketCacher.kt:25-27; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt:24-37, 76).
3. `stop` stops the cache (flush = return all cached buffers) before the node-level stop (PacketCacher.kt:29-32; PacketCache.kt:96-101).
4. The node embeds the cache's stats directly (not in a sub-block) so per-class aggregation works (PacketCacher.kt:38-41).
5. Position matters: it sits before abs-send-time and the RTX junction, so retransmitted packets re-enter the pipeline after it and get fresh timestamps (RtpSenderImpl.kt:174-185).

## Rust design

One observer stage in the send stage list holding a `RetransmissionCache` (the port of `PacketCache`, see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]): per-SSRC 500-slot rings of pooled buffers, cloned-on-insert ownership, 15 s idle-SSRC expiry. NACK handling moves to the endpoint task, which can query the cache directly — no lock, because producer (send stage) and consumer (RTCP feedback handling) are the same task (R-mx-006). `stop` becomes an explicit flush before task drop; buffer return also happens via `Drop`. Keep the insertion point identical (fact 5) so RTX re-entry after abs-send-time is preserved.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) upstream allocates one packet clone per cached (video) packet — unavoidable for retransmission (the original buffer is freed after send); the port makes that clone a pooled-buffer move. (2) One copy per cached packet is the wire requirement (RTX needs the bytes later). (3) Upstream's `PacketCache` is a synchronized map plus synchronized `RtpPacketCache`; single-task ownership removes both locks (PacketCache.kt:31-33, 119-133). (4) No syscalls. (5) At 10x: 500 packets per SSRC times SSRC count bounds memory; the first wall would be clone bandwidth on lossy large conferences, which is the price of NACK support. (6) S1, S3.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache slots own pooled buffers; insert clones into the pool, not the heap | Removes heap allocation per forwarded video packet | low | docs/10#2 S1: clone count is fixed by NACK semantics; allocator churn is not |
| Single-task ownership of the cache (no synchronized map/ring) | Removes two lock acquisitions per cached packet plus lock on NACK reads | low | docs/10#2 S3: producer and consumer are the same endpoint task (R-mx-006) |

## Tests and fixtures

No dedicated upstream test for `PacketCacher`; its behavior is covered by the RTX/NACK module harnesses and `EndToEndHarness` semantics (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]] record). Port those and add a focused Rust test: insert N packets, NACK a range, assert RTX output equals the cached bytes with the original payload. No new fixtures beyond shared `rtp/`. `decision: port` with empty `tests_to_port` is the written reason: coverage comes from the sender harness, not a unit test.

## Open questions

1. Whether audio packets must ever be cached (upstream default predicate is video-only, fact 2). resolved: no — the only `PacketCache` construction uses the default `{ it is VideoRtpPacket }` predicate (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketCacher.kt:23; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt:32) and its only consumer is the video RTX path (`NackHandler`, RtpSenderImpl.kt:196), so no audio retransmission path exists through the bridge; the Rust port caches video only.
