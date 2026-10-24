---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQ.java
lang: java
loc: 163
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["inputevt@http://jitsi.org/protocol/inputevt"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtAction.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtension.java]]"
---
## Purpose

Remote-control IQ `inputevt` in namespace `http://jitsi.org/protocol/inputevt`, with attribute `action` and optional `remote-control` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQ.java:28-37). docs/04 lists `input-evt` as "client ↔ focus, remote control", but the feature was removed from every current client and server.

## In the system

Zero consumers anywhere in the ported ecosystem (grep 2026-10-22; the old jitsi-desktop remote-control feature is gone). Dead.

## Behavior notes

1. Three namespaces: base, `.../sharer` (NAMESPACE_SERVER), `.../sharee` (NAMESPACE_CLIENT); the IQ itself registers under the base (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQ.java:29-32).
2. Serialization: `action` attribute, then children if any, else a self-closing element (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQ.java:47-63).

## Rust design

Drop. Dead wire surface: no stock client sends inputevt and no ported server component would answer it. If remote control returns, it is a new feature with a fresh wire design.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Tests and fixtures

None to port.

## Open questions

1. docs/04 still lists `input-evt` as a control-plane touchpoint; flag for removal or "legacy, not ported" annotation at the next docs pass. resolved: done in the M0.9 doc-update pass: docs/04 section 3 now annotates <input-evt> as dropped/zero-consumer (docs/04-protocol-reference.md, dead-package note)
