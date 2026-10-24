---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtension.java
lang: java
loc: 282
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["payload-type@urn:xmpp:jingle:apps:rtp:1", "parameter@urn:xmpp:jingle:apps:rtp:1", "rtcp-fb@urn:xmpp:jingle:apps:rtp:rtcp-fb:0", "media@jitsi:colibri2"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port:
  - "jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtensionTest.java"
fixtures_needed: ["jingle/session-initiate.xml", "colibri2/media-audio-video"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ParameterPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtcpFbPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/PayloadTypeUtil.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt]]"
---
## Purpose

The XEP-0167 `payload-type` element: one codec offer/answer entry with `id`, `name`, `clockrate`, `channels`, `ptime`, `maxptime`, plus child `parameter` and `rtcp-fb` lists. The media-description atom every offer, answer, and colibri2 `media` element carries.

## In the system

Parsed via `JingleIQProvider` (JingleIQProvider.java:52-57). Built by the focus's offer factory (jicofo:.../codec/JingleOfferFactory.java imports the jingle package). Consumed by the bridge twice: Jingle offers through the focus's conversion (jicofo:.../codec/CodecUtil.kt), and colibri2 `media` directly — `Media` embeds this same class as children (jitsi-xmpp-extensions:.../colibri2/Media.java:101-103), and `Colibri2ConferenceHandler` converts each into a bridge `PayloadType` via `PayloadTypeUtil.create` (jitsi-videobridge:.../colibri2/Colibri2ConferenceHandler.kt:251-253, 479-480). The bridge's runtime model is `org.jitsi.nlj.format.PayloadType` (its record is the mirror).

## Behavior notes

1. Element `payload-type`, namespace `urn:xmpp:jingle:apps:rtp:1` (PayloadTypePacketExtension.java:32-38).
2. Attributes: `channels` (default 1 when absent, per XEP-0167, PayloadTypePacketExtension.java:118-125), `clockrate`, `id`, `maxptime`, `ptime`, `name`. The int getters use `getAttributeAsInt(name)`, which returns -1 for an absent attribute and throws on a non-integer value (AbstractPacketExtension.java:385-421).
3. Children are `parameter` and `rtcp-fb` elements, stored in the base child list and fetched by type (PayloadTypePacketExtension.java:241-281).
4. `clone` is a deep copy: clones each `rtcp-fb` and each `parameter` (PayloadTypePacketExtension.java:75-92).
5. Attributes keep insertion order in serialization because the base attribute map is a `LinkedHashMap` (AbstractPacketExtension.java:93).

## Rust design

`pub struct PayloadType { id: u8, name: Option<String>, clockrate: Option<u32>, channels: Option<u8>, ptime: Option<u32>, maxptime: Option<u32>, parameters: Vec<Parameter>, rtcp_fb: Vec<RtcpFb> }` in `crates/protocol`. `id` becomes `u8` at the boundary because the bridge narrows it (`ext.id.toByte()`, PayloadTypeUtil.kt:89); parse must reject or clamp out-of-range ids so the conversion is total. Preserve child order in serialization. The colibri2 `media` reuse (fact: Media.java:101-103) means one Rust type serves both namespaces; only the parent differs.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse attributes straight into typed fields with one pass; no intermediate string map (upstream keeps an Object-valued map and re-parses per getter, PayloadTypePacketExtension.java:108-233) | Removes repeated string-to-int parses and one map per element | low | Checklist item 1: a session-initiate carries dozens of payload types per content; docs/10 gate M5 (join storm 500/s) multiplies the parse cost |

## Tests and fixtures

Port `jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtensionTest.java`; it round-trips payload types with parameters and rtcp-fb children. Fixtures: `jingle/session-initiate.xml` (full offer), `colibri2/media-audio-video` (the same elements under colibri2 `media`, shared with [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java]]).

## Open questions

1. A missing `id` parses as -1 upstream (AbstractPacketExtension.java:390-392) and `PayloadTypeUtil.create` narrows it with `toByte()` (PayloadTypeUtil.kt:89); whether any real sender ever omits `id` decides if the Rust parse must accept it or fail. Resolve with a captured stanza corpus (R-pr-002). blocked: needs a captured stanza corpus (R-pr-002) to decide accept-vs-fail for a missing id
