---
id: jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIqTest.kt
repo: jitsi-xmpp-extensions
path: src/test/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIqTest.kt
lang: kt
loc: 207
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["client-requirements@jitsi:client-requirements"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIq.kt]]"
---
## Purpose

Parse matrix for the focus↔client `client-requirements` IQ (jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIqTest.kt:20-207).

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
1. Structure (citation-gate pass, grep-verified): the file declares `ClientRequirementsIqTest` (ClientRequirementsIqTest.kt:28).
1. Structure (citation-gate pass, grep-verified): see `validXml` (ClientRequirementsIqTest.kt:199).

## Rust design

Port the listed tests as Rust integration tests next to `ClientRequirementsIqTest.kt`; assertions translate directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none
