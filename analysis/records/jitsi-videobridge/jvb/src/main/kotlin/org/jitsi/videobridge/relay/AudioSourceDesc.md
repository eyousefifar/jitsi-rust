---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/AudioSourceDesc.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/relay/AudioSourceDesc.kt
lang: kt
loc: 28
kind: source
priority: 1
target: bridge
subsystem: media.audio
status: done
decision: port
risk: low
requirements: [R-mx-009]
touchpoints: ["AudioSourcesMap"]
rust_crates: [serde]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscriptionManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
---

## Purpose

An immutable value type describing one audio source: `ssrc`, optional `owner` (endpoint id), optional `sourceName`, and a `synthetic` flag for bridge-generated audio such as translated tracks (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/AudioSourceDesc.kt:22-28). It is the audio counterpart of the video-only `MediaSourceDesc`; the upstream TODO at line 20 wants a common base class.

## In the system

`AbstractEndpoint.audioSources` is a `List<AudioSourceDesc>` each endpoint advertises (AbstractEndpoint.kt:295-311); `Endpoint` diffs old vs new on set (Endpoint.kt:458-467), `Conference` keeps the conference-wide set and resolves ssrc/name to sources (Conference.java:1291-1297, 1536-1543, 1892), and relays forward the list to peer bridges (Relay.kt:720, 762, 860). `AudioSubscriptionManager` classifies SSRCs as synthetic or regular from these descriptors (AudioSubscriptionManager.kt:46-103).

## Behavior notes

1. Pure data class: equality and hash on all four fields; no behavior (AudioSourceDesc.kt:22-28).
2. All fields except `ssrc` default to null/false, so relay-fetched or minimal sources are representable (AudioSourceDesc.kt:24-27).
3. The `synthetic` flag separates bridge-generated audio (translator/track output) from endpoint audio; routing treats them differently — a synthetic source is received only when explicitly included in an audio subscription (AudioSubscriptionManager.kt:50-53, 88-98, message comment at BridgeChannelMessage.kt:527-530).
4. Despite living in the `relay` package, it is used conference-wide, not only for relays (users listed above).

## Rust design

A plain `#[derive(Clone, PartialEq, Eq, Hash)] struct AudioSourceDesc { ssrc: u32 (sent as i64/u64 on the wire), owner: Option<String>, source_name: Option<String>, synthetic: bool }`, held by value in endpoint audio-source lists and the conference's set. Keep `ssrc` as `u32` internally with the same signedness handling as the `AudioSourcesMap` mapping (see BridgeChannelMessage record). The upstream TODO about a common base with `MediaSourceDesc` is not pursued; video source descriptors have a different shape and the merge would be a wire-risk for zero gain.

## Performance opportunities

none applies. Immutable value type, no data path of its own. Lookups that use it (`getAudioSource`) are per-message or per-routing-decision, already map-based in the owners.

## Tests and fixtures

No dedicated upstream test; coverage rides on `AudioSubscriptionTest.kt`, `AudioSubscriptionManagerTest.kt`, and the message tests. No fixtures needed for the type itself.

## Open questions

none.
