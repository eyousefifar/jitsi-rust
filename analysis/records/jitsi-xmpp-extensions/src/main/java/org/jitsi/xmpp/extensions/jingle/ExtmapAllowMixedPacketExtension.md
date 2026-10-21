---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ExtmapAllowMixedPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/ExtmapAllowMixedPacketExtension.java
lang: java
loc: 45
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["extmap-allow-mixed@urn:xmpp:jingle:apps:rtp:rtp-hdrext:0"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The `extmap-allow-mixed` flag element inside an RTP `description` (RFC 8285 section 7 signaling for one RTCP packet carrying mixed extensions). Pure presence marker.

## In the system

The focus adds it to audio and video descriptions when `jicofo.codec.rtp-extensions.extmap-allow-mixed` is set (jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java:139-142, 159-162; see [jicofo:.../JingleOfferFactory.java] record, fact 5). The focus reads it from client offers into the media description (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt:47). Parsing is registered in `JingleIQProvider` (jitsi-xmpp-extensions:.../JingleIQProvider.java:73-78). The media-transform side negotiates mixed encoding from the same signal (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt, file link only; line-level behavior unverified here).

## Behavior notes

1. Element `extmap-allow-mixed`; namespace reuses the RTP header-extension namespace `urn:xmpp:jingle:apps:rtp:rtp-hdrext:0` (ExtmapAllowMixedPacketExtension.java:30-37; RTPHdrExtPacketExtension.java:42-43).
2. No attributes and no children (class comment, ExtmapAllowMixedPacketExtension.java:21-23).
3. `RtpDescriptionPacketExtension` keeps it as a dedicated field and emits it last among its named children (RtpDescriptionPacketExtension.java:74, 204-205).

## Rust design

`pub struct ExtmapAllowMixed;` or a `extmap_allow_mixed: bool` field on the RTP description model, matching the DtlsFingerprint pattern. Serialize as the bare empty element in the rtp-hdrext namespace when the field is set.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Constant-size flag; per-message cost is the description's, not this element's. |

## Tests and fixtures

No upstream test. The `jingle/session-initiate.xml` fixture must include the flag on both audio and video so the offer-shape assertions cover placement (R-pr-002).

## Open questions

- none.
