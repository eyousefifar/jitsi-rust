---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt
lang: kt
loc: 217
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: high
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTP, transport-cc]
rust_crates: [bytes, tokio, tracing]
perf_items: 3
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/AbsSendTime.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Event.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
---
## Purpose

Sends probing traffic for bandwidth estimation by two methods: retransmitting recently sent packets over RTX, or, when RTX is unavailable or the cache is too small, generating dummy padding packets on the bridge's own video SSRC. It implements the probing half of R-mx-003 (docs/02-media-plane.md#5): the estimator decides when and how much; this class turns a byte quota into packets (ProbingDataSender.kt:43-49).

## In the system

`RtpSenderImpl` is the only constructor site. It passes the outgoing `PacketCacher`'s cache, the RTX pipeline root, and the `AbsSendTime` node: RTX re-sends go through `RetransmissionSender`, dummy packets enter the main pipeline at `AbsSendTime` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:235-242; pipeline join RtpSenderImpl.kt:190-194, 176).

Two call paths exist. Path one, bwe2 (`GoogleCc2`): `GoogCcTransportCcEngine`'s probe timer invokes the `sendProbing` callback with `null` media SSRCs and the probe cluster as probing info (RtpSenderImpl.kt:125-133; engine timer and sizing at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt:324-338). Cluster decisions come from [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt]] and [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeController.kt]]. Path two, the padding loop: `RtpSenderImpl.sendProbing(mediaSsrcs, numBytes)` forwards explicit SSRCs with null probing info (RtpSenderImpl.kt:263-264), reached from `Transceiver.sendProbing` (Transceiver.kt:195) and `Endpoint` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:371-372), driven by jvb `BandwidthProbing` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt:122-124).

The upstream comment flags the threading: probing runs on the bandwidth-probing context rather than the sender's ordered executor (ProbingDataSender.kt:142-144). The Rust port must remove this split (see Rust design, R-mx-006).

## Behavior notes

1. On payload-type changes: an empty set clears the video types and disables RTX; otherwise any `RtxPayloadType` enables RTX and all `VideoPayloadType`s are collected (ProbingDataSender.kt:72-89).
2. `sendProbing` remembers the last non-null SSRC list and reuses it when called with null, so bwe2 probes replay the most recent media set (ProbingDataSender.kt:91-99).
3. When RTX is enabled, it walks the media SSRCs in order, spending up to the remaining byte budget on each, and stops early once the budget is met (ProbingDataSender.kt:101-118).
4. Any shortfall after the RTX phase is filled with dummy data (ProbingDataSender.kt:119-130).
5. Return value is the total bytes actually sent, which the engine reports back as `probeSent` (ProbingDataSender.kt:132; GoogCcTransportCcEngine.kt:335-336).
6. `sendRedundantDataOverRtx` asks the cache for `getMany(mediaSsrc, numBytes)`: a newest-first walk that clones packets while they fit the budget and stops at the first packet that does not fit (ProbingDataSender.kt:140-155; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt:88, 189-200).
7. Each retransmitted clone becomes a `PacketInfo` with `probingInfo` and `packetOrigin` = Probing when probing info is present, else Padding, and is pushed into the RTX pipeline (ProbingDataSender.kt:147-153; origin enum at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt:98-104).
8. Dummy state starts random: timestamp is a random 32-bit value, sequence number a random 16-bit value (ProbingDataSender.kt:157-158, 214-216).
9. `sendDummyData` returns zero bytes unless a video payload type and the local video SSRC are known (ProbingDataSender.kt:160-163).
10. Dummy packets are 12-byte fixed header plus at most 255 padding bytes, because the padding-length byte is 8 bits. The loop emits packets until fewer than 12 bytes remain (ProbingDataSender.kt:165-171).
11. Each dummy packet is a `PaddingVideoPacket` from the buffer pool with zeroed bytes, payload type from the first collected video type, the local SSRC, the current dummy timestamp and sequence number; the sequence increments per packet (ProbingDataSender.kt:173-184; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacket.kt:38-50).
12. After each `sendDummyData` burst, the dummy timestamp advances by 3000 ticks — one 33.3 ms frame at the 90 kHz video clock (ProbingDataSender.kt:186). The timestamp is constant within a burst — verified from source: the send loop reads `currDummyTimestamp` per packet and the `+= 3000` advance sits after the loop (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt:158-189).
13. `SetLocalSsrcEvent` for VIDEO sets the SSRC used for dummy packets (ProbingDataSender.kt:191-199).
14. Byte counters for RTX and dummy paths feed `debugState`; FULL mode adds ssrc, dummy counters, and payload types (ProbingDataSender.kt:66-68, 202-212).

## Rust design

Keep the class as one owned component of the sender: `struct ProbingDataSender { packet_cache: Arc<PacketCache>, rtx_sender: Sender<PacketInfo>, garbage_sender: Sender<PacketInfo>, rtx_supported: bool, video_pts: Vec<VideoPayloadType>, local_video_ssrc: Option<u32>, last_media_ssrcs: Vec<u32>, dummy_ts: u32, dummy_seq: u16, counters }`.

Threading change, safe by construction: both callers (the bwe2 timer task and the endpoint padding loop) submit a `ProbeRequest { ssrcs: Option<Vec<u32>>, bytes: usize, info: Option<ProbeClusterId> }` message to the sender's ordered endpoint task, which executes `send_probing` inline. This preserves upstream ordering semantics while removing the cross-thread mutation flagged at ProbingDataSender.kt:142-144 (R-mx-006; docs/10 S3). The return value travels back as the message's reply, so `GoogCcTransportCcEngine` can still report `probeSent`.

Dummy packet generation must keep the random initial timestamp and sequence (fact 8) and the 3000-tick burst increment (fact 12); receivers' jitter estimators see these as a real stream. Use the `rand` crate's seeded `SmallRng` per sender. Buffers come from the pool (`PaddingVideoPacket` port, S1). Byte accounting (facts 5, 7) must count the full packet length, matching `it.length` upstream.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5):

1. Allocations per probe byte: one buffer-pool clone per RTX retransmission (PacketCache.kt:195) and one pooled buffer per dummy packet (PaddingVideoPacket.kt:39). Zero-alloc is impossible — new packets must exist — but pool discipline keeps it off the heap.
2. Copies: each RTX packet is a full clone of a cached packet. Unavoidable: the original packet bytes may still be in flight. Dummy packets are zero-filled once (PaddingVideoPacket.kt:43).
3. Locks: the cache walk synchronizes per SSRC (ArrayCache.kt:213-219); under the ordered-task design this becomes uncontended.
4. Syscalls: none here; the send path batches at the socket layer (S2, elsewhere).
5. At 10x scale: a 3x-overshoot probe cluster on a 100-endpoint bridge emits thousands of packets in one timer tick; the burst must not block the media path. Submitting to the endpoint queue (not a shared executor) bounds this.
6. Techniques: S1 (pool), S3 (ordered handoff), M4 (keep libwebrtc pacing profile — probing burst shape is estimator-visible).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Route probe work through the endpoint's ordered queue instead of the probing thread | Removes cross-thread races on shared sender state; predictable ordering with media | low | Checklist item 3; upstream's own TODO says the same (ProbingDataSender.kt:142-144) |
| Pre-size the dummy packet batch and allocate all buffers in one pool burst | Fewer pool round-trips per probe cluster | low | Checklist item 4 analog: batch the setup work the timer tick already knows about |
| Reuse one scratch `PacketInfo` metadata for consecutive dummy packets | One struct alloc per dummy packet removed | low | Checklist item 1: only the buffer differs between dummy packets in a burst |

## Tests and fixtures

No upstream unit test exists for this class (`src/test` contains no ProbingDataSender test — verified by grep of the test tree). Acceptance tests to write: (a) RTX path with a filled cache asserts bytes sent, RTX origins, and budget stop; (b) fallback to dummy when RTX is unsignaled; (c) mixed fill when the cache is short; (d) dummy packet shape — 12-byte header, padding flag, payload type, random-start seq/timestamp, 255-byte cap; (e) null-SSRC reuse of `lastMediaSsrcs`. Fixture `rtp/`: one cached-packet set and one golden dummy padding packet (this satisfies the risk: high gate together with the tests).

## Open questions

1. Whether the timestamp constant within a dummy burst (fact 12) is load-bearing for estimator measurement; the port keeps upstream behavior either way. blocked: needs a pass over libwebrtc `PaddingPacket`/pacing behavior, and no libwebrtc checkout exists under `reference/` (reference/webrtc is webrtc-rs).
2. The exact bwe1 (classic) padding path through `BandwidthProbing` is out of this file's scope. resolved: see analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.md (corpus complete).
