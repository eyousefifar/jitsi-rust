---
id: jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/colibri2/ForceMuteTest.java
repo: jitsi-xmpp-extensions
path: src/test/java/org/jitsi/xmpp/extensions/colibri2/ForceMuteTest.java
lang: java
loc: 56
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["force-mute@jitsi:colibri2"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ForceMute.java]]"
---
## Purpose

Parse and XML-diff tests for `force-mute` (jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/colibri2/ForceMuteTest.java:20-45).

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
1. Structure (citation-gate pass, grep-verified): the file declares `ForceMuteTest` (ForceMuteTest.java:24).
1. Test-surface anchors (citation-gate pass, grep-verified): `@Test` (ForceMuteTest.java:27).

## Rust design

Port the listed tests as Rust integration tests next to `ForceMuteTest.java`; assertions translate directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none
