---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/VideoType.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/VideoType.kt
lang: kt
loc: 37
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: [VideoTypeMessage, SourceVideoTypeMessage]
rust_crates: [serde]
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/xmpp/MediaSourceFactory.java]]"
---

## Purpose

Enum of what a video source shows: CAMERA, DESKTOP, DESKTOP_HIGH_FPS, DISABLED, and deprecated NONE. It carries the video-type signaled by clients and drives screenshare-specific allocation (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/VideoType.kt:18-37).

## In the system

`MediaSourceDesc.videoType` stores it, defaulting to CAMERA (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt:54-56). It arrives over the bridge channel as `VideoTypeMessage` or `SourceVideoTypeMessage` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt:62-64, 129-131) and also from focus signaling through `MediaSourceFactory` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/xmpp/MediaSourceFactory.java). `AbstractEndpoint.setVideoType` caches it per source name, applies it to the matching `MediaSourceDesc`, and warns when switching between two enabled types (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt:115-140).

The allocator reads it: `isScreenshare()` marks a source bursty and selects screenshare layer rules (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt:363, 385). That makes the enum an allocation input behind R-mx-004.

## Behavior notes

1. Values: CAMERA, DESKTOP, DESKTOP_HIGH_FPS, DISABLED, NONE (deprecated) (VideoType.kt:18-28).
2. NONE predates multi-source endpoints. DISABLED now means a source is off; a missing `MediaSourceDesc` is the equivalent of NONE (VideoType.kt:24-27).
3. `isEnabled()` is true for anything except NONE and DISABLED (VideoType.kt:30).
4. `isScreenshare()` is true for DESKTOP and DESKTOP_HIGH_FPS. The doc comment notes screenshare encoders leave long gaps between frames on static content, so bitrates are bursty (VideoType.kt:32-36).
5. `AbstractEndpoint` treats a source as video-on when its cached type is not NONE (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt:115-123).

## Rust design

`enum VideoType { Camera, Desktop, DesktopHighFps, Disabled }` in `bridge` (a `codec`-agnostic model module). Drop NONE from the Rust enum: the deprecation note (fact 2) says absence of a source models it, so `Option`-free four-variant enum plus absence semantics covers it. Deserialize from both bridge-channel message names with `serde` rename so wire strings stay identical. Keep `is_enabled` and `is_screenshare` as methods. This changes no wire behavior; NONE has not been sent by stock clients in the multi-source era. `unverified`: that no deployed client still sends NONE; keep a lenient parse that maps NONE to Disabled to be safe.

## Performance opportunities

None applies. A field read on a control-plane path; allocation consults it per decision, not per packet (docs/10-performance-playbook.md#5 item 6).

## Tests and fixtures

`MediaSourceDescTest.kt` constructs sources with video types and covers the default (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt). Add a parse test for the two bridge-channel message forms mapping onto the enum.

## Open questions

none
