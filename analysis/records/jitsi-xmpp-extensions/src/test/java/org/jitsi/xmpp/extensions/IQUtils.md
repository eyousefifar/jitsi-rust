---
id: jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/IQUtils.java
repo: jitsi-xmpp-extensions
path: src/test/java/org/jitsi/xmpp/extensions/IQUtils.java
lang: java
loc: 116
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/rayo/DialIqProviderTest.java]]"
  - "[[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQTest.kt]]"
---
## Purpose

Test harness helper: parse a full `<iq>` string with a given provider, then stamp the parsed object with the IQ envelope fields (id/from/to/type) (jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/IQUtils.java:24-56). Used by the rayo, colibri2, and jibri tests.

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
1. Structure (citation-gate pass, grep-verified): the file declares `IQUtils` (IQUtils.java:34).

## Rust design

Port the listed tests as Rust integration tests next to `IQUtils.java`; assertions translate directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none
