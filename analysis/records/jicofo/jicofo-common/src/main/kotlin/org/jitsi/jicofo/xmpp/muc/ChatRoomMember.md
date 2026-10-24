---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMember.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMember.kt
lang: kt
loc: 96
kind: source
priority: 1
target: focus
subsystem: focus.muc
status: done
decision: port
risk: low
requirements: [R-fc-002]
touchpoints: ["MUC presence (XEP-0045)", "SourceInfo presence (jabber:client)", "jitsi_participant_* presence"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRole.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfo.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt]]"
---
## Purpose

The read-only view of one MUC occupant as the focus sees it: identity (occupant and real JID), role, source/mute state, and the per-participant properties jitsi-meet signals in presence (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMember.kt:35-96).

## In the system

Implemented only by `ChatRoomMemberImpl`, created by `ChatRoomImpl.addMember` (jicofo:.../ChatRoomImpl.kt:663-676). Consumers read it everywhere in `JitsiMeetConferenceImpl` (roles at jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:854-967, mute rights at 1683) and in `ChatRoomRoleManager` owner election (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt:95-105). Test doubles: `MockChatRoom`/`MucTest` in jicofo-common tests.

## Behavior notes

1. Identity is split three ways: `name` (resource part = participant id), `occupantJid` (full MUC jid), and `jid` (the real, non-MUC jid, "may not always be known") (jicofo:.../ChatRoomMember.kt:38-51).
2. `role` is the `MemberRole` enum, not the raw XMPP role/affiliation pair (ChatRoomMember.kt:41-42).
3. `sourceInfos` is the latest set advertised in presence; it is also the source of the derived `isAudioMuted`/`isVideoMuted` in the implementation (ChatRoomMember.kt:47-60).
4. Service flags `isJigasi`/`isTranscriber`/`isJibri` are presence-feature derived and domain-trust checked in the implementation (ChatRoomMember.kt:56-58; ChatRoomMemberImpl.kt:164-190).
5. `diarize` and `translationLanguage` are participant properties (`jitsi_participant_diarize`, `jitsi_participant_translation_language`); the language is validated and null when it "does not look like a language code" (ChatRoomMember.kt:62-72).
6. `features` warns: "although the features are cached (XEP-0115), the first time [features] is accessed it may block waiting for a disco#info response!" — with `featuresDiscovered` distinguishing real discovery from the assumed default set (ChatRoomMember.kt:83-93).
7. `region`, `statsId`, and `videoCodecs` are optional signaling fields read from presence (ChatRoomMember.kt:74-81).

## Rust design

Port as a plain `struct ChatRoomMember` (no trait needed with one implementation). Fields mirror the interface; `jid` laziness becomes `jid: Option<Jid>` filled by the room task on first presence that carries the real jid, with the fallback lookup as an explicit room operation. `features` must not block: precompute discovery off the presence path (fact 6 is an upstream design wart, keep the semantics, drop the blocking accessor).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Non-blocking feature access (discovery kicked off at join, result applied when it arrives) | Removes a potential blocking disco#info inside conference decision paths | medium | Checklist item 3: upstream documents that `features` may block (fact 6); a blocking XMPP round-trip inside role-election or offer-building would stall the ordered queue. Semantics preserved via `featuresDiscovered`. |

No docs/10 S/C/M technique applies: this is a data holder.

## Tests and fixtures

No test ports; implementation tests cover the behavior (see the ChatRoomMemberImpl record). Fixture set `muc/` presence samples exercise each field of facts 4-7.

## Open questions

1. Which consumers actually need the real `jid` (trust decisions vs offer building) — resolves when porting `Participant` and `ChatRoomRoleManager`. Unverified beyond the greps in the ChatRoomMemberImpl record. resolved: consumers are resolved by the Participant and ChatRoomRoleManager records (corpus complete): real jid is needed for trust decisions, offer building uses the member identity
