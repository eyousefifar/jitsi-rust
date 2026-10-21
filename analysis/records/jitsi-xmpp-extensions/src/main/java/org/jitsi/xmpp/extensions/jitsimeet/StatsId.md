---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StatsId.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StatsId.java
lang: java
loc: 119
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["stats-id@jabber:client"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/presence-stats-id.xml"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"

---

## Purpose

The `stats-id` presence element: the participant's stable identifier for statistics correlation (docs/04-protocol-reference.md#5). Element text carries the id; namespace `jabber:client` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StatsId.java:35-37).

## In the system

Clients send it in initial presence (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:424-428) and parse it into `member.statsID` (ChatRoom.ts:897-899). jigasi sends its own configured stats id at join (jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java:1034-1038). jicofo registers the provider (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:122-124), reads the member stats id (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:868-871), and forwards it to the bridge as the colibri2 endpoint `stats-id` attribute (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt:105-109).

## Behavior notes

1. Value is text content; `toXML` writes `<stats-id>text</stats-id>` (StatsId.java:91-95).
2. The provider reads one text event then advances to the end tag (StatsId.java:104-116). An empty element yields a null stats id (unverified: `getText` on the END event).
3. No namespace or element validation happens in the provider (:104-116).

## Rust design

Share the text-extension family with the region and language extensions: `struct StatsId { stats_id: Option<String> }` in `crates/protocol`, quick-xml parse and serialize. The `crates/focus` port maps it into the colibri2 endpoint `stats-id` attribute unchanged, because bridge statistics and client speaker stats key on it.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one short text element per presence join; no per-packet work. |

## Tests and fixtures

No upstream test. Fixture `analysis/fixtures/xmpp/presence-stats-id.xml`: presence with the element, and an empty-element case (fact 2). Round-trip (R-pr-002).

## Open questions

Confirm the empty-element parse result (fact 2) with the fixture capture (unverified).
