---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/utils/IceMediaStreamGenerator.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/utils/IceMediaStreamGenerator.java
lang: java
loc: 160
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

Creates an ice4j `IceMediaStream` bound to a UDP port range for the fake user.

## In the system

Used when building the answer transport.

## Behavior notes

1. Port-range constructor and singleton accessor; stream name `muxed_stream` (jitsi-hammer:src/main/java/org/jitsi/hammer/utils/IceMediaStreamGenerator.java:38-88).
1. Structure (citation-gate pass, grep-verified): the file declares `IceMediaStreamGenerator` (IceMediaStreamGenerator.java:36).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
