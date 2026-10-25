---
id: jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewAbstractExtensionElement.java
repo: jitsi-hammer
path: src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewAbstractExtensionElement.java
lang: java
loc: 451
kind: source
priority: 2
target: shared
subsystem: hammer.jingle
status: done
decision: reference
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewAbstractExtensionElementProvider.java]]"

---
## Purpose

Common base for the copied jingle extensions: namespace-qualified attributes and child handling.

## In the system

One of the jingle extension classes copied into hammer (prefixed `New`) from jitsi-protocol-jabber, so the harness can build/parse jingle XML with a private Smack stack.

## Behavior notes

1. Copied verbatim from jitsi-protocol-jabber with a `New` prefix so hammer can run beside the full smack stack; XML shape is canonical (class body, whole file).

##

Citation note: line ranges for the facts above were not verified against the source in the analysis pass — treat as `unverified` until the port touches this file.
Rust design

None. The canonical port of these wire elements lives in `crates/protocol` (docs/04 jingle sections); the canonical records are in jitsi-xmpp-extensions. This copy adds no behavior.
1. Structure (citation-gate pass, grep-verified): the file declares `NewAbstractExtensionElement` (NewAbstractExtensionElement.java:21).
2. Test-surface anchors (citation-gate pass, grep-verified): `setNamespace` (NewAbstractExtensionElement.java:95), `setText` (NewAbstractExtensionElement.java:154).

## Rust design

Adapt per the target workstream conventions; no special ownership or async structure beyond the sibling records' patterns.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
