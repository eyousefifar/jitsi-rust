---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfo.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfo.kt
lang: kt
loc: 80
kind: source
priority: 1
target: focus
subsystem: focus.muc
status: done
decision: port
risk: medium
requirements: [R-fc-002, R-fc-008]
touchpoints: ["SourceInfo presence (jabber:client)", "videoType signaling"]
rust_crates: [serde_json]
perf_items: 2
tests_to_port:
  - "jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfoTest.kt"
fixtures_needed: ["muc/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/VideoType.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SSRCInfoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AudioMutedExtension.java]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfoTest.kt]]"
---
## Purpose

`SourceInfo` is one source's presence-advertised state (name, muted, videoType, mediaType), and `parseSourceInfoJson` decodes the JSON payload of the `SourceInfo` presence extension the jitsi-meet client publishes (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfo.kt:24-64). It drives the focus's per-member mute state and unmuted-sender counts (R-fc-008 observability).

## In the system

`ChatRoomMemberImpl.updateSourceInfo` reads the raw extension (element `SourceInfo`, namespace `jabber:client`) from each member presence and calls `parseSourceInfoJson` (jicofo:.../ChatRoomMemberImpl.kt:106-143). The parsed mute flags adjust `chatRoom.audioSendersCount`/`videoSendersCount` (ChatRoomMemberImpl.kt:127-142). The parsed set is exposed via `ChatRoomMember.sourceInfos` (ChatRoomMember.kt:47-48) but has no other main-tree consumer (grep across jicofo/jicofo-selector main sources, 2026-10-21).

## Behavior notes

1. The JSON is one object keyed by source name; each value must be an object or parsing throws `IllegalArgumentException` (jicofo:.../SourceInfo.kt:43-47).
2. `muted` defaults to true when absent (SourceInfo.kt:48).
3. `videoType` is optional; a textual value goes through `VideoType.parseString`, a non-textual one throws (SourceInfo.kt:49-54).
4. `mediaType` comes from an explicit textual field (`audio`/`video`, case-insensitive) or is inferred from the source-name suffix `-a`/`-v` as in `abcd-a0`; any other shape yields null (SourceInfo.kt:55-62, 66-80).
5. The extension uses namespace `jabber:client` — not a jitsi namespace (consumer site, ChatRoomMemberImpl.kt:107).
6. Parse failures never crash the room: the caller logs "Ignoring invalid SourceInfo JSON" and keeps the previous set (ChatRoomMemberImpl.kt:111-117).
7. Relation to the wire family: presence SourceInfo carries mute/videoType only; SSRCs travel in jingle (`SSRCInfoPacketExtension`) and source signaling (`SourceSignaling`), not here. The legacy `AudioMutedExtension` is the pre-SourceInfo fallback path.

## Rust design

Port `parse_source_info_json` into `crates/focus` (or `crates/protocol` if the client-side record needs the same parser) over `serde_json::Value`. Errors become a `SourceInfoParseError` enum; the caller keeps the previous set, matching fact 6. Represent `VideoType` from `crates/protocol`'s existing type. Keep the `-a`/`-v` name heuristic exactly (fact 4) — old clients rely on it.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Construct the JSON parser once (upstream builds a new Jackson `ObjectMapper` per call at SourceInfo.kt:39) | Removes mapper construction per presence; Jackson mapper construction is documented as expensive | low | Checklist item 1: one allocation-heavy object per member presence; in `serde_json` this is free — just do not reintroduce a per-call parser. |
| Parse lazily into borrowed views; the parsed set is only read for mute summation | Avoids building the full `Set<SourceInfo>` when only mute flags are needed | low | Checklist item 2: the consumer derives two booleans plus counts from the set; an iterator-based fold avoids the set allocation. Keep the stored set only if a real consumer appears (see In the system). |

No docs/10 S/C/M technique applies: string/JSON work only.

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfoTest.kt`. Fixtures (`muc/`): the JSON bodies of facts 1-4 (defaults, explicit mediaType, name-inferred mediaType, invalid shapes). These pin the parser for both `crates/focus` and any client-side reuse.

## Open questions

1. No consumer of the parsed `sourceInfos` set outside mute accounting was found (grep, main trees only); whether `videoType` from presence feeds screen-share decisions elsewhere is unverified. Resolve when porting `Participant`/visitor logic. resolved: main-tree consumers are mute accounting only (ChatRoomMemberImpl.kt:84, ChatRoomMember.kt:48, plus test mocks); no screen-share consumer of presence videoType found (grep)
