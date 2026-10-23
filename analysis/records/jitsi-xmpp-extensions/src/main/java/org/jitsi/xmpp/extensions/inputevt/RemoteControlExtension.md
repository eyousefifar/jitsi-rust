---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtension.java
lang: java
loc: 213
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
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtensionProvider.java]]"
---
## Purpose

`remote-control` child extension carrying a `java.awt` `ComponentEvent` (mouse move/drag/wheel/press/release, key press/release/type) normalized against a video panel size (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtension.java:23-70). AWT-bound desktop-client code.

## In the system

Child of `InputEvtIQ`. Uses `java.awt.event` types that do not exist in a server runtime. No consumer in the ported stack.

## Behavior notes

1. `toXML` returns null (not empty XML) when no event is set — appending it would emit "null" (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtension.java:72-76).
2. Mouse coordinates are normalized to `x/panelWidth`, `y/panelHeight` doubles before serialization (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/RemoteControlExtension.java:78-92).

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
