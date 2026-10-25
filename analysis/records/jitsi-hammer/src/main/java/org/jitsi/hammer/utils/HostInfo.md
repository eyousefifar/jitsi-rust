---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/utils/HostInfo.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/utils/HostInfo.java
lang: java
loc: 263
kind: source
priority: 2
target: shared
subsystem: hammer.util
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

---
## Purpose

Server coordinates: XMPP domain, MUC domain, BOSH host/path, room name, focus JID.

## In the system

Built from CLI args or a BOSHUrl; consumed by FakeUser connections.

## Behavior notes

1. Accessors for xmpp/muc domains, BOSH host/path, room, focus JID (jitsi-hammer:src/main/java/org/jitsi/hammer/utils/HostInfo.java:71-175).
1. Structure (citation-gate pass, grep-verified): the file declares `HostInfo` (HostInfo.java:24).
1. Test-surface anchors (citation-gate pass, grep-verified): `setFocusJID` (HostInfo.java:197).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
