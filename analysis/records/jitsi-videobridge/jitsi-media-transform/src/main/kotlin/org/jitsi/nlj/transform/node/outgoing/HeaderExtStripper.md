---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt
lang: kt
loc: 73
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-002, R-mx-006, R-mx-007]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtEncoder.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/HeaderExtensionHelpers.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtpExtensions.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
---

## Purpose

Removes hop-by-hop RTP header extensions before forwarding media downstream. The bridge keeps only extensions the receiving endpoint needs: `ssrc-audio-level` and `video-orientation` always, plus the AV1 dependency descriptor for AV1 packets. This strips upstream senders' extensions that belong to the incoming leg, not the outgoing leg.

## In the system

`RtpSenderImpl` places it first among the outgoing transformation nodes, before the packet cache, AbsSendTime, and MidStamper (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:140, 174-176). Because it runs before `PacketCacher`, cached retransmission copies also carry the stripped set. `MidStamper` relies on this ordering: it assumes extensions were already stripped when it checks for an existing mid (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt:56-58).

## Behavior notes

1. The node tracks two retained-id sets: `retainedExts` for the default types and `retainedExtsWithAv1DD`, which adds the AV1 dependency descriptor id (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt:32-33).
2. At construction it registers mapping handlers for the default types and for `AV1_DEPENDENCY_DESCRIPTOR`. A handler invoked with a null id (extension not negotiated) adds nothing (HeaderExtStripper.kt:36-48).
3. `addRtpExtensionToRetain` extends the retained type set at runtime; mapping handlers fire only on registration, so types added later resolve on the next mapping update (HeaderExtStripper.kt:50-52).
4. `modify` picks the AV1-inclusive set when the packet is an `Av1DDPacket`, else the default set, and calls `removeHeaderExtensionsExcept(retained)` (HeaderExtStripper.kt:54-62; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt:260).
5. The default retained types are `SSRC_AUDIO_LEVEL` and `VIDEO_ORIENTATION` (HeaderExtStripper.kt:67-72; extension URNs at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtpExtensions.kt:52, 99).
6. Upstream TODO: extensions that were never signaled should also be retained. The port keeps current behavior: unsignaled non-default extensions are dropped (HeaderExtStripper.kt:59).
7. `addRtpExtensionToRetain` is exposed up through `RtpSenderImpl` and `Transceiver` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:374-375; Transceiver.kt:232-233). The only jvb caller is Octo `Relay`, which retains `RtpExtensionType.VLA` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:289).

## Rust design

A sync `ModifierNode`. `struct HeaderExtStripper { retained: [Option<u8>; N], retained_av1: ..., types: EnumSet<RtpExtensionType> }` — resolve negotiated ids from the endpoint's extension map. The strip is an in-place compaction of the parsed extension list followed by one payload-left-shift when bytes were removed; the Rust `RtpPacket` view should expose `retain_extensions(ids)` mirroring `removeHeaderExtensionsExcept`. Keep the AV1 distinction by checking the packet's parsed codec kind, mirroring the `Av1DDPacket` downcast. Wire-compat note: the retained set is receiver-visible; keep it exactly (fact 5) or stock clients lose audio-level and rotation metadata.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): no allocation, one in-buffer compaction per packet, no locks or syscalls. At 10x scale the shift cost is bounded by extension-block size; nothing breaks first. S4 applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Mark the extension view dirty and defer the byte compaction to the encoder stage, so strip + stamp + encode do one shift instead of two | One payload shift per packet removed on the mid-stamping path | low | Checklist item 2: strip (shift) followed by MidStamper add (shift) followed by encode (shift) memmoves the payload three times; a parsed-view model with one final serialize collapses this to one |

## Tests and fixtures

No dedicated upstream test exists (unverified: none found in `src/test/.../outgoing/`). Acceptance fixture under `rtp/`: one RTP packet carrying mixed extensions, asserted to keep only audio-level/video-orientation after the node, and one AV1 packet keeping the dependency descriptor. Reason for empty `tests_to_port`: upstream has no test file for this class.

## Open questions

none
