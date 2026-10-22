---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/SpeechActivityTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/SpeechActivityTest.kt
lang: kt
loc: 125
kind: test
priority: 2
target: bridge
subsystem: control.speech-activity
status: done
decision: port
risk: low
requirements: []
touchpoints: ["active-speaker", "last-n"]
rust_crates: [mockall]
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/SpeechActivityTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ConferenceSpeechActivityConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
---

## Purpose

Pins `ConferenceSpeechActivity` ordered-endpoint bookkeeping: dominant speaker ordering and the reordering caused by video availability (Last-N ordering input).

## In the system

Constructs `ConferenceSpeechActivity` with a no-op listener and mock endpoints `a`-`d` (`hasVideoAvailable()` true by default). Isolation mode is InstancePerLeaf so each context gets fresh state.

## Behavior notes

1. `activeSpeakerChanged` moves the speaker to the front; the order becomes the speakers' recency order, e.g. a,b,c then speakers b,c,a leaves [a,c,b] (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/SpeechActivityTest.kt:43-56).
2. Endpoint set changes preserve relative order and dominant speaker: removing `a` keeps [c,b]; adding `d` first yields [d,b,c] with dominant still `b` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/SpeechActivityTest.kt:58-72).
3. When the dominant speaker's video is unavailable, `updateLastNEndpoints` moves it last but it stays dominant; re-enabling moves it back to front (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/SpeechActivityTest.kt:84-92).
4. A no-video speaker that becomes active does not move while video is off ([a,c,d,b] stays after `activeSpeakerChanged(b)` at lines 99-101), and an all-off conference restores pure speaker order (lines 108-115).

## Rust design

Port as `crates/bridge/tests/speech_activity_test.rs` with a mock `Endpoint` trait. Copy the full ordered-endpoint expectation sequences from lines 43-115 as the test table.

## Performance opportunities

none applies — ordering logic test, no data path.

## Tests and fixtures

Port as-is. The exact `orderedEndpoints` sequences are the vectors worth keeping verbatim.

## Open questions

none
