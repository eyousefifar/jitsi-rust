---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/stats/HammerStats.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/stats/HammerStats.java
lang: java
loc: 1123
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
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/stats/FakeUserStats.java]]"
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/Hammer.java]]"

---
## Purpose

Aggregate statistics thread: periodic sampling of all users' stats, summary/overall math (min/mean/max/stddev/variance), file and console output.

## In the system

One runnable for the whole run; windowed and aggregate views over per-user samples.

## Behavior notes

1. `addFakeUsersStats` registers users; `run()` samples at a configurable interval (jitsi-hammer:src/main/java/org/jitsi/hammer/stats/HammerStats.java:123-350).
2. `writeOverallStats`/`printOverallStats` emit aggregate JSON; per-stat aggregators compute max/mean/min/stddev/variance/sum (jitsi-hammer:src/main/java/org/jitsi/hammer/stats/HammerStats.java:363-453, 623-1094).
1. Structure (citation-gate pass, grep-verified): the file declares `HammerStats` (HammerStats.java:38).

## Rust design

Reference for the benchmark reporting shape (windowed + aggregate). Our M3 harness reports the same aggregates.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
