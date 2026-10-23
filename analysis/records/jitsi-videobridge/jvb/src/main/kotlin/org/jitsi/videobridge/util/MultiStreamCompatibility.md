---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/MultiStreamCompatibility.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/util/MultiStreamCompatibility.kt
lang: kt
loc: 3
kind: source
priority: 2
target: bridge
subsystem: control.endpoint
status: done
decision: port
risk: low
requirements: []
touchpoints: [source-video-type]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
---
## Purpose

One compatibility helper: maps an endpoint ID to the legacy single-stream source name
`"<endpointId>-v0"`.

## In the system

`EndpointMessageTransport` uses it when translating a legacy `VideoTypeMessage` into a
`SourceVideoTypeMessage` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java:39,126-132).
`BitrateControllerPerfTest` also imports it
(jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerPerfTest.kt:33,127).

## Behavior notes

1. The mapping is string concatenation: `endpointId + "-v0"`
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/MultiStreamCompatibility.kt:3).
   The suffix marks the first (msid-style) stream of a multi-stream-capable endpoint so old
   clients keep working.

## Rust design

Port as a free function `endpoint_id_to_source_name(id: &str) -> String` in the bridge
crate. Keep the exact suffix — it is client-visible in source names on the bridge channel.

## Performance opportunities

none applies — one string format per legacy message.

## Tests and fixtures

No upstream test. `tests_to_port` empty; decision `port` reason: a one-line function whose
behavior the bridge-channel message tests cover when porting `VideoTypeMessage` handling.

## Open questions

- none
