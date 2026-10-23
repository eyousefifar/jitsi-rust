---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/Hammer.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/Hammer.java
lang: java
loc: 568
kind: source
priority: 2
target: shared
subsystem: hammer.core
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
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/stats/HammerStats.java]]"
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/utils/CmdLineArguments.java]]"
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/Main.java]]"

---
## Purpose

Orchestrator: boots the OSGi media stack, creates N FakeUsers, starts them with credentials or anonymously, and aggregates stats.

## In the system

The load-test entry object constructed from `Main`.

## Behavior notes

1. `init()` starts the OSGi framework with the media bundles at staged start levels (jitsi-hammer:src/main/java/org/jitsi/hammer/Hammer.java:205-271).
2. `start` supports authenticated (credentials list) or anonymous user start, with a wait between user starts (jitsi-hammer:src/main/java/org/jitsi/hammer/Hammer.java:310-343).
3. Stats from all users are collected into `HammerStats` (jitsi-hammer:src/main/java/org/jitsi/hammer/Hammer.java:134-149).

## Rust design

None (harness). The future Rust load tool keeps the ramp-up knob (wait between users) - it matters for join-storm testing (docs/10 M5 gate).

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
