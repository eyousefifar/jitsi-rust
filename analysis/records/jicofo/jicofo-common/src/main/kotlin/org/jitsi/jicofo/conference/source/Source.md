---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt
lang: kt
loc: 120
kind: source
priority: 1
target: focus
subsystem: control.source-signaling
status: done
decision: port
risk: medium
requirements: [R-fc-004, R-fc-005]
touchpoints: ["source (urn:xmpp:jingle:apps:rtp:ssma:0)"]
rust_crates: [serde, serde_json, quick-xml]
perf_items: 1
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt"]
fixtures_needed: ["source-signaling/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/VideoType.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SSRCInfoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManager.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt]]"
---
## Purpose

`Source` is the focus-side description of one SSRC: the equivalent of one `a=ssrc` line in SDP (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt:25-44). It is the leaf value type of the source-signaling model. Clients signal it in Jingle (`source` element, namespace `urn:xmpp:jingle:apps:rtp:ssma:0`); the focus forwards it to the bridge in Colibri2 and to other clients in `source-add`/`source-remove` and `SourceInfo` presence.

## In the system

`EndpointSourceSet.fromJingle` constructs it when parsing client Jingle contents (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt:183-191), and `Extensions.kt` constructs it when parsing bridge-advertised feedback sources from `conference-modified` (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt:46-53). `Source` values are held in [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]] sets and validated by [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]] (SSRC range and ownership checks, ValidatingConferenceSourceMap.kt:78-89). The bridge-side counterpart models are `MediaSources`/`MediaSourceDesc` ([[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]], [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]); `Extensions.toColibriMediaSources` converts this type into colibri2 `MediaSource` XML (Extensions.kt:60-96).

## Behavior notes

1. Fields: `ssrc` (Long), `mediaType`, optional `name` (source name used by the bridge for per-source forwarding), optional `msid`, optional `videoType`, and `synthetic` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt:28-44). `synthetic` marks server-injected sources such as translated audio; the flag travels to the bridge on the colibri2 media-source element (Source.kt:38-43).
2. The XML constructor reads `ssrc`, `name`, the `msid` parameter child, and `videoType` from a `SourcePacketExtension` (Source.kt:46-53). It never sets `synthetic`; only server code creates synthetic sources.
3. `toPacketExtension` writes `ssrc` and `name`, adds an `SSRCInfoPacketExtension` owner child when an owner JID is given, adds the `msid` parameter when `encodeMsid` is true, and writes `videoType` (Source.kt:56-75). The owner child is how clients learn which endpoint a source belongs to (see [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SSRCInfoPacketExtension.java]]).
4. `compactJson` is a lazy, hand-built minimal JSON: `s`, `n`, `m`, and `v` only when the video type is Desktop; media type is omitted (Source.kt:77-96). It flows to clients through the `JsonMessage` extension (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt:408-411).
5. `Source.nameForIdAndMediaType` builds the deterministic client source name `"<endpointId>-<a|v><idx>"` (Source.kt:110-119). `Extensions.kt` uses it as a fallback when a source has no name (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt:67, 84), and the translation manager uses it for translated audio (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt:126).
6. Equality is data-class equality on all fields. `ValidatingConferenceSourceMap` removal matches by SSRC only, so MSID or name changes on removal are tolerated (ValidatingConferenceSourceMap.kt:150-155).

## Rust design

Port as a plain value struct: `struct Source { ssrc: u32, media_type: MediaType, name: Option<String>, msid: Option<String>, video_type: Option<VideoType>, synthetic: bool }`. Derive `PartialEq`, `Eq`, `Hash`, `Clone` so sets behave like the Kotlin data-class sets. SSRC becomes `u32`; upstream validates `0 < ssrc < 2^32` at admission (ValidatingConferenceSourceMap.kt:78-80), so the unsigned type cannot represent the invalid negative case and the port keeps the zero check. XML conversion moves to `crates/protocol` ssma types; `compactJson` ports as a `serde_json` write with the exact key set and omission rules, because clients parse this string. `compactJson` laziness disappears; the string is built on demand.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build `compact_json` into a small `String` on demand with a preallocated buffer sized from the field set | Removes per-call string builder growth during offer/add-source bursts | low | Checklist item 1: one small allocation per source per signaled update, multiplied by endpoints in large conferences; docs/10-performance-playbook.md#5 item 1 |

No other items apply. This type never sits on the media packet path; it runs at signaling rate.

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt`. It covers XML parse and serialize round trips, the `SSRCInfoPacketExtension` owner child, and `compactJson` (SourceTest.kt:31-60). Fixture `source-signaling/`: one `<source>` XML with name, msid parameter, and video-type attribute, plus its parsed struct and its compact JSON.

## Open questions

1. Whether any client still relies on `encodeMsid=false` output. The flag exists (Source.kt:56-60); grep its call sites when porting the jingle session. Currently unverified. resolved: single call site: Extensions.kt:76 passes encodeMsid=false for bridge feedback sources only (jicofo:jicofo-selector/.../colibri/Extensions.kt:76); no client-side reliance
