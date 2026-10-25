---
id: jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/jibri/JibriIqProviderTest.java
repo: jitsi-xmpp-extensions
path: src/test/java/org/jitsi/xmpp/extensions/jibri/JibriIqProviderTest.java
lang: java
loc: 370
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/IQUtils.java]]"
---
## Purpose

Parse matrix for the `jibri` IQ: status/action/failure-reason/should-retry/session-id, `rtcstats_enabled`, error/room/busy-status variants, and enum mapping (jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/jibri/JibriIqProviderTest.java:25-200+).

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
1. Structure (citation-gate pass, grep-verified): the file declares `JibriIqProviderTest` (JibriIqProviderTest.java:31).
1. Test-surface anchors (citation-gate pass, grep-verified): `@Test` (JibriIqProviderTest.java:38).

## Rust design

Port the listed tests as Rust integration tests next to `JibriIqProviderTest.java`; assertions translate directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none
