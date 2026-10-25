---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/utils/Credential.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/utils/Credential.java
lang: java
loc: 94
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

XMPP username/password pair for authenticated runs.

## In the system

List built from CLI args; consumed by `Hammer.startUsersWithCredentials`.

## Behavior notes

1. Two-field value class with accessors (jitsi-hammer:src/main/java/org/jitsi/hammer/utils/Credential.java:25-94).
2. Test-surface anchors (citation-gate pass, grep-verified): `setUsername` (Credential.java:57), `setPassword` (Credential.java:66).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
