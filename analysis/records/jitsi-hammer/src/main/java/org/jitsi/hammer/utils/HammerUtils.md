---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/utils/HammerUtils.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/utils/HammerUtils.java
lang: java
loc: 703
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
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/FakeUser.java]]"

---
## Purpose

Media glue: format selection from a jingle offer, ICE candidate plumbing, media-stream creation and DTLS setup.

## In the system

The media half of the fake-user answer path.

## Behavior notes

1. `selectFormat` picks a common format from offered payload types (jitsi-hammer:src/main/java/org/jitsi/hammer/utils/HammerUtils.java:75-132).
2. Candidate adders push remote candidates into the ice4j Agent and local candidates into the jingle content list (jitsi-hammer:src/main/java/org/jitsi/hammer/utils/HammerUtils.java:133-286).
3. `createMediaStreams`/`configureMediaStream`/`setDtlsEncryptionOnTransport` build and secure streams; `getDtlsSetupForAnswer` flips setup role for the answer (jitsi-hammer:src/main/java/org/jitsi/hammer/utils/HammerUtils.java:287-703).

## Rust design

Reference for the client-side answer contract (DTLS setup role inversion, candidate ordering) that `crates/bridge` must interoperate with.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
