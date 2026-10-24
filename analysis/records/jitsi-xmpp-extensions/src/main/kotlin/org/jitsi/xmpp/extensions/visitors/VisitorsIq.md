---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.kt
lang: kt
loc: 107
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["visitors@jitsi:visitors", "connect-vnode@jitsi:visitors", "disconnect-vnode@jitsi:visitors", "broadcast@jitsi:visitors", "promotion-response@jitsi:visitors"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIqTest.kt"]
fixtures_needed: ["visitors/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/ConnectVnodePacketExtension.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/DisconnectVnodePacketExtension.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/BroadcastPacketExtension.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProvider.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
---
## Purpose

The `<visitors>` IQ of namespace `jitsi:visitors`, the wire carrier of the visitors feature (docs/04-protocol-reference.md#3 row `<visitors>`). One required attribute `room` (an `EntityBareJid`), plus typed child extensions: `connect-vnode`, `disconnect-vnode`, `broadcast` (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.kt:32-54).

## In the system

Three directions share the element. Focus-to-component: `VisitorsManager` builds it with `IQ type=get`, addressed to the visitors component, carrying connect/disconnect vnodes (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt:59-89; jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2203-2207 on visitor redirect, 2278-2280 on visitor room discard). Component-to-client: `mod_visitors_component.lua` sends a `set` with `room`, a `focusjid` attribute, and a `promotion-response` child (jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua:135-148, 425-441); the client handles it in `strophe.emuc` (lib-jitsi-meet:modules/xmpp/strophe.emuc.ts:62-63, 268-282) and reads `focusjid` off the element for the redirect. Endpoint-to-focus: `VisitorsManager` receives such IQs but only logs them today — passing them on is an upstream TODO (VisitorsManager.kt:102-115).

## Behavior notes

1. `room` is mandatory: the constructor throws when the builder left it null (jitsi-xmpp-extensions:.../VisitorsIq.kt:33).
2. Serialization writes only the `room` attribute and opens the element; all payload is child extensions (lines 35-38).
3. Typed getters return lists for connect/disconnect and the first broadcast extension (lines 40-49).
4. Parsing gates on namespace and element, returns null otherwise (line 97); children parse through `IqProviderUtils.parseExtensions`, which drops unknown children with a warning (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java:87-95).
5. `room` parses through `ConferenceIqProvider.getRoomJid`, so a missing `@` or a local part containing `@` throws `XmppStringprepException` and fails the whole IQ (jitsi-xmpp-extensions:.../VisitorsIq.kt:100; ConferenceIqProvider.java:196-219). The round-trip test confirms a bad room is a parse error (jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIqTest.kt:56-65).
6. More than one `broadcast` child throws `SmackParsingException` (lines 102-104; VisitorsIqTest.kt:90-102).
7. Wire gap: the model has no `focusjid` slot, but the component writes `focusjid` on the element and the client reads it for the promotion redirect (mod_visitors_component.lua:140-141; strophe.emuc.ts:274-275). A Smack round-trip drops it; the Rust model must keep it.
8. `promotion-response` has no typed class in this repo; it survives parse only as an unknown dropped extension, yet it is the payload clients act on (strophe.emuc.ts:269-282). The Rust port needs a typed model for it.

## Rust design

`VisitorsIq { room: RoomJid, focusjid: Option<Jid>, payload: VisitorsPayload }` in `crates/protocol`, where payload is an enum over `Connect(Vec<VNode>)`, `Disconnect(Vec<VNode>)`, `Broadcast(bool)`, `PromotionResponse { .. }` (fact 8), or unknown-children-skipped. Reuse the `getRoomJid` rules from the ConferenceIqProvider record verbatim (fact 5). Enforce the one-broadcast rule at parse (fact 6). Serialize attributes in `room`, `focusjid` order.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: control-plane IQs per visitor event, no data path. The join-storm scaling concern belongs to the focus crate's handler, not this model. |

## Tests and fixtures

Port `VisitorsIqTest.kt`: valid parse (all three children), bad room, missing `vnode`, missing `enabled`, two broadcasts, serialization diff. Fixtures (`visitors/`): the focus-to-component get with connect/disconnect; the component-to-client set with `room`+`focusjid`+`promotion-response` (covers facts 5-8 and R-pr-002).

## Open questions

1. What an endpoint-to-focus visitors IQ carries in practice; upstream receive handling is a stub (VisitorsManager.kt:115). Resolve from mod_visitors.lua client-request handling or a live capture before porting the focus handler. resolved: the endpoint-to-focus IQ in practice is the transcriber promotion-response path: jigasi ships VisitorsPromotionResponseExtension (jigasi:src/main/java/org/jitsi/jigasi/xmpp/extensions/VisitorsPromotionResponseExtension.java) answering the focus's promotion IQ, while generic client requests ride the promotion-request json-message channel (jitsi-meet:resources/prosody-plugins/mod_visitors_component.md fact 5), not the visitors IQ
