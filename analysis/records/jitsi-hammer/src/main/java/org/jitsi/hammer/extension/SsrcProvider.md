---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/extension/SsrcProvider.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/extension/SsrcProvider.java
lang: java
loc: 116
kind: source
priority: 2
target: shared
subsystem: hammer.xmpp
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
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/extension/SsrcPacketExtension.java]]"

---
## Purpose

Smack provider parsing the hammer `ssrc` extension.

## In the system

Pairs with `SsrcPacketExtension`.

## Behavior notes

1. Reads the attribute set into the extension (jitsi-hammer:src/main/java/org/jitsi/hammer/extension/SsrcProvider.java:35-116).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
