---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/stats/FakeUserStats.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/stats/FakeUserStats.java
lang: java
loc: 250
kind: source
priority: 2
target: shared
subsystem: hammer.stats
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
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/stats/HammerStats.java]]"
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/FakeUser.java]]"

---
## Purpose

Per-user media statistics snapshot (audio/video SSRC, bytes/packets sent/received, jitter, RTT) rendered as JSON.

## In the system

Owned by each FakeUser; polled by `HammerStats`.

## Behavior notes

1. JSON templates for per-stream and per-user stats with received/sent byte counters (jitsi-hammer:src/main/java/org/jitsi/hammer/stats/FakeUserStats.java:31-63).
2. `updateStats` pulls from libjitsi `MediaStreamStats` per media type (jitsi-hammer:src/main/java/org/jitsi/hammer/stats/FakeUserStats.java:146-235).
1. Structure (citation-gate pass, grep-verified): the file declares `FakeUserStats` (FakeUserStats.java:25).

## Rust design

Reference for what a load-test bot should measure (the metrics our M3 gate needs): bytes/packets per stream, jitter, RTT, loss.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
