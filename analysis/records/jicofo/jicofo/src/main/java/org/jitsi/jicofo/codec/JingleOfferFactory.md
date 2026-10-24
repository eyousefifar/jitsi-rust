---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java
lang: java
loc: 187
kind: source
priority: 0
target: focus
subsystem: control.jingle
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: ["Jingle (XEP-0166)", "RTP over Jingle (XEP-0167)", "SCTP datachannel transport"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/codec/JingleOfferFactoryTest.kt"]
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/OfferOptions.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/JicofoConfig.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ContentPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/DtlsFingerprintPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ExtmapAllowMixedPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleHelperFunctions.ts]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/Offer.kt]]"
---
## Purpose

Builds the Jingle contents of the initial offer that the focus sends in `session-initiate` (docs/03-control-plane.md#3 step 10). It is a stateless singleton: audio, video, and data `content` elements, each with an RtpDescription and a placeholder transport. The real ICE/DTLS transport comes from the bridge and replaces the placeholder later.

## In the system

The only production caller is `ParticipantInviteRunnable.createOffer`, which applies per-participant `OfferOptions` constraints and wraps the result in an `Offer` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:289-300). Payload types and header extensions come from `CodecUtil` ([jicofo:.../CodecUtil.kt]), flags come from `OfferOptions` ([jicofo:.../OfferOptions.kt]). SCTP inclusion reads `JicofoConfig.config.enableSctp()` (jicofo-common/src/main/kotlin/org/jitsi/jicofo/JicofoConfig.kt:32-36); `extmap-allow-mixed` reads `Config.config.getExtmapAllowMixed()` (jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt:173-175).

## Behavior notes

1. `createOffer` emits contents in fixed order: audio, then video, then data. Data is included only when `JicofoConfig.config.enableSctp()` and `options.getSctp()` are both true (jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java:38-55).
2. Every content has `creator='initiator'`, `senders='both'`, and an `IceUdpTransport` with one empty `DtlsFingerprint` child (JingleOfferFactory.java:111-124). The empty transport is a placeholder: `ParticipantInviteRunnable.updateOffer` removes it and clones the bridge-allocated transport with candidates in its place (ParticipantInviteRunnable.java:440-451).
3. Audio content: `RtpDescription media='audio'` with header extensions first, then payload types, optional `extmap-allow-mixed`, and attribute `maxptime=60` (JingleOfferFactory.java:152-167).
4. Video content: `RtpDescription media='video'` with payload types first, then header extensions, and optional `extmap-allow-mixed` (JingleOfferFactory.java:131-145). The audio/video child ordering differs; keep it if XML ordering is observable (unverified whether any client parses order-sensitively).
5. `extmap-allow-mixed` is added to both audio and video descriptions when `Config.config.getExtmapAllowMixed()` is set (JingleOfferFactory.java:139-142, 159-162). Config key: `jicofo.codec.rtp-extensions.extmap-allow-mixed` (CodecConfig.kt:173-175). Default value: unverified.
6. Data content carries only `RtpDescription media='application'`; the `sctpmap` element is commented out here because the SCTP port comes from the bridge allocation and is added as `SctpMapExtension` in `updateOffer` (JingleOfferFactory.java:174-186; ParticipantInviteRunnable.java:453-459).
7. The class is a singleton (`INSTANCE`) with no mutable state (JingleOfferFactory.java:36). All variability flows in through `OfferOptions` and config reads.

## Rust design

Port as a pure function `create_offer(options: &OfferOptions, codec_config: &CodecConfig, enable_sctp: bool) -> Vec<JingleContent>` in `crates/protocol` (jingle types) used by `crates/focus`. `OfferOptions` is a bitset-like struct with the seven booleans from [jicofo:.../OfferOptions.kt:23-31]. Contents serialize with `quick-xml` into the `crates/protocol` Jingle model. The placeholder transport stays: the invite pipeline substitutes the bridge transport before `session-initiate` goes out (fact 2). No async, no errors: every path returns a value.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Precompute payload-type and extmap lists per `OfferOptions` variant (8 variants) instead of rebuilding extension objects per invite | Small; fewer allocations per join | low | Checklist item 1: per-message, not per-packet, but docs/10 gate M5 (join storm 500/s) multiplies it |

Section 2 packet techniques (S1-S8) do not apply: this file builds one XML tree per participant join and touches no media. S9 belongs to the XMPP connection layer.

## Tests and fixtures

Port `JingleOfferFactoryTest.kt` (verifies content composition per `OfferOptions`). Fixture `jingle/session-initiate.xml`: a complete `session-initiate` IQ from a two-participant conference, used to check the audio/video/data ordering, `maxptime=60`, and `extmap-allow-mixed` placement against stock-client expectations.

## Open questions

1. Default of `jicofo.codec.rtp-extensions.extmap-allow-mixed` (upstream ships a reference.conf default; not read here). Resolve by reading `jicofo-common/src/main/resources/reference.conf`. resolved: reference.conf:99 sets extmap-allow-mixed = true (jicofo-common/src/main/resources/reference.conf)
2. Whether any stock client depends on child-element order inside `rtp-description`. Resolve during M2 Jingle conformance replay with `lib-jitsi-meet`. blocked: needs the M2 Jingle conformance replay with stock lib-jitsi-meet
