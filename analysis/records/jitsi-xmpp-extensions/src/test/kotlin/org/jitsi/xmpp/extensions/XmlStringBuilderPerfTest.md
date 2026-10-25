---
id: jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/XmlStringBuilderPerfTest.kt
repo: jitsi-xmpp-extensions
path: src/test/kotlin/org/jitsi/xmpp/extensions/XmlStringBuilderPerfTest.kt
lang: kt
loc: 114
kind: test
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
---
## Purpose

Manual micro-benchmark (`xcontext`, not a CI test) comparing `XmlStringBuilder.toString()` cost for nested builders in different flattening orders, 500x50 appends (jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/XmlStringBuilderPerfTest.kt:20-114).

## In the system

Consumed within jitsi-xmpp-extensions as part of the protocol workstream; collaborator records link this file directly (see `links`). P2 scope: behavior contract only.

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.
2. Structure (citation-gate pass, grep-verified): the file declares `XmlStringBuilderPerfTest` (XmlStringBuilderPerfTest.kt:28), `test1` (XmlStringBuilderPerfTest.kt:40).

## Rust design

Port the listed tests as Rust integration tests next to `XmlStringBuilderPerfTest.kt`; assertions translate directly. Decision rationale: JVM-framework or dead-code glue with no wire-visible behavior; dropped per docs/11 rule 3.1.3.

Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

No dedicated upstream test; fixtures follow the sibling records' fixture families.

## Open questions

none
