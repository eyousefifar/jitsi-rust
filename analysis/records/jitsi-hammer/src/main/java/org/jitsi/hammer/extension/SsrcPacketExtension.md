---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/extension/SsrcPacketExtension.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/extension/SsrcPacketExtension.java
lang: java
loc: 200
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
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/extension/SsrcProvider.java]]"

---
## Purpose

The hammer `ssrc` presence extension carrying per-stream ssrc/cname/msid/label attributes.

## In the system

Sent in presence so the bridge can correlate SSRCs for a fake user; serialized manually to XML.

## Behavior notes

1. Attributes: namespace, cname, msid, mslabel, label, ssrc (jitsi-hammer:src/main/java/org/jitsi/hammer/extension/SsrcPacketExtension.java:28-80).
2. Hand-rolled `toXML` string building (jitsi-hammer:src/main/java/org/jitsi/hammer/extension/SsrcPacketExtension.java:191-200).
1. Test-surface anchors (citation-gate pass, grep-verified): `setNamespace` (SsrcPacketExtension.java:131).

## Rust design

None. The real source/ssrc signaling elements are in `crates/protocol` (`ssma:0` source elements); this hammer-local extension is harness-only.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
