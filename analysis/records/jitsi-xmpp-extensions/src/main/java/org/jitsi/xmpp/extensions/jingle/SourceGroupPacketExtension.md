---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceGroupPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/SourceGroupPacketExtension.java
lang: java
loc: 158
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["ssrc-group@urn:xmpp:jingle:apps:rtp:ssma:0", "Source-specific media (XEP-0339)"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: ["jitsi-videobridge/jvb/src/test/java/org/jitsi/videobridge/xmpp/MediaSourceFactoryTest.java"]
fixtures_needed: ["jingle/session-initiate.xml", "colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceRidGroupPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/xmpp/MediaSourceFactory.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
---
## Purpose

The `ssrc-group` element of XEP-0339 (source-specific media): a semantics string plus a list of `source` children, grouping SSRCs as simulcast layers, RTX/FEC companions, and so on (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceGroupPacketExtension.java:23-46).

## In the system

A child of the rtp description on the wire (its type falls through the description's `addChildExtension` dispatch to the generic child list, RtpDescriptionPacketExtension.java:218-237; jicofo reads it back that way, EndpointSourceSet.kt:186). Three consumers define its behavior:

- Focus: `SsrcGroup` converts to/from the extension when relaying source sets (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt:34-52).
- Bridge, colibri2 path: `Colibri2ConferenceHandler.toSsrcAssociation` turns two-source FID/FEC groups into `SsrcAssociation`s and ignores SIM (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:373-390).
- Bridge, colibri1/source-signaling path: `MediaSourceFactory` builds the runtime `MediaSourceDesc` structure from groups ([jitsi-videobridge:.../nlj/MediaSourceDesc.kt]; MediaSourceFactory.java:203-290).

Registered at JingleIQProvider.java:233-236. The colibri2 `MediaSource` builder reuses this class to carry groups into the bridge dialect ([jitsi-xmpp-extensions:.../colibri2/MediaSource.md], MediaSource.java:186-231).

## Behavior notes

1. Element `ssrc-group`, namespace `urn:xmpp:jingle:apps:rtp:ssma:0`, single attribute `semantics` (SourceGroupPacketExtension.java:36-46).
2. Semantics constants: `SIM` (simulcast), `FID` (RTX, RFC 5888), `FEC-FR` (FEC, RFC 5956) (SourceGroupPacketExtension.java:51-61). The vocabulary is open; consumers compare case-insensitively (Colibri2ConferenceHandler.kt:386-388; MediaSourceFactory.java:207-209).
3. Sources are the child `source` elements, read back by type (SourceGroupPacketExtension.java:114-117).
4. `createSimulcastGroup` is the focus-side factory for SIM groups (SourceGroupPacketExtension.java:67-75).
5. `copy()` clones the attribute map plus semantics, then deep-copies each source (SourceGroupPacketExtension.java:137-157). The clone base copies attributes, namespace, and text only (AbstractPacketExtension.java:53-87), so a plain clone would lose nothing here but the sources; the explicit loop is the group's whole copy logic.
6. Bridge translation rules: a group with fewer than two sources is dropped with a warning; SIM is not an association (simulcast layers are built from sources, not groups); FID maps to `SsrcAssociationType.RTX`, FEC-FR to `FEC`, with source[0] as primary and source[1] as secondary (Colibri2ConferenceHandler.kt:373-390).
7. `MediaSourceFactory` treats the first source of any non-SIM group as primary and the second as secondary, and removes transitively referenced SSRCs so RTX companions of SIM members do not become sources of their own (MediaSourceFactory.java:203-218, 275-290).
8. A second constructor takes a custom element name; only the `rid-group` subclass uses it (SourceGroupPacketExtension.java:86-89).

## Rust design

`struct SourceGroup { semantics: String, sources: Vec<Ssrc> }` in `crates/protocol`, with constants `SIM`/`FID`/`FEC_FR` and a `fn association(&self) -> Option<SsrcAssociationType>` helper encoding fact 6's mapping (two-source requirement, SIM excluded, case-insensitive match). Semantics stays an open string for forward compatibility (R-pr-003); unknown semantics parse and round-trip but map to no association. Value semantics, no `copy()` method needed — Rust moves/clones by value.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Convert groups to `SsrcAssociation`/`MediaSourceDesc` inputs in one pass without the intermediate `List` rebuilds (`getGroups` streams per semantics, MediaSourceFactory.java:255-262) | Fewer allocations per source-update | low | Checklist item 1: source updates arrive on every muc-source change; a churn-heavy conference multiplies this, though it stays control-plane (docs/10 item 6) |

## Tests and fixtures

Port `MediaSourceFactoryTest.java` (jvb), which drives group semantics through the factory (MediaSourceFactory.java paths above). Fixture: `jingle/session-initiate.xml` with `SIM` (3 sources), `FID` (2 sources), and `FEC-FR` groups under the video description; colibri2 fixtures carry the same groups inside `MediaSource` (R-pr-002).

## Open questions

1. Exact colibri1 (`colibri/json`) treatment of groups vs the colibri2 handler — the JSON serializer touches groups through MediaSource; confirm parity when the colibri1 channel record lands (unverified line cite here). resolved: moot: the colibri1 JSON bridge is dropped as zero-consumer (docs/04 section 2 dropped-packages note; STATE.md batch 103); groups travel via MediaSource in colibri2 (colibri2/MediaSource.md), so no colibri1 parity work exists
