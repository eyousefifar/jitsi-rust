---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/DisconnectVnodePacketExtension.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/visitors/DisconnectVnodePacketExtension.kt
lang: kt
loc: 45
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["disconnect-vnode@jitsi:visitors"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIqTest.kt"]
fixtures_needed: ["visitors/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
---

## Purpose

The `<disconnect-vnode vnode="..."/>` child of a visitors IQ. The focus sends it to detach a visitor node from a conference, telling the component to stop sending visitors to that node (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/DisconnectVnodePacketExtension.kt:26-34).

## In the system

Producer: `JitsiMeetConferenceImpl.discardVisitorChatRoom` sends one after the stale visitor room is left, so the component stops routing visitors to the dead node (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2278-2280). Consumer: `mod_visitors_component.lua` iterates `disconnect-vnode` children (jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua:329-331). Registration rides with `VisitorsIq.registerProviders` (jitsi-xmpp-extensions:.../VisitorsIq.kt:63-67).

## Behavior notes

1. Identical shape to `ConnectVnodePacketExtension`: one required `vnode` string attribute, no validation (jitsi-xmpp-extensions:.../DisconnectVnodePacketExtension.kt:26-34).
2. A missing `vnode` is a hard parse error (lines 38-45).
3. The element name is the only wire difference from connect-vnode; both share `jitsi:visitors` (lines 32-34).

## Rust design

Same `VNode { vnode: String }` payload type as connect-vnode, discriminated by a `Connect`/`Disconnect` enum tag in the visitors IQ payload. Never merge the two element names in a serializer.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one attribute per visitor-room teardown. No data path. |

## Tests and fixtures

Covered by `VisitorsIqTest.kt` (round-trip with `vnode='v2'`). Fixture with the VisitorsIq record (`visitors/`).

## Open questions

none.
