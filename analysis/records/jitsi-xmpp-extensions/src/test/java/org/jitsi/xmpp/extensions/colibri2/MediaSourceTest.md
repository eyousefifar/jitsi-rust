---
id: jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/colibri2/MediaSourceTest.java
repo: jitsi-xmpp-extensions
path: src/test/java/org/jitsi/xmpp/extensions/colibri2/MediaSourceTest.java
lang: java
loc: 81
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["media-source@jitsi:colibri2"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]]"
---
## Purpose

Parse validation tests for `media-source` (jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/colibri2/MediaSourceTest.java:22-55).

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
1. Structure (citation-gate pass, grep-verified): the file declares `MediaSourceTest` (MediaSourceTest.java:27).
1. Test-surface anchors (citation-gate pass, grep-verified): `@Test` (MediaSourceTest.java:31).

## Rust design

Port the listed tests as Rust integration tests next to `MediaSourceTest.java`; assertions translate directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none
