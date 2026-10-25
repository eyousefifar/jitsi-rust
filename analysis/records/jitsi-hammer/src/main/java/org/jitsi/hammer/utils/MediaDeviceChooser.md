---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/utils/MediaDeviceChooser.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/utils/MediaDeviceChooser.java
lang: java
loc: 205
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

Chooses the media devices (silence audio, static or recorded video) each fake user transmits.

## In the system

Consumed by FakeUser via `CmdLineArguments`.

## Behavior notes

1. Two constructors: default devices or devices seeded from CLI media file arguments (jitsi-hammer:src/main/java/org/jitsi/hammer/utils/MediaDeviceChooser.java:65-205).
1. Structure (citation-gate pass, grep-verified): the file declares `MediaDeviceChooser` (MediaDeviceChooser.java:42).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
