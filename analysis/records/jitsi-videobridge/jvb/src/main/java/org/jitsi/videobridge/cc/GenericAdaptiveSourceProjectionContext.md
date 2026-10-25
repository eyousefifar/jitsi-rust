---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/GenericAdaptiveSourceProjectionContext.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/cc/GenericAdaptiveSourceProjectionContext.java
lang: java
loc: 349
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RtpState.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ParsedVideoPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt]]"
---
## Purpose

The fallback projection context for non-scalable codecs, non-simulcast VP8, and any codec without a dedicated context. It has two qualities: suspended (-1) or on (0). On resume it drops everything until a keyframe, then rewrites sequence numbers and timestamps so the suspend/resume gap is invisible at the RTP level (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/GenericAdaptiveSourceProjectionContext.java:27-48).

## In the system

Only `AdaptiveSourceProjection.getContext` constructs it, in two cases: a VP8 packet without temporal-layer index or picture ID, and any non-VP8/VP9/AV1-DD packet type. It rebuilds it whenever the payload type changes (AdaptiveSourceProjection.java:276-293, 330-342). The class comment warns that sequence-number continuity alone may not give fluid playback when a codec has its own discontinuity signals, such as VP8 picture IDs; that case needs a codec context (GenericAdaptiveSourceProjectionContext.java:45-48). Upstream marks the class thread-safe (GenericAdaptiveSourceProjectionContext.java:50) via `synchronized` on the mutable methods.

## Behavior notes

1. State: `needsKeyframe` starts true; `maxDestinationSequenceNumber` and `maxDestinationTimestamp` seed from the incoming `RtpState`; `sequenceNumberDelta` and `timestampDelta` start uninitialized (GenericAdaptiveSourceProjectionContext.java:64-103, 111-122).
2. `accept` with `targetIndex == RtpLayerDesc.SUSPENDED_INDEX` suspends: it raises `needsKeyframe` and rejects the packet (GenericAdaptiveSourceProjectionContext.java:142-147).
3. While `needsKeyframe` is set, a packet the bridge cannot parse (not a `ParsedVideoPacket`) is accepted immediately, on the hope that the receiver will PLI if it needs more (GenericAdaptiveSourceProjectionContext.java:154-163).
4. The first parsed keyframe after suspension resumes the stream: it fixes `sequenceNumberDelta` so this packet becomes `maxDestinationSequenceNumber + 1` in the destination space (GenericAdaptiveSourceProjectionContext.java:164-187).
5. Every accepted packet goes through `maybeInitializeTimestampDelta` once: if the source timestamp is not newer than the last sent timestamp, the destination jumps `maxDestinationTimestamp + 3000` (one 30 Hz frame at 90 kHz); otherwise the delta starts at zero (GenericAdaptiveSourceProjectionContext.java:198-200, 241-260).
6. Acceptance updates the destination maxima with wraparound-safe comparisons (GenericAdaptiveSourceProjectionContext.java:202-220).
7. `rewriteRtp` applies both deltas in place. It writes each field only when the value changes (GenericAdaptiveSourceProjectionContext.java:278-306). SSRC is never rewritten here — verified: no SSRC write exists anywhere in the cc package (grep of jvb/src/main/java/org/jitsi/videobridge/cc for setSSRC/ssrc assignment finds only the `rtpState.ssrc` seed at GenericAdaptiveSourceProjectionContext.java:117), so in the non-rewriting generic path the egress SSRC equals the source SSRC; only Endpoint-level SSRC rewriting (Endpoint.kt:345-358) changes it downstream.
8. `rewriteRtcp` accepts every SR unchanged (GenericAdaptiveSourceProjectionContext.java:316-320).
9. `getRtpState` returns the destination maxima with the context's SSRC, enabling the next context to continue the stream (GenericAdaptiveSourceProjectionContext.java:322-327).
10. `getDebugState` is a stub with an upstream "TODO: export more state" (GenericAdaptiveSourceProjectionContext.java:338-348).

## Rust design

`struct GenericProjectionContext` implementing `ProjectionContext`. Fields: `ssrc: u32`, `needs_keyframe: bool`, `payload_type: u8`, `max_dest_seq: u16`, `max_dest_ts: u32`, `seq_delta: i16`, `ts_delta: i32`, `ts_delta_initialized: bool`. Deltas keep the signed 16/32-bit wraparound semantics of `RtpUtils` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt:54-109); the Rust port of `RtpUtils` owns that arithmetic, this record does not re-derive it. Drop every `synchronized`: the context is owned by one endpoint task (R-mx-006). The `keyframe` predicate on the incoming packet comes from the `ParsedVideoPacket`-equivalent trait in `bridge::pipeline`. Keep fact 3 exactly: unparseable codecs resume blind rather than stall forever.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet are zero except the trace/debug lambda objects passed to the logger (GenericAdaptiveSourceProjectionContext.java:180-184, 222-225, 229-230, 302-305); no data copies (fields are edited in place per fact 7); one monitor acquire per packet from `synchronized accept` plus another from `rewriteRtp`; no syscalls; at 10x scale nothing grows (fixed-size state).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Remove `synchronized` (all methods) in favor of endpoint-task ownership | One lock acquire per accepted packet removed | low | The accept path is already serialized per endpoint (R-mx-006); the lock defends against nothing (docs/10#2 S3) |
| Make trace/debug log arguments lazy without allocating a closure (macro syntax or pre-formatted guard) | Zero allocation per packet in the common path | low | Java allocates a lambda per call even when trace is off; pure waste on the packet path (docs/10#5 item 1) |

## Tests and fixtures

No dedicated upstream test class exists for this context. `jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt` drives suspend/resume through `BitrateController` -> `PacketHandler` -> `AdaptiveSourceProjection` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt:144-156), which is the closest oracle. Port that test plus targeted Rust unit tests for facts 4, 5, and 7 (delta initialization and in-place rewrite). No wire fixture is required for the unit tests; `fixtures_needed` is empty because the state machine is pure.

## Open questions

1. Whether any production codec actually reaches the generic context with a parseable `ParsedVideoPacket` whose keyframe detection matters (H264 is the likely case). resolved: no parser exists for H264 in this tree — `VideoParser`'s dispatch covers only VP8, VP9 and AV1-DD payload types (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:79-100), so an H264 packet is never retyped into a keyframe-aware `ParsedVideoPacket` and the generic context's keyframe detection never fires for it; there are no H264 parser records to wait for.
