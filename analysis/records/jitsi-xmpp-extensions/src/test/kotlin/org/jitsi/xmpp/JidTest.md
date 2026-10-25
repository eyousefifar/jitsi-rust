---
id: jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/JidTest.kt
repo: jitsi-xmpp-extensions
path: src/test/kotlin/org/jitsi/xmpp/JidTest.kt
lang: kt
loc: 254
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-xs-002]
touchpoints: ["xmpp stringprep (domainprep)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/stringprep/JitsiXmppStringprep.kt]]"
---
## Purpose

Acceptance table for the Jitsi JID profile: valid JIDs, invalid JIDs, internationalized domains through `IDNWithUnderscoreProfile`, and invalid domains (jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/JidTest.kt:26-60).

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
1. Structure (citation-gate pass, grep-verified): the file declares `JidTest` (JidTest.kt:39).
1. Test-surface anchors (citation-gate pass, grep-verified): `Parsing valid JIDs` (JidTest.kt:47).

## Rust design

Port the listed tests as Rust integration tests next to `JidTest.kt`; assertions translate directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none
