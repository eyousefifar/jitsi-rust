---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt
lang: kt
loc: 149
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AbsSendTimeHeaderExtension.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacket.kt]]"
---

## Purpose

Receive-side bandwidth estimation for legacy senders. When the remote endpoint signals REMB support but not transport-cc, this node reads the abs-send-time header extension of every received RTP packet, feeds a delay-based Google-CC estimator, and produces REMB packets telling the sender the estimated bandwidth (docs/02-media-plane.md#5 items 1-4).

## In the system

`RtpReceiverImpl` constructs it and places it on the RTP path after the TCC generator and before the post-decrypt audio-level reader (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:116, 229). Its `createRemb()` is the "additional packets" supplier of the RR generator, so REMB packets ride along with receiver reports (RtpReceiverImpl.kt:130-134). RTT arrives through `RtpReceiverImpl.onRttUpdate` (RtpReceiverImpl.kt:355-356). The estimator itself is `GoogleCcEstimator.kt`; this node is only the wiring, the enabling rule, and the REMB serialization.

## Behavior notes

1. Enabled exactly when the negotiated payload types signal REMB support and not transport-cc support: `enabled = supportsRemb && !supportsTcc`, re-evaluated on every payload-type change (RemoteBandwidthEstimator.kt:55-60, 85-88).
2. The abs-send-time extension ID comes from the stream information store callback; before it is known, every observed packet counts toward `numPacketsWithoutAbsSendTime` and nothing else happens. The estimator is a lazy `GoogleCcEstimator`; loss is never reported to it, so only its delay-based part runs (RemoteBandwidthEstimator.kt:61, 63-67, 81-84, 105, 120).
3. Per received packet with the extension: `processPacketArrival(now, absSendTime, receivedTime, sequenceNumber, originalLength)` then an immediate `feedbackComplete(now)` — receiver-side estimation treats each packet as its own feedback event. `originalLength` is the pre-processing length captured at PacketInfo creation (RemoteBandwidthEstimator.kt:105-118; PacketInfo.kt:118).
4. The SSRC set of the stream is an LRU set of at most 8 SSRCs, and every REMB packet reports all of them (RemoteBandwidthEstimator.kt:68-75, 90-92, 118, 142).
5. `SetLocalSsrcEvent` for video records the local SSRC used as the REMB sender SSRC (RemoteBandwidthEstimator.kt:94-98, 140).
6. `createRemb` returns null when disabled, when the extension ID is unknown, or when the estimator has no valid estimate yet (bandwidth below zero); otherwise it builds an `RtcpFbRembPacket` with the current estimate and the SSRC list. `onRttUpdate` forwards the RTT into the estimator (RemoteBandwidthEstimator.kt:130-148).
7. Stats expose the extension ID, enabled flag, REMBs created, and packets seen without abs-send-time (RemoteBandwidthEstimator.kt:123-128).

## Rust design

Observer node `RemoteBandwidthEstimator { enabled: bool, ast_ext_id: Option<u8>, bwe: GoogleCcEstimator, ssrcs: LruSet<u32, 8>, local_ssrc: u32, counters }` on the endpoint receive task. The store callbacks become event variants from the negotiation state (facts 1-2); recompute `enabled` on payload-type updates. `create_remb() -> Option<RtcpFbRembPacket>` is called by the RR-generation tick (S7 timer batching); the packet type comes from `crates/protocol` RTCP models. Port the estimator from its own record. Keep the enable rule byte-exact: a TCC-capable sender must never receive REMB from this node (docs/02-media-plane.md#5 item 4; double-estimation would fight the sender's own GCC).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet: none of note (header-extension read plus estimator update; the extension is a 3-byte fixed read). Copies: none. Locks: the synchronized SSRC set becomes owned state (one hash-set insert per packet). Syscalls: none. At 10x scale the disabled path is one boolean check per packet (TCC endpoints). Technique: S3; M4 (GCC quality depends on the abs-send-time pacing profile kept intact — the port must not batch or coalesce arrivals before the estimator).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the disabled (TCC) path to a single boolean check; construct the estimator lazily on first enable | Zero estimator work per packet for all TCC endpoints, which are the majority | low | Mirrors upstream's lazy `bwe` and early return (RemoteBandwidthEstimator.kt:58, 67, 103); estimation is the expensive part, gating is free (docs/10#2 S3) |

## Tests and fixtures

Port `RemoteBandwidthEstimatorTest.kt`. Fixture need: a small RTP capture with abs-send-time extensions (`fixtures/rtp/`) to drive arrival timing through the estimator, plus a synthetic REMB packet to compare `createRemb` output. Verify the enable rule with both negotiation combinations.

## Open questions

- The `getCurrentBw < 0.bps` "no valid value" sentinel depends on `BandwidthEstimator` internals (BandwidthEstimator.kt:194 region); confirm the port's estimator exposes the same not-yet-valid state rather than 0. Resolve when porting `GoogleCcEstimator.kt`.
