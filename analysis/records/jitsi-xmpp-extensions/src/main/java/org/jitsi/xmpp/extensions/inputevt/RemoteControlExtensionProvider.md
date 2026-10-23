---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtensionProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtensionProvider.java
lang: java
loc: 416
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["remote-control@http://jitsi.org/protocol/inputevt"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtension.java]]"
---
## Purpose

Parser and hand-rolled XML builders for `remote-control` events (mouse/keyboard), the largest file of the dead inputevt package (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtensionProvider.java:39-413).

## In the system

Called from `InputEvtIQProvider`. Builds `java.awt` events on parse. No consumer in the ported stack.

## Behavior notes

1. Element `remote-control`; namespace `http://jitsi.org/protocol/inputevt` (same as the IQ base namespace) (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtensionProvider.java:39, 79-80).
2. Serialization helpers emit fixed-format strings per event type (`x`, `y`, `buttons`, `keycode` attributes) via string concatenation (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtensionProvider.java:292-413).

## Rust design

Drop. Dead wire surface and AWT-dependent (see [InputEvtIQ.md](InputEvtIQ.md)); no Rust code.

Decision rationale: this file is JVM-framework or dead-code glue with no wire-visible behavior; the surrounding records cover the behavior the port must keep. Dropped per docs/11 rule 3.1.3.
Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | P2 auxiliary file: no per-packet or per-request hot path here; control-plane work is bounded by the join/update gates already covered upstream. |

## Tests and fixtures

None to port.

## Open questions

none.
