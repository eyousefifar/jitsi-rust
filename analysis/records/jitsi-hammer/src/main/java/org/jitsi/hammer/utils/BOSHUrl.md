---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/utils/BOSHUrl.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/utils/BOSHUrl.java
lang: java
loc: 87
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

Parses a BOSH URL and derives a HostInfo for a room.

## In the system

One of the two ways a run gets its server coordinates (the other is explicit HostInfo args).

## Behavior notes

1. `BOSHUrl(uri)` splits scheme/host/port/path; `getHostInfo(roomName)` builds the MUC room JID and focus JID from it (jitsi-hammer:src/main/java/org/jitsi/hammer/utils/BOSHUrl.java:38-87).
1. Structure (citation-gate pass, grep-verified): the file declares `BOSHUrl` (BOSHUrl.java:25).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
