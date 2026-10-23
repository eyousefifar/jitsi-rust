---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/WebSocketPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/WebSocketPacketExtension.java
lang: java
loc: 107
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["web-socket@http://jitsi.org/protocol/colibri"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/colibri2-transport.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriConferenceIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]"
  - "docs/04-protocol-reference.md#4"
---
## Purpose

The colibri v1 `<web-socket url active/>` advertisement element, reused inside colibri2 transports (docs/04 section 4, transport row): element `web-socket`, namespace `http://jitsi.org/protocol/colibri` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/WebSocketPacketExtension.java:24-33).

## In the system

4 imports in jicofo/jvb: bridge WebSocket advertisements to the focus. The colibri2 Kotlin `Transport` embeds this v1 element in the v2 transport block.

## Behavior notes

1. Attributes `url` (string) and `active` (boolean) (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/WebSocketPacketExtension.java:29-30).
2. `setActive(false)` removes the attribute; absent attribute reads as false — active=false never serializes (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/WebSocketPacketExtension.java:44-58).
3. `getActive` accepts both a stored `Boolean` and a `String` parsed leniently via `Boolean.parseBoolean` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/WebSocketPacketExtension.java:51-58).

## Rust design

`crates/protocol::colibri::WebSocket { url: Option<String>, active: bool }` with fact 2's omission rule in the serializer.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one small element per bridge advertisement. |

## Tests and fixtures

Covered by the colibri2 transport fixture `xmpp/colibri2-transport.xml` (add a v1 web-socket case if not present).

## Open questions

none.
