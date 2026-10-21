---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeNotAvailablePacketExt.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeNotAvailablePacketExt.java
lang: java
loc: 38
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002]
touchpoints: ["bridgeNotAvailable@http://jitsi.org/protocol/focus"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---

## Purpose

An empty flag element in the focus's MUC presence: `<bridgeNotAvailable>`. It tells clients that no JVB is usable right now (all allocations failed or none existed) (jitsi-xmpp-extensions:.../BridgeNotAvailablePacketExt.java:20-27). Element `bridgeNotAvailable`, namespace reused from `ConferenceIq.NAMESPACE` = `http://jitsi.org/protocol/focus` (jitsi-xmpp-extensions:.../BridgeNotAvailablePacketExt.java:30-32).

## In the system

jicofo adds it to its presence when the conference enters the no-bridge state and removes all instances when a bridge comes back (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:3150, 3165). The client fires `BRIDGE_DOWN` exactly once per room when the focus occupant carries it (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1126-1131). The class is a pure constant shell over `AbstractPacketExtension`.

## Behavior notes

1. No attributes, no text; presence of the element is the whole signal (jitsi-xmpp-extensions:.../BridgeNotAvailablePacketExt.java:27-38).
2. The namespace is shared with the conference IQ, not with most other presence extensions (`jabber:client`) (jitsi-xmpp-extensions:.../BridgeNotAvailablePacketExt.java:32; ConferenceIq.java namespace, see [ConferenceIq.md](ConferenceIq.md)).
3. jicofo adds it with `addPresenceExtensionIfMissing`, so duplicates are prevented at the source (jicofo:.../JitsiMeetConferenceImpl.java:3150).
4. Removal removes every instance via a predicate filter (jicofo:.../JitsiMeetConferenceImpl.java:3165).

## Rust design

A unit struct in `crates/protocol` with a constant element/namespace pair and an empty-element serializer. The `crates/focus` conference state machine owns when to add or strip it; the MUC presence builder just carries it. Wire shape is one empty element; keep that exact spelling (`bridgeNotAvailable`, camelCase).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one flag element, set at most once per bridge outage, no locks or syscalls. |

## Tests and fixtures

No upstream test. Fixture (`muc/`): a focus presence with `<bridgeNotAvailable xmlns='http://jitsi.org/protocol/focus'/>` and its removal path, pinned against the client `BRIDGE_DOWN` event (fact 4 of ChatRoom behavior).

## Open questions

none.
