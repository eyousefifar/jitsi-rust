---
id: jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtensionTest.java
repo: jitsi-xmpp-extensions
path: src/test/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtensionTest.java
lang: java
loc: 77
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["stats@http://jitsi.org/protocol/colibri"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java]]"
---
## Purpose

Unit tests for stat add/get/clone on `ColibriStatsExtension` (jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtensionTest.java:22-55).

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
1. Structure (citation-gate pass, grep-verified): the file declares `ColibriStatsExtensionTest` (ColibriStatsExtensionTest.java:29).
1. Test-surface anchors (citation-gate pass, grep-verified): `@Test` (ColibriStatsExtensionTest.java:34).

## Rust design

Port the listed tests as Rust integration tests next to `ColibriStatsExtensionTest.java`; assertions translate directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none
