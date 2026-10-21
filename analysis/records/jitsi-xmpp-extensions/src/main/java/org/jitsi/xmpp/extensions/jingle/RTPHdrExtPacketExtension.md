---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java
lang: java
loc: 216
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["rtp-hdrext@urn:xmpp:jingle:apps:rtp:rtp-hdrext:0", "parameter@urn:xmpp:jingle:apps:rtp:1", "media@jitsi:colibri2"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml", "colibri2/media-audio-video"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ParameterPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ContentPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
---

## Purpose

The XEP-0167-extension `rtp-hdrext` element: one RTP header extension mapping (`id`, `uri`, `senders`) with the SDP `extmap` attributes string carried as a single `parameter` child. Offers, answers, and colibri2 `media` all use it.

## In the system

Parsed via `JingleIQProvider` (JingleIQProvider.java:66-71). Built by the focus's offer factory (jicofo:.../codec/JingleOfferFactory.java imports the jingle package). Consumed by the bridge through colibri2: `Media` embeds this class for its `rtp-hdrext` children (jitsi-xmpp-extensions:.../colibri2/Media.java:109-111), and `Colibri2ConferenceHandler.toRtpExtension` converts each into a bridge `RtpExtension`, warning on unrecognized URIs (jitsi-videobridge:.../colibri2/Colibri2ConferenceHandler.kt:256-258, 392, 484-485). The bridge-side runtime mirror is `StreamInformation`'s extension mapping in the transceiver.

## Behavior notes

1. Element `rtp-hdrext`, namespace `urn:xmpp:jingle:apps:rtp:rtp-hdrext:0` (RTPHdrExtPacketExtension.java:42-48). Wire shape per the class javadoc: `id`, `senders`, `uri` attributes plus a `parameter` child named `attributes` (RTPHdrExtPacketExtension.java:28-32).
2. `id` is a string attribute here, not an int (RTPHdrExtPacketExtension.java:119-132).
3. `senders` reuses `ContentPacketExtension.SendersEnum` (`initiator`, `responder`, `both`, `none`); unknown values throw from `SendersEnum.valueOf` (RTPHdrExtPacketExtension.java:139-155; ContentPacketExtension.java:76-98).
4. `uri` is stored as a string attribute and parsed to `java.net.URI` on read (RTPHdrExtPacketExtension.java:162-175).
5. `setAttributes` clears all children and installs one `parameter` named `attributes` (RTPHdrExtPacketExtension.java:182-192); `getAttributes` scans children for that name (RTPHdrExtPacketExtension.java:199-214).
6. Two copy paths exist: `clone(source)` copies attributes plus the `attributes` parameter child (RTPHdrExtPacketExtension.java:84-99), and a copy constructor that copies id/senders/uri but not children (RTPHdrExtPacketExtension.java:101-112).

## Rust design

`pub struct RtpHdrExt { id: String, uri: String, senders: Option<Senders>, attributes: Option<String> }` in `crates/protocol`. Keep `id` as a string (fact 2) and validate at the bridge boundary, where the port of `toRtpExtension` already warns on unknown URIs. The `attributes` value becomes a plain field; the one-child `parameter` indirection (fact 5) is a wire encoding, not a model, so collapse it while serializing exactly one `parameter` child. `senders` unknown values become a typed parse error instead of a thrown `valueOf` (fact 3), with the same user-visible effect upstream's handler would produce.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Model `attributes` as a field, not a child element list scan (upstream linearly scans children per read, RTPHdrExtPacketExtension.java:199-214) | Removes a list scan per read; one allocation fewer per element | low | Checklist item 1: dozens of hdrext entries per description in AV1/SVC offers; docs/10 gate M5 multiplies parse cost |

## Tests and fixtures

No upstream test. Fixture `jingle/session-initiate.xml` carries rtp-hdrext entries with id, uri, senders, and an `attributes` parameter; `colibri2/media-audio-video` carries the same under colibri2 `media` (shared with [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java]]). Round-trip both (R-pr-002); add a bad-senders case to pin the error path.

## Open questions

- none.
