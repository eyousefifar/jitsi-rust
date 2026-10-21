---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtcpFbPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/RtcpFbPacketExtension.java
lang: java
loc: 98
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["rtcp-fb@urn:xmpp:jingle:apps:rtp:rtcp-fb:0"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtensionTest.java"]
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt]]"
---

## Purpose

The `rtcp-fb` element of XEP-0293: one RTCP feedback mechanism attached to a payload type (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtcpFbPacketExtension.java:21-27).

## In the system

A child of `payload-type` only. `PayloadTypePacketExtension` collects them (`addRtcpFeedbackType`, `getRtcpFeedbackTypeList`, PayloadTypePacketExtension.java:266-280) and deep-copies them when a payload type is cloned (PayloadTypePacketExtension.java:81-83). The producer is jicofo's `CodecUtil`, which attaches the canonical set per codec when building the offer (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt:74-94, 302-323). The colibri1 JSON bridge channel serializes the same list (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java:61, 244-273, 306-313). Registered in `JingleIQProvider` (JingleIQProvider.java:193-198).

## Behavior notes

1. Namespace `urn:xmpp:jingle:apps:rtp:rtcp-fb:0`, element `rtcp-fb` (RtcpFbPacketExtension.java:32-37).
2. Two string attributes: `type` (feedback type) and `subtype` (feedback subtype); both are optional and stored in the generic attribute map (RtcpFbPacketExtension.java:42-47, 61-97).
3. `subtype` is genuinely optional on the wire: plain `nack` has no subtype, while `nack pli` and `ccm fir` do (CodecUtil.kt:74-80).
4. The focus set includes `goog-remb` and `transport-cc` with no subtype (CodecUtil.kt:302-306).
5. Serialization order follows child-insertion order of the parent payload type; there is no canonical ordering in this class (PayloadTypePacketExtension.java:266-280, unverified for the provider's parse order).
6. In colibri1 JSON the list becomes a `rtcp-fbs` array of `{type, subtype}` objects keyed off the same attribute-name constants (JSONSerializer.java:61, 267-271).

## Rust design

`struct RtcpFb { fb_type: String, subtype: Option<String> }` in `crates/protocol`, with `Vec<RtcpFb>` on the `PayloadType` struct. Both fields stay strings: the wire vocabulary is open (R-pr-003) and the media layer maps known types itself. The colibri JSON adapter reuses the struct, so the JSON key names stay the single source of truth.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Parsed once per offer/accept and once per colibri allocation; per-message cost, never per-packet. |

## Tests and fixtures

Port `PayloadTypePacketExtensionTest.java`, which builds and round-trips payload types with rtcp-fb children (lines 28, 53, 78, 121). Fixture: `jingle/session-initiate.xml` must include payload types carrying `nack`, `nack pli`, `ccm fir`, and `transport-cc` so the Option-shaped subtype round-trips both ways (R-pr-002).

## Open questions

- none.
