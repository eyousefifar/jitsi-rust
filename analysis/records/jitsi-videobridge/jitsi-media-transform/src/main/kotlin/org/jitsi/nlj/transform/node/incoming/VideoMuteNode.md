---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoMuteNode.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoMuteNode.kt
lang: kt
kind: source
loc: 32
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt]]"
---

## Purpose

Marks every incoming video packet for discard when the endpoint is force-muted. It is a pure observer: it sets `shouldDiscard` on the `PacketInfo` and counts. Downstream nodes do the actual dropping.

## In the system

`RtpReceiverImpl` constructs it and places it in the common RTP path before SRTP decrypt (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:124, 226-227). The control path is: `Endpoint.updateForceMute` calls `transceiver.forceMuteVideo`, which calls `rtpReceiver.forceMuteVideo`, which sets `videoMuteNode.forceMute` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:538-543; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:338-343; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:322-323). The audio equivalent is the `forceMute` flag of [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt]]. The flag set here is consumed by `RtxHandler` (early RTX drop) and finally by `DiscardableDiscarder` on the video path, which rewrites the loss away (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtxHandler.kt:66-73; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt:39-41).

## Behavior notes

1. Non-video packets are ignored (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoMuteNode.kt:13-14).
2. When `forceMute` is true, a video packet gets `shouldDiscard = true` and the muted counter increments (VideoMuteNode.kt:15-18).
3. Placement before SRTP decrypt means muted packets still get decrypted; only the RTX path can skip work on them (RtxHandler.kt:66-73; unverified whether the SRTP node also skips decryption for `shouldDiscard` packets — see `SrtpTransformer`).
4. Stats expose `num_video_packets_discarded` and `force_mute` (VideoMuteNode.kt:21-29).

## Rust design

A field on the receive pipeline struct: `force_mute_video: bool` checked in the same per-packet match that types the packet. Keep it as its own stage for pipeline parity with upstream, but the logic is one branch. No allocations, no locks; the flag is set by a control-plane message on the endpoint task, so no atomics are needed (R-mx-006). Decision `port`: trivial, but the ordering relative to SRTP decrypt and to the discarder matters for wire behavior.

## Performance opportunities

None applies. The node does one type check and one boolean store per packet; there is nothing to remove (docs/10-performance-playbook.md#5 items 1-4: zero allocations, zero copies, zero locks, zero syscalls). One design note for the port: do not add a lock or channel around the flag.

## Tests and fixtures

No upstream test targets this node directly (unverified: none found under `jitsi-media-transform/src/test/`). Cover it in the Rust receive-pipeline integration test: set force-mute, feed a video packet, assert the packet is discarded and the counter increments. `tests_to_port` is empty for this reason; the integration test is the written gate required by docs/11 section 3.1 rule 2.

## Open questions

none
