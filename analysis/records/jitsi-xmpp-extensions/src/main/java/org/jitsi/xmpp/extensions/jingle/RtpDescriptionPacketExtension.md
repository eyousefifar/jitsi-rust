---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java
lang: java
loc: 333
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["description@urn:xmpp:jingle:apps:rtp:1", "RTP over Jingle (XEP-0167)", "source@urn:xmpp:jingle:apps:rtp:ssma:0", "ssrc-group@urn:xmpp:jingle:apps:rtp:ssma:0"]
rust_crates: [quick-xml]
perf_items: 2
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtensionTest.java"]
fixtures_needed: ["jingle/session-initiate.xml", "colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ContentPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/EncryptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/BandwidthPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CryptoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ExtmapAllowMixedPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceGroupPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
---
## Purpose

The `description` element of RTP-over-Jingle (XEP-0167): the media type, the sending SSRC, and the full codec/hdr-ext/feedback/encryption negotiation for one content (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java:24-50). It is the media half of every `session-initiate`/`session-accept` content and the wire source for the bridge's source model.

## In the system

A child of `content` ([jitsi-xmpp-extensions:.../ContentPacketExtension.java] record). The focus builds one per content in `JingleOfferFactory` ([jicofo:.../JingleOfferFactory.md]); `ParticipantInviteRunnable.updateOffer` then splices the bridge transport into the same description tree (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:440-470). The bridge parses the description to build `Media` and, through the ssma children, `MediaSource` ([jitsi-xmpp-extensions:.../colibri2/MediaSource.md]); those feed the runtime simulcast model ([jitsi-videobridge:.../nlj/MediaSources.kt], [jitsi-videobridge:.../nlj/MediaSourceDesc.kt]). jicofo reads the ssma children back out of a parsed description to build source updates (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt:174-186). Parsing is generic: `DefaultPacketExtensionProvider` copies the open-tag attributes, then resolves each child through the provider registry and calls `addChildExtension` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java:88-96, 116-144). Registered at JingleIQProvider.java:45-50.

## Behavior notes

1. Namespace `urn:xmpp:jingle:apps:rtp:1`, element `description`, attributes `media` (audio/video/application) and `ssrc` (RtpDescriptionPacketExtension.java:35-50). A second constructor allows a different namespace with the same element (RtpDescriptionPacketExtension.java:101-104); nothing in the tree uses it (unverified for external forks).
2. Typed children: `payload-type*` (list), `encryption?`, `bandwidth?`, `rtp-hdrext*` (extmap list), `extmap-allow-mixed?` (RtpDescriptionPacketExtension.java:55-85).
3. Serialization order is fixed and observable: payload types, encryption, bandwidth, extmap list, extmap-allow-mixed, then the generic children (RtpDescriptionPacketExtension.java:182-210). The generic list is where `source` and `ssrc-group` (XEP-0339) land, because their types fall through `addChildExtension`'s dispatch to `super` (RtpDescriptionPacketExtension.java:218-237; AbstractPacketExtension.java:252-256).
4. `getChildExtensions` rebuilds its list on every call and clears the cached `children` field (RtpDescriptionPacketExtension.java:183-209). That is one allocation plus a clear per serialization; keep the rebuild semantics but not the shared scratch list in Rust.
5. Upstream parse bug: the `extmap-allow-mixed` branch casts the field, not the parameter — `this.setExtmapAllowMixed((ExtmapAllowMixedPacketExtension)extmapAllowMixed)` — so a parsed `extmap-allow-mixed` child sets the field to null and the element is dropped from the model (RtpDescriptionPacketExtension.java:233-234). Programmatic builders set the field directly and serialize fine, which is why jicofo offers still carry it. The Rust port must round-trip the element in both directions (R-pr-002); this is a deliberate deviation, recorded here.
6. Attribute values stay strings in the generic map until a typed getter runs (getMedia/getSsrc return `getAttributeAsString`, RtpDescriptionPacketExtension.java:113-152). The SSRC is never validated as a number here.
7. The focus-side source pipeline reads ssma children by type from a parsed description and pairs them with the `media` attribute (EndpointSourceSet.kt:174-209).
8. Unregistered children are NOT preserved: `DefaultPacketExtensionProvider` drops them with a log when no provider resolves (DefaultPacketExtensionProvider.java:124-129); only provider-resolved children are attached (:142). The generic child list preserves registered-but-undispatched types (the source/ssrc-group fall-through), not arbitrary unknowns. Rust round-trip of truly unknown elements is a deliberate deviation from upstream parse behavior (R-pr-002 note).

## Rust design

One struct in `crates/protocol`:

`RtpDescription { media: String, ssrc: Option<String>, payload_types: Vec<PayloadType>, encryption: Option<Encryption>, bandwidth: Option<Bandwidth>, extmaps: Vec<RtpHdrExt>, extmap_allow_mixed: bool, sources: Vec<Source>, ssrc_groups: Vec<SourceGroup>, unknown: Vec<UnknownElement> }`.

Keep `media` and `ssrc` as strings on the model edge (fact 6); `crates/bridge` narrows them. `extmap_allow_mixed` is a bool, fixing fact 5 by construction. Serialize children in fact 3's order. Ownership: value types, no shared mutability; conversion to colibri2 `Media`/`MediaSource` and to `MediaSourceDesc` lives in the consumer records, not here.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serialize lazily, once, into the stanza writer (upstream rebuilds the child list per `getChildExtensions` call, fact 4) | Removes a list rebuild plus reallocation per emit | low | Checklist item 1: per-message cost multiplied by docs/10 gate M5 (join storm 500/s) |
| Single parse pass: bind children by element name during the provider walk instead of the instanceof dispatch chain (fact 3, DefaultPacketExtensionProvider.java:116-144) | Removes a dispatch per child; descriptions carry 30+ payload types per content | low | Checklist items 1-2: fewer intermediate objects per join; wire output identical |

Section 2 packet techniques (S1-S8) do not apply: signaling only, never per-packet. What breaks first at 10x scale: re-parsing full offers on every source update; the focus should diff at the `EndpointSourceSet` level, not re-parse descriptions.

## Tests and fixtures

Port `PayloadTypePacketExtensionTest.java` (the only jingle-package test upstream) for the child round-trip mechanics. Required fixture: `jingle/session-initiate.xml` with an audio and a video description carrying payload types (with rtcp-fb and parameters), header extensions, `extmap-allow-mixed`, encryption, bandwidth, and ssma `source`/`ssrc-group` children. Round-trip must be byte-stable including child order (fact 3) and the extmap-allow-mixed case of fact 5 (R-pr-002).

## Open questions

1. Whether any stock client depends on receiving `extmap-allow-mixed` echoed back in a `session-accept` (fact 5 drops it upstream). Resolve during the M2 conformance replay; until then the port round-trips it. resolved: no receive-side handling of extmap-allow-mixed exists in lib-jitsi-meet (only SDP.spec.ts translation vectors), so no echo dependence is evidenced; the port keeps round-trip and the M2 replay confirms
2. Whether the second (custom-namespace) constructor is used anywhere outside this tree; resolve with a repo-wide grep at port time. Currently unverified. resolved: all corpus usages are the default constructor (jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java:133,154,182; jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ColibriAndJingleXmppConnection.kt:98,107); no custom-namespace constructor user exists
