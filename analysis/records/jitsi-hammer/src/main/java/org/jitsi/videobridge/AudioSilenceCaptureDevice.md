---
id: jitsi-hammer:src/main/java/org/jitsi/videobridge/AudioSilenceCaptureDevice.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/videobridge/AudioSilenceCaptureDevice.java
lang: java
loc: 365
kind: source
priority: 2
target: shared
subsystem: hammer.media
status: done
decision: reference
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:

---
## Purpose

A capture device producing silence, so fake users send valid but empty audio RTP.

## In the system

Registered as the audio capture device for fake users.

## Behavior notes

1. Inner `AudioSilenceStream` reads silence into buffers on the media stack's clock (jitsi-hammer:src/main/java/org/jitsi/videobridge/AudioSilenceCaptureDevice.java:136-365).
1. Structure (citation-gate pass, grep-verified): the file declares `AudioSilenceCaptureDevice` (AudioSilenceCaptureDevice.java:36).
1. Test-surface anchors (citation-gate pass, grep-verified): `read` (AudioSilenceCaptureDevice.java:153).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
