---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt
lang: kt
kind: source
loc: 70
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookupTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
---

## Purpose

Stamps each received video packet with the encoding id of the simulcast/SVC encoding it belongs to. Downstream bitrate accounting keys on that id. A packet whose SSRC matches no known encoding is dropped with a warning.

## In the system

`RtpReceiverImpl` places it in the video path right after `VideoParser` and before the video `BitrateCalculator` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:253-255). Its source list tracks signaling: `SetMediaSourcesEvent` from `Transceiver.setMediaSources` replaces it (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt:56-63; dispatch at RtpReceiverImpl.kt:308-309). The stamped `encodingId` on `VideoRtpPacket` is the key the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]] consumes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt:31).

## Behavior notes

1. The packet is re-typed to `VideoRtpPacket` and its SSRC is matched against the sources by walking them and asking each `findRtpEncodingDesc(ssrc)` for the encoding id (VideoQualityLayerLookup.kt:40-42; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt:215-222).
2. No match: warn log, increment `numPacketsDroppedNoEncoding`, drop the packet. A match writes `videoPacket.encodingId = encodingId`; the pre-stamp default is `RtpLayerDesc.SUSPENDED_ENCODING_ID` (VideoQualityLayerLookup.kt:43-53; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt:31). The drop counter is an `AtomicInteger` (VideoQualityLayerLookup.kt:38), unneeded under single-threaded per-endpoint processing.

## Rust design

Port as a sync stage holding `sources: Vec<Arc<MediaSourceDesc>>` replaced wholesale on the event. The endpoint task is the only reader (R-mx-006), so the atomic becomes a plain counter. Keep the drop-with-warning behavior: it stops packets from un-signaled SSRCs reaching the bitrate machinery. No observable behavior changes. This node is parse-only bookkeeping under R-mx-002 and feeds layer routing under R-mx-007.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): allocations only on the warn path; zero copies, locks, syscalls; at 10x scale the linear scan of fact 1 is the only growth term.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| SSRC-to-encoding map rebuilt on `SetMediaSourcesEvent` instead of a per-packet linear scan | O(1) instead of O(sources x encodings) per video packet | low | Signaling events are rare; the build cost belongs there, off the packet path (docs/10#2 S3 spirit) |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookupTest.kt` (70 lines): stamped encoding id and the no-encoding drop. No fixture needed; sources and packets are built in-test.

## Open questions

none
