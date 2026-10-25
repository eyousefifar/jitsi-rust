---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/export/MediaJsonSerializerTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/export/MediaJsonSerializerTest.kt
lang: kt
loc: 68
kind: test
priority: 2
target: bridge
subsystem: media.recording-export
status: done
decision: port
risk: low
requirements: []
touchpoints: ["json events", "diarize"]
rust_crates: [serde_json]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/export/MediaJsonSerializerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/MediaJsonSerializer.kt]]"
---
## Purpose

Pins the `diarize` field on serialized `start` media events: present-true only when the SSRC resolver says so, omitted otherwise.

## In the system

Builds start events via a SSRC->diarize resolver lambda; JSON field presence is the assertion target (null vs true).

## Behavior notes

1. Resolver returning true yields `startEvent.start.diarize == true` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/export/MediaJsonSerializerTest.kt:31-34).
2. Resolver returning false yields `diarize == null`, i.e. the field is omitted from the JSON rather than written as false (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/export/MediaJsonSerializerTest.kt:36-39).
1. Structure (citation-gate pass, grep-verified): the file declares `MediaJsonSerializerTest` (MediaJsonSerializerTest.kt:27).

## Rust design

Port as `crates/bridge/tests/media_json_serializer_test.rs` using `serde_json::Value` and `skip_serializing_if` semantics for the omitted case. JSON field presence is wire-visible to recorders, so keep it exact.

## Performance opportunities

none applies — serializer unit test.

## Tests and fixtures

Port as-is.

## Open questions

none
