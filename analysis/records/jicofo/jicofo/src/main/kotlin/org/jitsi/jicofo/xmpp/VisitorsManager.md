---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt
lang: kt
loc: 119
kind: source
priority: 1
target: focus
subsystem: control.visitors
status: done
decision: port
risk: medium
requirements: [R-fc-001, R-fc-003]
touchpoints: ["`<visitors`"]
rust_crates: [tokio, tracing, quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["visitors-iq/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/lobby/Lobby.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.kt]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/extensions/RaiseHandExtension.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/extensions/VisitorsPromotionResponseExtension.java]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_fmuc.lua]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/visitors/VisitorsConfig.kt]]"
---
## Purpose

`VisitorsManager` is the focus-side client for the Prosody visitors component. It sends `visitors` IQs to the component (connect/disconnect vnode, broadcast) and receives `visitors` IQs from endpoints (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt:35-43). docs/03-control-plane.md#2 lists it as the visitors surface of the focus.

## In the system

`XmppServices` constructs it on the client connection (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:116), passing the `FocusManager`, which implements `ConferenceStore` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt:52). Callers: `JitsiMeetConferenceImpl.selectVisitorNode` sends `ConnectVnode` when broadcast is enabled (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2203-2207), `discardVisitorChatRoom` sends `DisconnectVnode` (jicofo:.../JitsiMeetConferenceImpl.java:2278-2280), and the conference sends disconnect on leave (jicofo:.../JitsiMeetConferenceImpl.java:793). `ConferenceIqHandler` gates the visitor offer on `visitorsManager.enabled` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:192, 208, 217).

## Behavior notes

1. The component address comes from discovery (`type == "visitors"`); updates arrive through the provider listener (jicofo:.../VisitorsManager.kt:52-57, 89-98).
2. `enabled` is `VisitorsConfig.config.enabled && address != null`; it is the gate for the whole visitor flow (jicofo:.../VisitorsManager.kt:99-100).
3. Outgoing IQs are type `get` addressed to the component with the room JID and extra extensions (connect-vnode etc.) (jicofo:.../VisitorsManager.kt:59-67). Missing component address throws (jicofo:.../VisitorsManager.kt:60).
4. Two send modes: blocking-and-return (used by `selectVisitorNode`, which needs the response) and fire-and-forget on the IO pool that logs result/error/timeout (jicofo:.../VisitorsManager.kt:69-87).
5. Incoming `VisitorsIq`s are accepted only for known conferences; non-IQ stanzas and unknown rooms log and drop (jicofo:.../VisitorsManager.kt:102-114). An upstream TODO shows endpoint promotion IQs are not yet passed to the conference (jicofo:.../VisitorsManager.kt:113).
6. The stanza filter accepts any `VisitorsIq` regardless of type (jicofo:.../VisitorsManager.kt:117-119).

## Rust design

`struct VisitorsManager` on the client connection: `address: watch::Option<String>` fed by the discovery task, `send_iq(room, extensions, mode)` with `oneshot` for the blocking mode (fact 4). Incoming IQs route through the focus IQ router; port fact 5's drop semantics and keep the TODO as an explicit open item so the xmpp crate work knows promotion requests are unhandled upstream. Wire element `visitors` namespace `jitsi:visitors` (docs/04-protocol-reference.md#3). Typed `VisitorsIq` in `crates/protocol`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Reuse one response waiter per outgoing IQ (upstream blocks a pooled thread per send, fact 4) | No pooled thread parked per vnode connect/disconnect | low | Checklist item 3: a mass visitor redirect sends one IQ per redirected participant (JitsiMeetConferenceImpl.java:2062); blocking sends would pin a thread each |

## Tests and fixtures

No dedicated upstream test; visitor behavior is covered by `ConferenceVisitorsTest.kt` on the conference side. Fixtures (`visitors-iq/`): a `visitors` get with `connect-vnode` to the component and its result, an endpoint `visitors` IQ for an unknown room (dropped). Risk medium; fixtures are the gate.

## Open questions

1. The fact 5 TODO: which component-sent IQs (promotion approve/deny) still need conference routing, and what the response must be. Resolve against `mod_visitors_component.lua` in the xmpp crate work. Unverified. resolved: component-sent IQs are enumerated in analysis/records/jitsi-meet/resources/prosody-plugins/mod_visitors_component.md facts 5 and 11 (promotion approve/deny with focusjid + promotion-response; moderator approval/demote via json-message)
