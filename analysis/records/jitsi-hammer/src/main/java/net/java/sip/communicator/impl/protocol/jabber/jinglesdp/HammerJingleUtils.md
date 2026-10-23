---
id: jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/jinglesdp/HammerJingleUtils.java
repo: jitsi-hammer
path: src/main/java/net/java/sip/communicator/impl/protocol/jabber/jinglesdp/HammerJingleUtils.java
lang: java
loc: 119
kind: source
priority: 2
target: shared
subsystem: hammer.jingle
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
  - "[[jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/jinglesdp/NewJingleUtils.java]]"

---
## Purpose

Thin subclass of `NewJingleUtils` adding hammer-specific defaults.

## In the system

Keeps the hammer call sites short; inherits the mapping logic.

## Behavior notes

1. Extends `NewJingleUtils` and only re-exports/defaults (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/jinglesdp/HammerJingleUtils.java:37-119).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
