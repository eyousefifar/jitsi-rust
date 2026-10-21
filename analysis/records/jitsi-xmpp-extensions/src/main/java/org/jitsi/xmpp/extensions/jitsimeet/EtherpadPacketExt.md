---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/EtherpadPacketExt.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/EtherpadPacketExt.java
lang: java
loc: 80
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["etherpad@http://jitsi.org/jitmeet/etherpad"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---

## Purpose

The `etherpad` presence extension from the focus: the name of the shared Etherpad document for the conference (jitsi-xmpp-extensions:.../EtherpadPacketExt.java:20-37). Element `etherpad`, namespace `http://jitsi.org/jitmeet/etherpad`, document name in the element text.

## In the system

jicofo adds it once at presence assembly when an etherpad document exists (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:638-639). The client handles it in the focus-presence switch and forwards the node to registered tag handlers (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1179-1183, 482-492); the react app consumes it through a `conference.addCommandListener('etherpad', ...)` (jitsi-meet:react/features/etherpad/middleware.ts:11, 26).

## Behavior notes

1. Element `etherpad`, namespace `http://jitsi.org/jitmeet/etherpad` (jitsi-xmpp-extensions:.../EtherpadPacketExt.java:32-37).
2. `setDocumentName`/`getDocumentName` wrap `setText`/`getText`; the name is opaque text (jitsi-xmpp-extensions:.../EtherpadPacketExt.java:53-64).
3. The static factory `forDocumentName` is the constructor jicofo uses (jitsi-xmpp-extensions:.../EtherpadPacketExt.java:72-79; jicofo:.../JitsiMeetConferenceImpl.java:639).
4. The client only processes the node when the sender is the focus (`member.isFocus`) (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1179-1183).

## Rust design

A `TextPresenceElement` constant pair (see [AvatarUrl.md](AvatarUrl.md)) plus the empty-namespace discipline: serialize `<etherpad xmlns='http://jitsi.org/jitmeet/etherpad'>name</etherpad>`. The focus publishes it only when configured; the Rust MUC presence builder carries it as opaque text.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one small element, published once per conference presence, no locks or syscalls. |

## Tests and fixtures

No upstream test exists for this element; that is the written reason for empty `tests_to_port`. Fixture (`muc/`): focus presence with `<etherpad>pad-name</etherpad>` for the round-trip check (R-pr-002).

## Open questions

none.
