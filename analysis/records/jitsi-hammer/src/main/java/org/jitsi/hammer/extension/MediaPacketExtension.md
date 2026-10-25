---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/extension/MediaPacketExtension.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/extension/MediaPacketExtension.java
lang: java
loc: 58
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
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/extension/MediaProvider.java]]"

---
## Purpose

The hammer `media` presence extension advertising the media types a fake user supports.

## In the system

Attached to MUC presence so the bridge/focus treat the user as media-capable.

## Behavior notes

1. Element `media` with audio/video child flags (jitsi-hammer:src/main/java/org/jitsi/hammer/extension/MediaPacketExtension.java:32-58).
1. Test-surface anchors (citation-gate pass, grep-verified): `addSource` (MediaPacketExtension.java:54).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
