---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt
lang: kt
loc: 325
kind: source
priority: 1
target: focus
subsystem: focus.muc
status: done
decision: port
risk: medium
requirements: [R-fc-002, R-fc-008]
touchpoints: ["MUC presence (XEP-0045)", "SourceInfo presence (jabber:client)", "AudioMutedExtension", "VideoMutedExtension", "StatsId", "FeaturesExtension", "JitsiParticipantRegionPacketExtension", "CapsExtension (XEP-0115)", "jitsi_participant_diarize", "jitsi_participant_translation_language", "jitsi_participant_codecType"]
rust_crates: [quick-xml, serde_json, tracing]
perf_items: 2
tests_to_port:
  - "jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt"
fixtures_needed: ["muc/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppCapsStats.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/VideoMutedExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantCodecList.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMember.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRole.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfo.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AudioMutedExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StatsId.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/FeaturesExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantRegionPacketExtension.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/Caps.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberDiarizeTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberTranslationLanguageTest.kt]]"
---
## Purpose

Per-occupant state machine: it consumes each member's presence and updates identity, mute flags, service flags, role, region, stats id, diarize and translation-language, video codecs, and caps. It is the focus-side parser of exactly the presence fields the client publishes and the client `SignalingLayerImpl` reads (counterpart record: [lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]).

## In the system

Created only by `ChatRoomImpl.addMember` under the `membersMap` lock (jicofo:.../ChatRoomImpl.kt:663-676); `processPresence` is called only from `ChatRoomImpl.processOtherPresence` on the room queue (ChatRoomImpl.kt:722-772). Counters it mutates (`chatRoom.audioSendersCount` etc.) are consumed by `JitsiMeetConferenceImpl` for stats and mute-IQ decisions (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:1683, 1819-1832).

## Behavior notes

1. `name` is the resource part of the occupant jid, thrown for granted ("resourceOrThrow") (jicofo:.../ChatRoomMemberImpl.kt:56). The initial role comes from the Smack occupant cache, defaulting to VISITOR (90-92).
2. `jid` is lazy: first access calls `chatRoom.getJid` -> `muc.getOccupant` and caches; may stay null (97-104; ChatRoomImpl.kt:684-687). Smack internals decide the cost; unverified whether it hits the network.
3. Source/mute handling (`updateSourceInfo`, 106-143): a `SourceInfo` extension (element `SourceInfo`, ns `jabber:client`) replaces the whole set; missing SourceInfo falls back to the legacy `AudioMutedExtension`/`VideoMutedExtension` still sent by jigasi, defaulting to muted. A member is unmuted when at least one source of that media type is unmuted; every real change adjusts the room counters.
4. Invalid SourceInfo JSON is logged and ignored — the previous set is kept (111-117).
5. Caps: `node#ver` is cached from `CapsExtension` on every presence (158-160) and reported to `XmppCapsStats` once at discovery (287-295).
6. Service flags (164-195): `jibri`, `jigasi`, `transcriber` feature vars are honored only when the member's real-jid domain is in `XmppConfig.trustedDomains`; untrusted signals are logged and dropped. Presence without a features extension clears all three flags.
7. Role changes VISITOR<->non-VISITOR are ignored after the first presence because "Allowing this to change would mess up various member counts" (197-207).
8. `region` (209-211), `statsId` (213-215), `diarize` text-boolean (217-218) update unconditionally.
9. `translationLanguage` is parsed from `jitsi_participant_translation_language`, trimmed, and validated against `[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8})*`; blank equals absent. The comment explains the value ends up in colibri2 attributes and provider requests, so junk is filtered at the source (220, 257-284).
10. Video codecs (222-252): `JitsiParticipantCodecList` wins; a list without vp8 gets vp8 appended (warning on first presence). Legacy single `jitsi_participant_codecType` maps non-vp8 codecs to `[codec, "vp8"]`. Visitor codec-list changes are ignored after the first presence for the same count-stability reason as fact 7.
11. `processPresence` rejects presence from a different occupant jid with `require` (152-153).
12. `features` access triggers one lazy discovery through `chatRoom.xmppProvider.discoverFeatures`; `featuresDiscovered` reports whether the real result or a default set is in play (287-301).

## Rust design

Port as a plain struct updated only by the room's presence task (no interior mutability needed). Parsing is a pure function `fn process_presence(&mut self, presence: &Presence, room: &RoomContext)` where `RoomContext` carries the trusted-domain set and the counter handles — this makes facts 3-10 testable without XMPP. Keep the two frozen-field rules (facts 7 and 10) exactly; they are count-stability contracts shared with visitor logic. Language regex via `regex` or a hand-rolled matcher. SourceInfo JSON via `serde_json` into `crates/protocol` types.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles answer |
|---|---|---|---|
| Parse each presence extension once into typed fields (upstream walks the extension list ~8 times per presence via `getExtension` calls) | One traversal per presence instead of eight XML subtree scans | low | Checklist item 1: join storms are thousands of presences; each scan allocates Smack iterator state. |
| Replace the lazy blocking `features` discovery (fact 12) with eager discovery scheduled at member creation | Removes a potential blocking disco#info from decision paths | medium | Checklist item 3: the blocking accessor is documented upstream (ChatRoomMember.kt:83-87); keep `featuresDiscovered` semantics identical. |

No S1-S9 apply: no media bytes, syscalls, or locks beyond the room's own task.

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt`. Fixtures (`muc/`): one presence per signal — SourceInfo JSON (valid, invalid, absent-with-legacy-fallback), features extension from trusted and untrusted domains, codec list with and without vp8, legacy codecType, translation-language valid/invalid/blank, diarize, caps. These pin the wire contract for `crates/focus`.

## Open questions

1. Smack `muc.getOccupant` cost (fact 2): network or cache-only? Resolve against Smack 4.4 sources before porting the lazy `jid`. Unverified. blocked: Smack muc.getOccupant cost (Smack 4.4 sources not cloned)
2. Whether `trustedDomains` matching uses the exact domain or allows subdomains — `XmppConfig` holds the set; resolve in the XmppConfig record. Unverified here. resolved: the XmppConfig record documents trustedDomains matching (corpus complete — see analysis/records/jicofo/jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.md if present)
