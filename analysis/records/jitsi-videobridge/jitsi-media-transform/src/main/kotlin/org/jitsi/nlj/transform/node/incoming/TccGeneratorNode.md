---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt
lang: kt
kind: source
loc: 257
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: high
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTCP, transport-cc]
rust_crates: [bytes, tokio]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNodeTest.kt"]
fixtures_needed: ["rtcp/transport-cc-feedback.bin"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/LossListener.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/TccHeaderExtension.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/LastChunk.kt]]"
---

## Purpose

Generates transport-cc feedback (RFC 8888 predecessor, `RTCP TransportFeedback` FCI) for every RTP packet this endpoint receives that carries the transport-cc sequence number header extension. It records arrival times in a sequence-keyed window and emits `RtcpFbTccPacket`s to the sender roughly every 100 ms. It also derives receive-side loss from sequence gaps and notifies `LossListener`s. This is the receive-side half of R-mx-003; the sender-side consumer is [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]].

## In the system

`RtpReceiverImpl` constructs it with the RTCP sender callback and places it in the common RTP path right after SRTP decrypt, before `RemoteBandwidthEstimator` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:115, 227-228). TCC enablement comes from signaling: `onRtpPayloadTypesChanged` sets `enabled = streamInformation.supportsTcc`, and `onRtpExtensionMapping(TRANSPORT_CC)` captures the extension id (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt:75-82; store contract at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:56-80). Loss listeners are wired from the endpoint: `Transceiver` registers `endpointConnectionStats.incomingLossTracker` through `RtpReceiverImpl.addLossListener` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:157-158; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:155-157). Generated feedback packets go out on the endpoint's RTCP sender path; remote senders' bridges feed them into their `ClassicTransportCcEngine` (its record covers the consumer side).

## Behavior notes

State: `packetArrivalTimes` (a `TreeMap` from 64-bit extended sequence to arrival `Instant`), `windowStartSeq`, feedback sequence counter `currTccSeqNum`, `lastTccSentTime`, a `BitrateTracker` (1 s window, 10 ms bucket), and counters, all guarded by one `lock` (TccGeneratorNode.kt:55-73).

1. `observe` returns immediately when TCC is not signaled. Otherwise it reads the 16-bit TCC sequence from the header extension and extends it to 64 bits with `RtpSequenceIndexTracker.update`, so wraparound cannot confuse the map (TccGeneratorNode.kt:84-94; extension read at jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/TccHeaderExtension.kt:35; tracker at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt:27).
2. Before inserting, if every map entry is older than `windowStartSeq`, the map is cleared. Upstream notes Chrome instead keeps older sequences to replay on reordering (TccGeneratorNode.kt:122-127).
3. Loss notification for listeners (TccGeneratorNode.kt:129-157): the first packet ever notifies `packetReceived(false)`; a packet newer than the previous max notifies `packetLost(gap)` for the gap count then `packetReceived(false)`; a packet older than the window or absent from the map notifies `packetReceived(true)` — treated as previously reported lost, with a comment that corner cases exist. Large tcc jumps are not squelched (TccGeneratorNode.kt:141-142).
4. `windowStartSeq` tracks the minimum seen sequence; inserts use `putIfAbsent`, so a retransmission keeps its first arrival time (TccGeneratorNode.kt:159-164).
5. Send trigger `isTccReadyToSend`: at least 100 ms since the last send, or at least 20 ms with a marked packet (frame boundary). The first check ever initializes `lastTccSentTime` and returns false, delaying the first feedback by one interval (TccGeneratorNode.kt:165-167, 225-238).
6. `buildFeedback` uses `windowStartSeq` as base sequence and the first in-window arrival time as base time via `SetBase` (TccGeneratorNode.kt:171-183). It walks the tail map; when `AddReceivedPacket` returns false (delta over 16 bits, sequence regression, or packet full) it flushes the current packet and starts a new one seeded with that sequence (TccGeneratorNode.kt:185-199; false conditions at jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt:112-143).
7. The next window starts after the last reported sequence: `windowStartSeq = lastSeq + 1` (TccGeneratorNode.kt:209-211).
8. The media SSRC of the feedback is the SSRC of the packet that triggered the send, so multi-SSRC simulcast produces per-trigger-SSRC feedback packets (TccGeneratorNode.kt:91, 166, 171-180).
9. Sending more than one feedback packet in one trigger is counted and logged at info (TccGeneratorNode.kt:202-208).
10. `sendTcc` invokes the constructor callback, then updates counter, `lastTccSentTime`, and the feedback bitrate tracker (TccGeneratorNode.kt:217-223).
11. `addLossListener`/`removeLossListener` mutate the listener list under the same `lock` as `addPacket` (TccGeneratorNode.kt:100-115, 121).
12. Stats expose `num_tcc_packets_sent`, `tcc_feedback_bitrate_bps`, `tcc_extension_id`, `num_multiple_tcc_packets`, `enabled` (TccGeneratorNode.kt:242-256).
13. `trace` executes its closure directly; per-packet tracing cost is only the closure build (TccGeneratorNode.kt:240).

## Rust design

Port as a sync observer stage owned by the endpoint task. Keep the exact wire output; GCC senders depend on the packet format and on the 100 ms/20 ms cadence (docs/10-performance-playbook.md M4).

- `struct TccGeneratorNode { arrival_times: BTreeMap<u64, Instant>, window_start: i64, fb_seq: u16, last_sent: Option<Instant>, listeners: Vec<LossListener>, ... }`. `BTreeMap<u64, Instant>` removes the boxed `Long` keys and autoboxing of the Kotlin `TreeMap<Long, Instant>`.
- Extended sequence numbers reuse the ported `RtpSequenceIndexTracker` (same module as the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]] index math; docs/07#3.3 ports it by hand).
- The send decision stays packet-arrival driven. No timer is needed (docs/10#2 S7 does not apply; upstream has no timer either).
- The lock disappears: `addPacket` runs on the endpoint task, and listener registration happens at wiring time before the pipeline starts. If late registration must be supported, keep a `tokio::sync::Mutex` only around `listeners`; the arrival map stays task-owned (R-mx-006).
- The feedback builder is ported with `RtcpFbTccPacketBuilder` in `crates/protocol` (shared with the sender-side engine); `build()` draws its buffer from the bridge buffer pool (docs/10#2 S1).
- Errors: malformed extension data cannot occur here (a fixed 2-byte read); parse failures of the surrounding RTP header are handled upstream in `RtpParser`.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): 1. Per packet: one `TreeMap` insert with boxed key, plus optional feedback-builder allocations; can be zero-alloc with `BTreeMap<u64, _>` and a reusable builder. 2. Copies: one serialization per feedback packet; amortized over ~100 packets. 3. One lock acquire per packet and per listener iteration; both removable. 4. No syscalls (callback hands the packet to the RTCP path). 5. At 10x scale the tree stays one feedback window (~100-200 entries); nothing breaks first. 6. S1, S3 apply.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `BTreeMap<u64, Instant>` instead of `TreeMap<Long, Instant>` | Removes per-insert key boxing and pointer chasing on every received packet | low | Checklist 1: the hot path allocates today; primitive keys make it allocation-free (docs/10#2 S1) |
| Endpoint-task ownership replaces the per-packet `synchronized(lock)` | Removes one lock acquire per packet and per listener pass | low | R-mx-006 orders all pipeline work per endpoint; the lock exists only for listener registration races (docs/10#2 S3) |
| Reusable feedback builder + pooled output buffer | Removes builder and buffer allocation per feedback packet (~10 per second per endpoint) | low | S1 buffer-pool discipline; feedback packets are fixed-shape |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNodeTest.kt` (346 lines). It uses a `FakeClock` and a captured-packets list, and covers: TCC disabled (no feedback emitted), feedback generation with the 100 ms interval and marked-packet 20 ms early send, loss listener notification including previously-reported-lost recovery, and multi-packet feedback splits (test structure at lines 29-80). Fixture `rtcp/transport-cc-feedback.bin` (also used by the sender-side engine record) pins the wire bytes for cross-checking.

## Open questions

- Fact 8 uses the triggering packet's SSRC as media SSRC. With simulcast, feedback for sequences of other SSRCs may ride on a packet labeled with the latest SSRC. Confirm whether senders key on the FCI media SSRC or the feedback sequence space; resolve by checking `ClassicTransportCcEngine.mediaPacketSent` keying (its record, fact 8) against this behavior in an integration test.
