---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/extension/MediaProvider.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/extension/MediaProvider.java
lang: java
loc: 120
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
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/extension/MediaPacketExtension.java]]"

---
## Purpose

Smack provider parsing the `media` extension.

## In the system

Pairs with `MediaPacketExtension`.

## Behavior notes

1. Parses audio/video child elements into the extension (jitsi-hammer:src/main/java/org/jitsi/hammer/extension/MediaProvider.java:38-120).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
