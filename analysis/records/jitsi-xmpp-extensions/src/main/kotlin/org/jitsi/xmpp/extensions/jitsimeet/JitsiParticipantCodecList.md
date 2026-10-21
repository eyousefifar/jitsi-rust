---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantCodecList.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantCodecList.kt
lang: kt
loc: 31
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jitsi_participant_codecList@jabber:client"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantCodecListTest.kt"]
fixtures_needed: ["muc/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
---

## Purpose

The `jitsi_participant_codecList` presence extension: the ordered video codec preference list one participant publishes in presence. Namespace `jabber:client`, comma-separated codec names in the element text (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantCodecList.kt:20-30). It feeds the focus's per-participant codec selection.

## In the system

Clients write it through the generic presence node path; the client `SignalingLayerImpl` reads it back by splitting the text on commas (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts:294-298). jicofo parses it in `ChatRoomMemberImpl.processPresence` into the member's codec list (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt:223-226), after registering a generic provider (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:127-129).

## Behavior notes

1. The getter lowercases the whole text and splits on `,`; absent text yields an empty list (jitsi-xmpp-extensions:.../JitsiParticipantCodecList.kt:21-22).
2. The setter joins with `,` and lowercases, so the wire form is always lowercase (jitsi-xmpp-extensions:.../JitsiParticipantCodecList.kt:23-25).
3. Order is significant: it is a preference list, and the client picks the first codec the peer connection supports (lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts:1251-1258 walks it in order). The parser must not reorder or dedupe.
4. The client-side reader does not lowercase (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts:298), so an uppercase sender value keeps its case on the client while jicofo sees lowercase — a harmless asymmetry the Rust parser should mirror by preserving raw text and lowercasing only in the typed accessor, or by documenting the lowercased view.
5. Generic provider parsing accepts extra attributes and children silently (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:127-129; R-pr-003).

## Rust design

`CodecList { codecs: Vec<String> }` in `crates/protocol`, serialized as one lowercase comma-joined text body. Parse keeps the raw split; no validation of codec names (forward compatibility with future codecs).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one small presence body per presence update; no per-packet cost, no locks or syscalls. |

## Tests and fixtures

Port `JitsiParticipantCodecListTest.kt` (round-trip, ordering, multi-codec). Fixture (`muc/`): one presence carrying a two-codec `jitsi_participant_codecList` body.

## Open questions

none.
