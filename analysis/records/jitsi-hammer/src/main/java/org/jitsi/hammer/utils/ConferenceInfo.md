---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/utils/ConferenceInfo.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/utils/ConferenceInfo.java
lang: java
loc: 154
kind: source
priority: 2
target: shared
subsystem: hammer.util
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

Room name plus conference property pairs for the run.

## In the system

Feeds the `conference` IQ properties sent by each FakeUser.

## Behavior notes

1. Holds room name and a property map (jitsi-hammer:src/main/java/org/jitsi/hammer/utils/ConferenceInfo.java:23-154).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
