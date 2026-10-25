---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt
lang: kt
loc: 786
kind: source
priority: 1
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: high
requirements: [R-mx-007]
touchpoints: [RTP, "AudioSourcesMap", "VideoSourcesMap"]
rust_crates: [bytes, lru, tracing]
perf_items: 3
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/SsrcCacheTest.kt"]
fixtures_needed: ["rtp/", "colibri-ws/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcLimitConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/AudioSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt]]"
---
## Purpose

The endpoint-side SSRC rewriting state machine. `SsrcCache` maps each remote source to a stable local send SSRC group, bounds the number of SSRCs one endpoint sees, and rewrites RTP and RTCP header fields in place so a remapped stream looks like a continuation of the SSRC the client already has. It also drives codec-level continuity (VP8/VP9 TL0PICIDX, AV1-DD frame numbers and template IDs) across SSRC switches.

## In the system

`Endpoint` is the only `SsrcRewriter` implementor and the only owner of the two concrete caches (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:143, 385, 390). It sizes them from `SsrcLimitConfig` (Endpoint.kt:385, 390). The send pipeline calls `videoSsrcs.rewriteRtp(packet, start)` and `audioSsrcs.rewriteRtp(packet)` in `preProcess`, and `rewriteRtcp` for sender reports (Endpoint.kt:337-363). `activate` runs when effective source constraints change, pre-populating slots before packets flow (Endpoint.kt:676-696). `sendAllMappings` resynchronizes the client after a bridge-channel reconnect (Endpoint.kt:641-642). `getMidBySsrc` is handed to the `Transceiver` for MID stamping (Endpoint.kt:317, 868-872), `unmapRtcpFbSsrc` reverses feedback SSRCs (Endpoint.kt:875), and `removeByOwner` drops slots on endpoint expiry (Endpoint.kt:989-990). `VpxUtils` supplies the rollover arithmetic used at SsrcCache.kt:647-711 (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]).

## Behavior notes

1. `SourceDesc` aligns audio and video source properties to `name/owner/videoType/ssrc1/ssrc2`; for video, `ssrc2` is the RTX SSRC of the first encoding, else -1 (SsrcCache.kt:51-77).
2. `RtpState` snapshots the last sequence number, timestamp, and codec state of one SSRC; `valid` marks that a first packet arrived. AV1 keeps a separate persistent state (SsrcCache.kt:82-103).
3. `SendSsrc.rewriteRtp` computes sequence, timestamp, and codec deltas once, on the first packet after a mapping or remap (`recv.hasDeltas`). When the old receive state is invalid it guesses the previous packet at seq-1, ts-960 ("guessing" comment, SsrcCache.kt:135-161).
4. After delta computation the rewrite edits the packet in place: SSRC, sequence number, timestamp, then codec deltas; both receive and send states update (SsrcCache.kt:167-174). A dropped packet updates only receive state (SsrcCache.kt:175-178).
5. `SendSource` pairs a primary and RTX send SSRC and gates sending on `started`: packets go out only after a `start=true` packet (keyframe start of frame for video; always true for audio) (SsrcCache.kt:205-246; start flag from Endpoint.kt:347-353).
6. The send-side map is an access-order `LRUCache<Long, SendSource>` keyed by primary receive SSRC, capped at `size` (SsrcCache.kt:313-317).
7. On a full cache, `getSendSource` remaps the eldest slot: it reuses that slot's send SSRCs *and* its mid ("the mid is bound to the slot... not to the source"), resets `hasDeltas` for the new source, and counts a remap (SsrcCache.kt:360-371). New slots draw two SSRCs from `getNextSendSsrc` and, with mid demux, get mid `"a0"`, `"v1"`, and so on (SsrcCache.kt:372-384).
8. `sendSsrcToMid` is a `ConcurrentHashMap` because the sender pipeline reads it lock-free while writes happen under the `sendSources` lock (SsrcCache.kt:293-298, 380-384, 395).
9. `rewriteRtp` creates a `ReceiveSsrc` via `findSourceProps` on first sight, then rewrites under `synchronized(sendSources)`. `notifyMappings` runs outside the lock (SsrcCache.kt:456-485). Any exception logs and drops the packet (SsrcCache.kt:479-482).
10. `rewriteRtcp` never activates a source (`allowCreate = false`). It rewrites the sender SSRC and, for SR, the RTP timestamp (SsrcCache.kt:185-193, 491-499).
11. `unmapRtcpFbSsrc` translates a send SSRC in feedback back to the receive SSRC and returns the owner endpoint id; unknown SSRCs stay untouched (SsrcCache.kt:507-535).
12. `activate` does a first pass over already-active sources so earlier list elements cannot evict them from the LRU, then creates the rest, then notifies remappings (SsrcCache.kt:412-431).
13. `AudioSsrcCache` allows create-on-packet (audio has no keyframes) and notifies `AudioSourceMapping` entries in an `AudioSourcesMap` message (SsrcCache.kt:567-598). `VideoSsrcCache` requires explicit `activate` and notifies `VideoSourceMapping` with primary, RTX, video type, and mid (SsrcCache.kt:603-627).
14. Codec continuity: VP8 rewrites TL0PICIDX only when the packet has it; VP9 rewrites TL0PICIDX only when present; AV1-DD rewrites frame number and template IDs and re-encodes the DD extension (SsrcCache.kt:640-784). The delta math comes from `VpxUtils` (SsrcCache.kt:647-660, 683-698).
15. `Endpoint.getNextSendSsrc` draws a random 32-bit value or increments from 777000001, rejecting collisions in a per-endpoint set (Endpoint.kt:400-405, 934-945).

## Rust design

Split into a `ssrc_cache` module in `crates/bridge`:

- `SourceDesc`, `RtpState`, `ReceiveSsrc`, `SendSsrc`, `SendSource` port as plain structs. `RtpState` replaces the nullable `codecState` with an enum `CodecState { Vp8 { tl0_index: u8 }, Vp9 { tl0_index: u8 }, Av1Dd { frame_num: u16, next_template_idx: u8 } }` so the type-checked downcasts (SsrcCache.kt:643-644, 733-734) become exhaustive matches.
- The `SsrcCache` trait keeps `find_source_props`, `notify_mappings`, `mid_prefix`, `allow_create_on_packet`; `AudioSsrcCache` and `VideoSsrcCache` are the two implementations, parameterized by capacity.
- Ownership and locks: the upstream design locks `sendSources` per packet because `rewriteRtp` (send pipeline), `activate` (allocation), `sendAllMappings` (message transport), and `removeByOwner` (expire) come from different threads. In the Rust port these live around one endpoint actor task per docs/07 section 4 item 4, so the cache is plain `HashMap` + `lru::LruCache` with no lock on the send path; external requests arrive as actor messages. `send_ssrc_to_mid` becomes part of the same state, read by the MID stamper through the endpoint task instead of a concurrent map.
- Rewriting stays zero-copy: `fn rewrite_rtp(&mut self, packet: &mut RtpPacket, start: bool) -> bool` edits header fields and the codec extension bytes in place, per docs/10#2 S4.
- Error handling replaces the catch-all of fact 9 with a typed `Result`; a rewrite failure still drops the packet, never corrupts state.
- The -960 timestamp guess of fact 3 ports verbatim; it is load-bearing for stream continuity after remaps and matches `RtpUtils` arithmetic ([[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt]]).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: the rewrite itself is zero, but `rewriteRtp` allocates a `remappings` list per call (SsrcCache.kt:457) and `findSourceProps` allocates while scanning conference sources (Endpoint.kt:904-916). Both can be zero with a `SmallVec` and a prebuilt SSRC-to-source index.
2. Copies: none; header and extension edits are in place (facts 4, 14).
3. Locks per item: one `synchronized(sendSources)` acquire per forwarded video/audio packet and per RTCP SR (SsrcCache.kt:461, 492). Removed by endpoint-actor ownership (Rust design).
4. Syscalls: none in this file.
5. At 10x scale: per-endpoint state is bounded by `size` (default 50) plus unbounded `receivedSsrcs` — the one unbounded map (SsrcCache.kt:306). With per-source create-on-packet for audio this grows with distinct senders seen; the port should cap it. The `SsrcCacheTest` churn harness (200k packets, 200 streams, SsrcCacheTest.kt:39-62) is the acceptance gate.
6. Applied techniques: S3 (lock-free ownership) and S4 (in-place rewrite). S1 does not apply (no buffer ownership here). S6 applies only to the notification path, owned by the BridgeChannelMessage record.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Endpoint-actor ownership replaces `synchronized(sendSources)` | Removes one uncontended-adjacent lock per forwarded packet | low | Checklist item 3: per-endpoint ordered processing (R-mx-006) already serializes send-path callers; cross-thread requests become messages (docs/10#2 S3) |
| Prebuilt SSRC-to-source index in the endpoint instead of scanning `mediaSources` per new SSRC (Endpoint.kt:904-916) | O(1) lookup on first packet of a source; removes scan allocations | low | Checklist item 1: first-packet cost currently walks all sources of all endpoints; spikes when many sources start at once |
| Cap `receivedSsrcs` and evict like the send LRU | Bounds memory under SSRC churn/attack | low | Checklist item 5: upstream leaves this map unbounded (SsrcCache.kt:306); a hostile or buggy sender can grow it without limit |

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/SsrcCacheTest.kt` wholesale: the 200k-packet, 200-stream churn loop with `PacketChecker` continuity verification (SsrcCacheTest.kt:32-62), and the mid-demux tests asserting stable slot mids across remaps (`a0` reused on remap) and null mids when demux is off (SsrcCacheTest.kt:64-101). Fixtures: `rtp/` VP8/VP9/AV1-DD sample packets with TL0PICIDX and DD extensions, and one `AudioSourcesMap`/`VideoSourcesMap` JSON pair from `colibri-ws/` for the notification shape. Risk high per docs/11 section 3.1 rule 4: both the tests and the fixtures above satisfy it.

## Open questions

1. Whether `unmapRtcpFbSsrc` needs an audio twin: `Endpoint` calls only `videoSsrcs.unmapRtcpFbSsrc` (Endpoint.kt:875). resolved: no twin needed — the unmapper is reached only for `RtcpFbPliPacket || RtcpFbFirPacket` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:1460-1479), both video keyframe requests whose media SSRC is always a rewritten video send SSRC; audio send SSRCs can never appear there, and a hypothetical match failure returns null and drops the packet, which matches upstream behavior for unknown SSRCs (SsrcCache.kt:507-530).
2. The eviction semantics of `LRUCache.eldest()` under access order: eldest is least recently *accessed*, and `getSendSource` touches the entry on lookup (SsrcCache.kt:353-354). Confirm the Rust `lru` crate matches this access-order semantics in the port test. blocked: the cache is jitsi-utils `LRUCache` (SsrcCache.kt:35) and jitsi-utils is not cloned under `reference/`, so the access-order claim cannot be confirmed from source; pin both sides in the port test (jitsi-utils LRUCache behavior via a golden trace, `lru::LruCache` get-promotes/peek-does-not).
