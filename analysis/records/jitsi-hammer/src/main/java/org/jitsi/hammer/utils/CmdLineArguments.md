---
id: jitsi-hammer:src/main/java/org/jitsi/hammer/utils/CmdLineArguments.java
repo: jitsi-hammer
path: src/main/java/org/jitsi/hammer/utils/CmdLineArguments.java
lang: java
loc: 462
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
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/Main.java]]"
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/Hammer.java]]"

---
## Purpose

CLI argument model for a hammer run: host info, conference info, credentials, media file paths.

## In the system

Parsed in `Main`; feeds HostInfo/ConferenceInfo/Credential objects.

## Behavior notes

1. Builders: `getConferenceInfoFromArguments`, `getHostInfoFromArguments`, `getCredentialsList`, media file paths (jitsi-hammer:src/main/java/org/jitsi/hammer/utils/CmdLineArguments.java:234-433).
1. Structure (citation-gate pass, grep-verified): the file declares `CmdLineArguments` (CmdLineArguments.java:32).
1. Structure (citation-gate pass, grep-verified): see `usage` (CmdLineArguments.java:40).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
