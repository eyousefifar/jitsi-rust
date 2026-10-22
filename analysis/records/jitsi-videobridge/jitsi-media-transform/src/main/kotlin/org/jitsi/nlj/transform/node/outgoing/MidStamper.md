---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt
lang: kt
loc: 73
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamperTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/SdesHeaderExtension.kt]]"
---

## Purpose

Stamps the `sdes:mid` RTP header extension on outgoing packets using a per-SSRC mid supplied by a callback. Under SSRC rewriting, the receiving client demuxes forwarded media by mid. This disables Chrome's payload-type demux fallback, the trigger for the audio-demux wedge (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt:26-36).

## In the system

`RtpSenderImpl` places it in the shared portion of the outgoing RTP pipeline, directly after `AbsSendTime`, which is where the RTX pipeline joins. Both media packets and retransmissions get the same mid (RtpSenderImpl.kt:176-179). The mid is resolved from the already-rewritten SSRC, which is stable per slot, so primary and RTX SSRCs of a slot resolve to the same mid (MidStamper.kt:31-36). The callback defaults to a function returning null (RtpSenderImpl.kt:96-98); the endpoint layer supplies the real lookup (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:317, 868-872). docs/02-media-plane.md:63 names this node.

## Behavior notes

1. The node registers for the `MID` extension-id mapping and caches the id (MidStamper.kt:42-48).
2. `modify` returns the packet unchanged when the mid extension was not negotiated or the callback returns no mid for the packet's SSRC (MidStamper.kt:51-54).
3. It stamps only when no mid extension is already present. The upstream comment explains why: extensions were stripped earlier in the pipeline, so an existing mid means this bridge (or RTX re-use of the same packet) already stamped it (MidStamper.kt:56-58).
4. Stamping allocates a mid-length extension slot and writes the SDES text value; `numStamped` counts stamps (MidStamper.kt:59-62).
5. Stats expose the extension id and stamp count (MidStamper.kt:67-70).

## Rust design

A sync `ModifierNode`: `struct MidStamper { ext_id: Option<u8>, stamped: u64, mid_by_ssrc: Arc<dyn Fn(u32) -> Option<&str> + Send + Sync> }`. The SSRC-keyed lookup stays a callback owned by the endpoint, mirroring upstream ownership (Endpoint supplies it; R-mx-007 rewriting context). Stamp = get-or-skip a parsed mid extension, then write the SDES bytes. Because the mid string is ASCII (SDES semantics), `mid.len()` in bytes equals the char count used upstream. The duplicate-stamp guard (fact 3) must be kept: RTX re-sends reuse a `PacketInfo` that may already carry the mid.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): one extension add per packet (one in-buffer shift), one string lookup per packet, no locks or syscalls. At 10x scale the SSRC lookup is a hash hit; nothing breaks first. S4 applies; the strip-encode deferral idea is recorded on the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt]] record.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Resolve the mid once per slot and cache `(ssrc, mid)` pairs in a small per-endpoint map instead of calling back into endpoint code per packet | Removes one cross-layer closure call per packet | low | Checklist item 3: the callback crosses from the pipeline into endpoint state each packet; slot SSRCs are stable so the binding changes rarely |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamperTest.kt`. It covers: stamping for a mapped SSRC with mids of assorted lengths ("0" to the 16-byte one-byte-header maximum, odd lengths exercising the padding path), no stamping for an SSRC without a mapping, and no stamping when the mid extension was not negotiated (MidStamperTest.kt:55-91). It does not cover the duplicate-stamp guard; the port should add that case. Fixture `rtp/`: one forwarded RTP packet with a stamped sdes:mid for golden-byte checks.

## Open questions

none
