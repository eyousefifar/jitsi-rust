---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/Main.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/Main.java
lang: java
loc: 311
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
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/Hammer.java]]"
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/utils/CmdLineArguments.java]]"

---
## Purpose

CLI entry: parses arguments, sets home dirs, initializes and starts the Hammer.

## In the system

Thin launcher over `CmdLineArguments` and `Hammer`.

## Behavior notes

1. Sets the jitsi home/cache/log properties before OSGi boots (jitsi-hammer:src/main/java/org/jitsi/hammer/Main.java:44-118).
2. Prints usage on bad args, then `Hammer.init()` + `new Hammer(...)` + start, with a shutdown hook (jitsi-hammer:src/main/java/org/jitsi/hammer/Main.java:171-278).
1. Structure (citation-gate pass, grep-verified): the file declares `Main` (Main.java:38).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
