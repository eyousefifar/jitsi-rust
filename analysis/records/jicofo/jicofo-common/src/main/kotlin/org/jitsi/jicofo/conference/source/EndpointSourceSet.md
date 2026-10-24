---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt
lang: kt
loc: 283
kind: source
priority: 1
target: focus
subsystem: control.source-signaling
status: done
decision: port
risk: high
requirements: [R-fc-004, R-fc-005]
touchpoints: ["source (urn:xmpp:jingle:apps:rtp:ssma:0)", "ssrc-group (urn:xmpp:jingle:apps:rtp:ssma:0)", "jingle:source-add/source-remove (XEP-0339 ssma)"]
rust_crates: [serde_json, quick-xml]
perf_items: 2
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt"]
fixtures_needed: ["source-signaling/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupSemantics.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/VideoType.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt]]"
---
## Purpose

`EndpointSourceSet` is the set of [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]] values and [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt]] values belonging to one endpoint (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt:30-34). It is the unit of change in source signaling: the focus parses one client update into one set, validates it, diffs sets, and serializes deltas back out to clients and to the bridge. Every `source-add`, `source-remove`, initial offer, and Colibri2 endpoint update passes through this type.

## In the system

`JitsiMeetConferenceImpl` builds it from client Jingle contents and passes it to `ValidatingConferenceSourceMap.tryToAdd`/`tryToRemove` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:1459, 1497). `SourceSignaling` keeps per-endpoint `signaledSources` and `updatedSources` as `ConferenceSourceMap`s of these sets and computes add/remove deltas with the set operators (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt:40-74). `JingleSession.addSource`/`removeSource` serialize the deltas into Jingle IQs (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt:288-298, 385-392). `Extensions.toColibriMediaSources` converts one set into colibri2 `Sources` XML for the bridge (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt:60-96), and `Colibri2Session.updateParticipant` sends it (see the [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]] record, fact 7). The bridge-side consumer of the result is [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]].

## Behavior notes

1. The set holds `sources` and `ssrcGroups` as Kotlin `Set`s; equality is exact on both members (EndpointSourceSet.kt:31-34). Convenience constructors wrap one source or one group (EndpointSourceSet.kt:35-36).
2. `isEmpty` requires both members empty; a set with groups but no sources is allowed by design, with an upstream comment that this may not be meaningful (EndpointSourceSet.kt:38-43).
3. `fromJingle` parses a list of `ContentPacketExtension`s. The media type comes from the `RtpDescription` `media` attribute, falling back to the content name (EndpointSourceSet.kt:173-178). It collects `source` and `ssrc-group` children of the description element and, for compatibility with older clients, also `source` children of the content element itself; the comment says the correct location is unknown (EndpointSourceSet.kt:180-192). An invalid media type or group semantics throws `IllegalArgumentException` (EndpointSourceSet.kt:164-169).
4. `toJingle` merges sources and groups into per-media-type `ContentPacketExtension`s via a caller-owned content map, creating an `RtpDescription` child when absent, and sets its `media` from the content name (EndpointSourceSet.kt:205-236). This shared-map form lets `ConferenceSourceMap.toJingle` merge all endpoints into one content list.
5. Set operators: `plus` is null-tolerant union, `minus` is exact set difference on both members, and single-item plus variants exist (EndpointSourceSet.kt:238-258). Exact equality means a client re-signaling a source with a changed MSID makes the difference non-empty.
6. `stripSimulcast` (lazy) removes every SIM group and all but its first SSRC, and removes the RTX SSRC and its FID group when the FID primary was removed. A FID group without exactly 2 SSRCs throws `IllegalArgumentException` (EndpointSourceSet.kt:260-283). The comment states the assumption: the bridge rewrites to the first SIM SSRC, so receivers need only that SSRC and its RTX partner (EndpointSourceSet.kt:70-75). `SourceSignaling` applies it per endpoint when `ConferenceConfig.stripSimulcast` is on, default true (SourceSignaling.kt:31, 100-101; jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt:138).
7. `compactJson` encodes the set as an array of up to four arrays: video sources, video groups, audio sources, audio groups, with trailing empty arrays dropped (EndpointSourceSet.kt:81-138). Clients parse this format; it flows out through `ConferenceSourceMap.compactJson` and the `JsonMessage` extension (JingleSession.kt:408-411).
8. Lazy values (`hasAudio`, `hasVideo`, `audioSsrcs`, `videoSsrcs`, `stripSimulcast`, `compactJson`) compute once per instance; the data class is otherwise immutable, so this is safe (EndpointSourceSet.kt:48-78, 110).

## Rust design

Port as an immutable value type: `struct EndpointSourceSet { sources: BTreeSet<Source>, ssrc_groups: BTreeSet<SsrcGroup> }`. `BTreeSet` gives deterministic iteration order, which the upstream `LinkedHashSet`-like ordering only partially guarantees; iteration order is observable in serialized XML and compact JSON, so the port must pick one order and test it. `from_jingle` and `to_jingle` become parse/serialize functions on `crates/protocol` jingle types. `strip_simulcast` becomes a function returning a new set; it keeps the FID-size error as a typed error because it is wire-visible (a client that signals a bad FID group fails source processing). `compact_json` ports exactly, array shapes and omissions included (docs/04-protocol-reference.md XEP-0339 row). Set operators port as `impl` ops with the same null-tolerant semantics for the optional wrappers.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per message: `fromJingle` allocates sets proportional to sources; `stripSimulcast` builds two intermediate sets and a filtered result (EndpointSourceSet.kt:260-283). At signaling rate this is small, but a source-add storm after a client reload multiplies it; the port can fuse filter steps into one pass.
2. Copies: the lazy `stripSimulcast` and `compactJson` cache per instance; the port keeps derived values computed on demand instead of cached, since sets are rebuilt per delta anyway.
3. Locks: none in this file; `ConferenceSourceMap` supplies the locking.
4. Syscalls: none.
5. At 10x scale: the first thing to grow is `compactJson` string building per signaled update across every receiving endpoint (O(endpoints x sources) strings). Serialize once per update and reuse the buffer, matching the SourceSignaling diff flow.
6. Applied techniques: none from sections 2-4; this is control-plane value logic.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-pass `strip_simulcast` that classifies groups and filters sources in one traversal | Half the intermediate allocations per update | low | Checklist items 1-2: the upstream version builds two mutation sets and re-filters the source list (EndpointSourceSet.kt:260-283); with 3-layer simulcast x RTX this runs per client update |
| Serialize `compact_json` once per conference update, not once per receiving endpoint | O(endpoints) string builds removed | low | Checklist item 5: the same delta string goes to every endpoint; only the filter differs when strip-simulcast settings differ |

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt`. It covers fromJingle parsing (both child locations), toJingle round trips, the set operators, stripSimulcast with SIM/FID groups and the invalid-FID error, and compactJson shapes. Fixture `source-signaling/`: a full Jingle content pair (audio and video) with sources and groups, the parsed set, its compact JSON, and its strip-simulcast result. Required because risk: high (rule docs/11 3.1.4): this type sits on every source signaling path and its JSON and XML outputs are wire-visible to stock clients.

## Open questions

1. Which child location real clients use for `source` elements (description or content); the upstream comment leaves it open (EndpointSourceSet.kt:180-182). Resolve by capturing a lib-jitsi-meet offer into the fixture. blocked: needs a captured lib-jitsi-meet offer (M2 replay)
2. Whether `SsrcGroup.mediaType` for audio ever occurs on the wire. Resolve with the same capture. blocked: needs the same capture (audio SsrcGroup on the wire)
