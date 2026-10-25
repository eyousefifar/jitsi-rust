---
id: jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIqTest.kt
repo: jitsi-xmpp-extensions
path: src/test/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIqTest.kt
lang: kt
loc: 75
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001, R-fc-008]
touchpoints: ["mute iq@http://jitsi.org/jitmeet/audio"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIq.kt]]"
---
## Purpose

Round-trip tests for all three mute IQ namespaces (audio/video/desktop) (jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIqTest.kt:20-75).

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
2. Structure (citation-gate pass, grep-verified): the file declares `MuteIqTest` (MuteIqTest.kt:26), `getTestXml` (MuteIqTest.kt:28).

## Rust design

Port the listed tests as Rust integration tests next to `MuteIqTest.kt`; assertions translate directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none
