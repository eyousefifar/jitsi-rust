---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/AudioLevelListener.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/AudioLevelListener.kt
lang: kt
loc: 29
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [audio-level]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/AudioLevelListener.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt]]"
---

## Purpose

One-method callback interface. It reports the audio level of a received audio RTP packet to the owner and lets the owner discard that packet by returning true (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/AudioLevelListener.kt:19-28).

## In the system

`AudioLevelReader` holds it and calls it per audio packet on the receive pipeline, only after silence-discard and force-mute checks pass; a true return sets `packetInfo.shouldDiscard` and counts as a "ranking" discard (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt:43, 91-97). The level passed is `(127 - level)` converted to a positive long (AudioLevelReader.kt:95).

`RtpReceiverImpl` installs an anonymous implementation that forwards to `eventHandler.audioLevelReceived` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:118-121). The chain reaches `Endpoint.audioLevelReceived`, which calls `conference.levelChanged` on the same thread and requires the conference code not to block (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:1305-1310). `RelayedEndpoint` does the same; the relay's own transceiver logs a warning and returns false (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt:253-255; jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:1233-1241). This is the speech-activity path of docs/02-media-plane.md#6 item 5.

## Behavior notes

1. Signature: `onLevelReceived(sourceSsrc: Long, level: Long): Boolean`. True means discard the packet without forwarding (AudioLevelListener.kt:28).
2. The default handler returns false, so levels are observed but never discard (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt:77).
3. The call runs synchronously on the receiver's packet thread; both implementers document that no thread switch is made because it fires per packet (Endpoint.kt:1305-1310).

## Rust design

A trait `AudioLevelListener { fn on_level_received(&mut self, source_ssrc: u32, level: u64) -> bool }` in `bridge::pipeline`, or simply a boxed closure field on the reader node. `u32` for SSRC replaces Kotlin `Long`. The conference actor implements it; the record for [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]] routes this through the endpoint channel so the "must not block" rule (fact 3, R-mx-006) holds by construction: a full channel must not stall the pipeline, so the port drops the notification (or increments a counter) rather than awaiting. `unverified`: whether upstream tolerates lost level notifications when the conference is slow; upstream runs inline, so no loss is possible there.

## Performance opportunities

None applies. The interface is a function call; all cost lives in the caller and the implementer (docs/10-performance-playbook.md#5 item 6). The only design constraint is the non-blocking rule above.

## Tests and fixtures

No upstream test targets this interface directly. `decision: port` with empty `tests_to_port`: the acceptance test is the conference speech-activity port (a `conference.levelChanged` unit test covering endpoint ranking by level), which belongs to the jvb Conference record.

## Open questions

none
