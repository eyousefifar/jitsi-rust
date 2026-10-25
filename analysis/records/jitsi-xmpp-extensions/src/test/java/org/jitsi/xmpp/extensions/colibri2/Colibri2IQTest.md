---
id: jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java
repo: jitsi-xmpp-extensions
path: src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java
lang: java
loc: 231
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: medium
requirements: [R-pr-001]
touchpoints: ["conference-modify@jitsi:colibri2"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/colibri2-conference-modify.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
---
## Purpose

Full builder-to-XML golden tests for `conference-modify`: an expire-only IQ and a complete IQ with endpoint, media/payload-type, transport+sctp, media-source/source/ssrc, force-mute, capabilities, and initial-last-n (jitsi-xmpp-extensions:src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java:33-58, 97-160).

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
1. Structure (citation-gate pass, grep-verified): the file declares `Colibri2IQTest` (Colibri2IQTest.java:32).
1. Test-surface anchors (citation-gate pass, grep-verified): `@Test` (Colibri2IQTest.java:78).

## Rust design

Port the listed tests as Rust integration tests next to `Colibri2IQTest.java`; assertions translate directly.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none
