---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt
lang: kt
loc: 97
kind: source
priority: 1
target: focus
subsystem: control.conference
status: done
decision: port
risk: low
requirements: [R-fc-002, R-fc-004, R-fc-005]
touchpoints: ["RTP over Jingle (XEP-0167)", "Media/@jitsi:colibri2", "jitsi:visitors"]
rust_crates: [rand]
perf_items: 0
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceUtilTest.kt"]
fixtures_needed: ["jingle/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/visitors/VisitorsConfig.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceUtilTest.kt]]"
---
## Purpose

Free functions shared by the conference invite path: Jingle content to Colibri2 `Media` conversion, transport extraction with forced `rtcp-mux`, visitor-node selection, and tenant-aware visitor MUC JID derivation (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt:33-97).

## In the system

`toMedia` and `getTransport` serve the invite pipeline `ParticipantInviteRunnable` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:190) and `Participant.acceptSession` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:459, 573). `selectVisitorNode` and `getVisitorMucJid` serve `JitsiMeetConferenceImpl` visitor redirection (JitsiMeetConferenceImpl.java:2100, 2130). Capacity comes from `VisitorsConfig.maxVisitorsPerNode` (ConferenceUtil.kt:69).

## Behavior notes

1. `ContentPacketExtension.toMedia` maps the content name case-insensitively: `audio` and `video` build a Colibri2 `Media`; anything else returns null and is dropped (ConferenceUtil.kt:33-38).
2. The media carries the content's payload types, RTP header extensions, and `extmap-allow-mixed` from the Jingle `RtpDescriptionPacketExtension` (lines 40-48). This is the offer-to-Colibri2 bridge; payload types pass through unmodified for wire compatibility.
3. `getTransport` takes the first content that has an `IceUdpTransportPacketExtension` and inserts an `IceRtcpmuxPacketExtension` when `rtcp-mux` is missing, with an upstream comment asking whether this is still needed (lines 52-60).
4. `selectVisitorNode` prefers an already-joined visitor node with capacity and a registered XMPP connection, filtering unregistered nodes; otherwise it picks a random unused registered node, falling back to any node (lines 62-78).
5. `getVisitorMucJid` rewrites the main room's domain to the visitor provider's XMPP domain by string replace, supporting tenants (`room@conference.tenant.example.com` -> `room@conference.tenant.v1.meet.jitsi`); a missing domain config throws (lines 80-97).

## Rust design

Port as free functions in `crates/focus::conference::util`. `to_media(content: &JingleContent) -> Option<Media>` operates on `crates/protocol` types; keep the case-insensitive name match and the null-for-other behavior. `get_transport` returns a cloned/owned transport with `rtcp_mux` forced true. `select_visitor_node` uses `rand::thread_rng().choose` semantics (upstream `randomOrNull`); keep the preference order exactly (fact 4) since it shapes visitor load distribution. `get_visitor_muc_jid` keeps the string-replace semantics; return a typed error instead of `IllegalStateException`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Called once per invite or per visitor join, on small XML trees. Checklist items 1-5 do not apply. |

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceUtilTest.kt`; it covers `selectVisitorNode` capacity and registration cases (ConferenceUtilTest.kt:42-57). Fixture: `jingle/` session-initiate content with `RtpDescription`, payload types, hdr-exts, and a transport missing `rtcp-mux` (asserts fact 3), plus a tenant-domain visitor MUC pair.

## Open questions

none
