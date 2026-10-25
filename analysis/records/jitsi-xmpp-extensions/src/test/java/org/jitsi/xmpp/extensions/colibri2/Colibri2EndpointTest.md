---
id: jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2EndpointTest.java
repo: jitsi-xmpp-extensions
path: src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2EndpointTest.java
lang: java
loc: 66
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["endpoint@jitsi:colibri2"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
---
## Purpose

Round-trip tests for the `diarize` attribute on the colibri2 endpoint element (jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2EndpointTest.java:21-50).

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
1. Structure (citation-gate pass, grep-verified): the file declares `Colibri2EndpointTest` (Colibri2EndpointTest.java:22).
1. Test-surface anchors (citation-gate pass, grep-verified): `@Test` (Colibri2EndpointTest.java:25).

## Rust design

Port the listed tests as Rust integration tests next to `Colibri2EndpointTest.java`; assertions translate directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none
