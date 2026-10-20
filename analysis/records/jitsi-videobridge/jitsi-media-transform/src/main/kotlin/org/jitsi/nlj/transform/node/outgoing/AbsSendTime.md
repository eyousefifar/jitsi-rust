---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/AbsSendTime.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/AbsSendTime.kt
lang: kt
loc: 55
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTP, abs-send-time]
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AbsSendTimeHeaderExtension.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
---

## Purpose

Stamps the `abs-send-time` RTP header extension on every outgoing RTP packet. This is the legacy send-time signal that receivers use for delay-based bandwidth estimation when transport-cc is not negotiated. When the receiver supports transport-cc, the node does nothing.

## In the system

`RtpSenderImpl` constructs it once and places it in the outgoing RTP pipeline after the packet cache and before `MidStamper` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:141, 174-176). The RTX pipeline re-enters the main pipeline at this node, so retransmissions also get stamped (RtpSenderImpl.kt:190-194). `ProbingDataSender` uses this node directly as its `garbageDataSender`, so dummy padding packets get a send time too (RtpSenderImpl.kt:235-242). docs/02-media-plane.md:63 names this node in the header-extension group.

## Behavior notes

1. The node registers for `ABS_SEND_TIME` extension-id mapping updates through the stream store and caches the id (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/AbsSendTime.kt:31-35).
2. If the receiver supports transport-cc, `modify` returns the packet unchanged. The stream store sets `supportsTcc` true when any signaled payload type carries transport-cc rtcp-fb (AbsSendTime.kt:38; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:185).
3. When the extension id is known, the node reuses an existing extension slot or adds a 3-byte one, then writes the current `System.nanoTime()` (AbsSendTime.kt:40-45).
4. The 3-byte value packs 6 bits of seconds and 18 bits of sub-second fraction: `(nanos % 1e9) * 2^18 / 1e9` in the low bits, `seconds % 64` above (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AbsSendTimeHeaderExtension.kt:36, 46-52).
5. Stats expose the current extension id (AbsSendTime.kt:50-52).

## Rust design

A sync `ModifierNode` in the `bridge` pipeline. `struct AbsSendTime { ext_id: Option<u8> }`, updated from the negotiated extension map. `modify` reads the clock once per packet (`Instant`/`nanos` from a monotonic source; `System.nanoTime` is monotonic in the JVM, so `quanta::clock` or `std::time::Instant` matches). Reuse the parsed-extension API of the Rust `RtpPacket` (see the [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]] record): get-or-add a 3-byte extension and write the 24-bit value in place. No allocation besides the possible extension slot growth inside the pooled buffer.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): one 3-byte in-place write per packet; no copies, locks, or syscalls; at 10x scale nothing here breaks. Technique S4 (in-place header edit) already governs the design.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache the packed-second base and only recompute the fraction per packet | Negligible CPU, removes a divide | low | Checklist item 1: per-packet arithmetic is already near-zero; only do it if profiles show the clock math |

## Tests and fixtures

No upstream unit test exists for this node (unverified: none found under `src/test/.../outgoing/`). Acceptance is the shared `abs-send-time` wire check: a golden RTP packet with a correctly packed 24-bit timestamp, covered by the send-pipeline integration fixture (`rtp/`). Reason for empty `tests_to_port`: upstream has no dedicated test file for this class.

## Open questions

none
