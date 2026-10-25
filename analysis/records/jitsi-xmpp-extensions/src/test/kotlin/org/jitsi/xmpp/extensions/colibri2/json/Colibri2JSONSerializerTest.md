---
id: jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializerTest.kt
repo: jitsi-xmpp-extensions
path: src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializerTest.kt
lang: kt
loc: 727
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: medium
requirements: [R-pr-001]
touchpoints: ["colibri2 rest json"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/colibri2-json-golden.json"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---
## Purpose

Bidirectional golden tests for the colibri2 REST JSON dialect: table-driven `(name, iq, json, xml)` rows covering conference-modify/modified with connects, http-headers, endpoints, sources, transports (jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializerTest.kt:42-96, 120-727).

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
2. Structure (citation-gate pass, grep-verified): the file declares `Colibri2JSONSerializerTest` (Colibri2JSONSerializerTest.kt:36), `Mapping` (Colibri2JSONSerializerTest.kt:93).

## Rust design

Port the listed tests as Rust integration tests next to `Colibri2JSONSerializerTest.kt`; assertions translate directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none
