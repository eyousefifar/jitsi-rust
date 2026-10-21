---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantRegionPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantRegionPacketExtension.java
lang: java
loc: 62
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jitsi_participant_region@jabber:client"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/presence-region.xml"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
---

## Purpose

The `jitsi_participant_region` presence element. It holds one participant's datacenter region as element text (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantRegionPacketExtension.java:50-61). Namespace `jabber:client` (:37). docs/04-protocol-reference.md#5 lists it under the short name `region`.

## In the system

jigasi sends it at MUC join from its local-region config (jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java:995-1002). Clients parse it into `member.region` (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:907-909); jicofo reads the same field when it builds its member model (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt:210). Parsing rides the generic `AbstractPacketExtension`/`DefaultPacketExtensionProvider` path; jicofo registers the provider (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:117-119).

## Behavior notes

1. The value is text content, not an attribute: `getRegionId` returns `getText()` (JitsiParticipantRegionPacketExtension.java:50-53).
2. Region is `@Nullable`; an empty element yields null text (base class text slot, org.jitsi.xmpp.extensions.AbstractPacketExtension.java:470-485).
3. Serialization follows the base class: attributes in insertion order, empty element when there is no text (AbstractPacketExtension.java:159-214). This instance normally has no attributes.

## Rust design

Reuse the shared text-extension model: one `struct ParticipantRegion { region_id: Option<String> }` in `crates/protocol`, or fold it into the presence text-extension family that StatsId, TranscriptionLanguageExtension, and TranslationLanguageExtension share. Parse and serialize with quick-xml; `jabber:client` children omit xmlns inside normal stanzas (unverified Smack detail; fixture pins it).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one small text element per presence; allocation count is already one string. Region changes are rare; nothing on the packet path. |

## Tests and fixtures

No upstream test. Fixture `analysis/fixtures/xmpp/presence-region.xml`: a presence with the element set and one without it. Round-trip (R-pr-002).

## Open questions

none.
