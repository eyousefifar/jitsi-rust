---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameProjection.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameProjection.java
lang: java
loc: 297
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-007, R-mx-006]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameProjection.kt]]"
---
## Purpose

Immutable description of how one accepted `VP8Frame` is rewritten onto the outgoing stream: a target SSRC, one RTP timestamp, one extended picture ID, one TL0PICIDX, and a sequence-number delta. `rewriteRtp` applies all of it to a packet in place. A `closedSeq` watermark lets the context seal a projection after an encoding switch so late packets of the old frame cannot overlap the next projection (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameProjection.java:25-86).

## In the system

Only `VP8AdaptiveSourceProjectionContext` creates instances: a seed projection from the initial `RtpState` (VP8AdaptiveSourceProjectionContext.java:85-87), then `createLayerSwitchProjection`, `createResetProjection`, and `createInLayerProjection` compute the projected coordinates and construct the projection (VP8AdaptiveSourceProjectionContext.java:407-471, 477-504, 511-573). The context stores the newest one in `lastVP8FrameProjection` (VP8AdaptiveSourceProjectionContext.java:327-331), calls `accept` per packet (VP8AdaptiveSourceProjectionContext.java:335), `rewriteRtp` per forwarded packet (VP8AdaptiveSourceProjectionContext.java:704), `close` when a layer switch leaves a frame incomplete (VP8AdaptiveSourceProjectionContext.java:428), and reads `getRtpState`/`rewriteRtcp` coordinates from it (VP8AdaptiveSourceProjectionContext.java:629-662).

This is the rewrite half of R-mx-007 (docs/02-media-plane.md#4.4): receivers must see a continuous SSRC/seq/timestamp/picture-ID space after the bridge drops frames and switches simulcast encodings.

## Behavior notes

1. State is fixed at construction except `closedSeq` (start -1, meaning open); the class is otherwise immutable, and thread safety comes from synchronizing on the associated `VP8Frame` (VP8FrameProjection.java:44-86, 191-210).
2. The seed constructor has no frame: it projects nothing and exists so `getLatestProjectedSequence`/`getEarliestProjectedSequence` return the raw `sequenceNumberDelta` from `RtpState` before any frame was accepted (VP8FrameProjection.java:97-104, 260-282).
3. `rewriteRtp` sets, in order: SSRC, RTP timestamp, sequence number (`seq + delta`, 16-bit wrap), then TL0PICIDX only when the packet carries one, then the extended picture ID. Every field is written inside the packet buffer; nothing is copied (VP8FrameProjection.java:137-179).
4. A time-series trace of every rewrite is emitted only when the trace logger is enabled (VP8FrameProjection.java:151-165).
5. `accept` first rejects packets whose SSRC or timestamp do not match the frame, then under the frame lock returns true while open, or when the packet's sequence number is older than `closedSeq` (VP8FrameProjection.java:191-210).
6. `close` sets `closedSeq` to the frame's latest known sequence number at close time; packets with sequence numbers at or after it are refused, so the gap left for the incomplete frame is never filled (VP8FrameProjection.java:284-296; used by VP8AdaptiveSourceProjectionContext.java:417-429).
7. `getEarliestProjectedSequence` and `getLatestProjectedSequence` rebase the frame's known sequence range by the delta, under the frame lock (VP8FrameProjection.java:260-282). The context uses them to order candidate "last" projections (VP8AdaptiveSourceProjectionContext.java:327-331).
8. `created` is the receive time of the first packet of the frame; layer-switch timestamp math uses it to space projected timestamps by wall-clock intervals (VP8FrameProjection.java:46-50, 253-258; VP8AdaptiveSourceProjectionContext.java:436-446).

## Rust design

`struct Vp8FrameProjection { frame: Option<Vp8FrameRef>, ssrc: u32, timestamp: u32, seq_delta: i16, picture_id: u16 (extended, 15-bit space), tl0_pic_idx: Option<u8>, created: Option<Instant>, closed_seq: AtomicI16 }`.

The projection borrows the frame rather than owning it: in the Rust design the projection context owns frames inside the `Vp8FrameMap`, and projections reference the current frame. Two options: store the frame index and look it up in the map, or `Arc<Mutex<Vp8Frame>>`. Prefer the map-index lookup, because the frame must stay addressable by picture ID for rewrite anyway (VP8AdaptiveSourceProjectionContext.java:690-704), and single-task ownership (R-mx-006) removes the `synchronized(frame)` locks: `accept`, `close`, and the sequence accessors become `&mut self`/`&self` plain methods.

`rewrite_rtp(&self, pkt: &mut Vp8Packet)` writes the five fields in place in the pooled buffer, matching S4 zero-copy discipline (docs/10-performance-playbook.md#2 S4). TL0PICIDX stays `Option` so the absent (-1) case never writes. Port `RtpUtils.applySequenceNumberDelta`/`applyTimestampDelta` once in the shared RTP math module; the projection record does not re-derive them.

`closed_seq` needs shared mutation only because upstream synchronized the frame across threads; under single-task ownership a plain `i16` sentinel (`i16::MIN` or an `Option<u16>`) replaces -1. The port must keep fact 6 exactly: closing fixes the watermark at the frame's latest known sequence number at close time.

Errors: `accept` returning false is control flow, not an error. No fallible operations exist here.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero. `rewriteRtp` writes fields in place; `accept` reads two (VP8FrameProjection.java:147-210).
2. Copies: zero. Header and VP8 descriptor fields are edited inside the pool buffer (docs/10#2 S4).
3. Locks per item: `accept` and the sequence accessors take the frame monitor per packet (VP8FrameProjection.java:199, 266, 278). Ownership removes them.
4. Syscalls: none.
5. At 10x scale: one projection per accepted frame, replaced on switches; at 100 endpoints with 30 fps that is a few thousand short-lived structs per second. Trivial if not boxed per packet.
6. Techniques: S4 (in-place rewrite) applies directly; S3 removes the monitor.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep projections as plain by-value structs in the frame map, not one heap object per accepted frame | Removes one allocation per accepted frame on the video path | low | Fixed shape, short lifetime; heap churn per frame is pure waste (docs/10#2 S1) |
| Trace logging via `tracing` lazy field evaluation | Removes the string/JSON construction cost of `rtp_vp8_rewrite` points when tracing is off | low | Upstream already gates on `isTraceEnabled` (VP8FrameProjection.java:151); keep the gate semantics identical |

## Tests and fixtures

Port `jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java`. The projection coordinates are asserted end-to-end through rewritten seq/timestamp/picture-ID values: in-order, out-of-order, delayed keyframes, layer switching, and the incomplete-frame gap (`twoStreamsSwitchingTest`, `delayedPartialKeyframeTest`, `largerFrameProjectionTest`, VP8AdaptiveSourceProjectionTest.java:298-723). No dedicated unit test exists for this class (no other test file in `jvb/src/test/java/org/jitsi/videobridge/cc/vp8/` — verified by listing the test package). No wire fixture required: the test drives the code with generated `Vp8Packet`s.

## Open questions

1. Whether any client depends on the projected TL0PICIDX incrementing per TL0 across layer switches rather than following the source stream's value. The context computes +1 per layer switch (VP8AdaptiveSourceProjectionContext.java:450-455). resolved: leave as-is — the port copies the upstream math verbatim; proving any client depends otherwise would need a simulcast-switch wire capture that does not exist, and parity is the standing rule.
2. The seed projection writes `sequenceNumberDelta = rtpState.maxSequenceNumber` (VP8AdaptiveSourceProjectionContext.java:85-87). resolved: see analysis/records/jitsi-videobridge/jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.md (corpus complete) — the context is constructed with the encoding's `RtpState` whose `maxSequenceNumber` is the highest seen for that encoding, so seeding the delta with it makes the first projected packet continue after the previous stream's high-water mark.
