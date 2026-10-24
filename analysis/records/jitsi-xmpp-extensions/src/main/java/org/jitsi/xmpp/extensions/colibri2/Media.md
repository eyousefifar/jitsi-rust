---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java
lang: java
loc: 239
kind: source
priority: 0
target: protocol
subsystem: protocol.colibri2
status: done
decision: replace
risk: medium
requirements: [R-pr-001, R-pr-003]
touchpoints: ["media@jitsi:colibri2", "payload-type@urn:xmpp:jingle:apps:rtp:1", "rtp-hdrext@urn:xmpp:jingle:apps:rtp:rtp-hdrext:0"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java"]
fixtures_needed: ["colibri2/media-audio-video"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---
## Purpose

The `<media>` element (namespace `jitsi:colibri2`): one media direction's RTP negotiation for an endpoint or relay. It carries a `type` attribute (audio/video) and child `payload-type`, `rtp-hdrext`, and `extmap-allow-mixed` elements from the Jingle XEPs (jitsi-xmpp-extensions:.../Media.java:33-46, 141-157).

## In the system

`<media>` is a child of any conference entity: `AbstractConferenceEntity` holds a list and `getMedia()` reads it (jitsi-xmpp-extensions:.../AbstractConferenceEntity.java:92-95, 120-123). The focus builds audio and video `Media` for relay create from `CodecUtil` payload types and header extensions, adding `extmap-allow-mixed` when configured (jicofo:.../Colibri2Session.kt:665-686). The bridge consumes it add-only: payload types and header extensions are installed on the endpoint transceiver, unknown ones are logged and dropped, and media is never echoed in the response (Colibri2ConferenceHandler.kt:249-264). Provider registered at IqProviderUtils.java:164-165.

## Behavior notes

1. Element `media`, namespace `jitsi:colibri2` (jitsi-xmpp-extensions:.../Media.java:36-46).
2. The `type` attribute is mandatory at build: the builder throws `IllegalArgumentException` when unset (Media.java:68-72). The type value is `MediaType` from `org.jitsi.utils` (external jitsi-utils dependency; AUDIO/VIDEO used by callers — enum values unverified here).
3. Builder child order is fixed: payload types, then RTP header extensions, then the single optional `extmap-allow-mixed` element (Media.java:74-87). Getters filter children by type, so order is not semantically load-bearing for consumers (Media.java:101-120).
4. `extmap-allow-mixed` is presence-signaled: the accessor returns the child or null; the bridge reduces it to a boolean with `setExtmapAllowMixed(media.extmapAllowMixed != null)` (Media.java:117-120; Colibri2ConferenceHandler.kt:261).
5. Parse validation: missing `type` throws `RequiredAttributeMissingException`; an unknown type value throws `SmackParsingException` (Media.java:223-235). Invalid media aborts the whole IQ parse.
6. Bridge-side media handling is add-only — there is no removal path (upstream TODO at Colibri2ConferenceHandler.kt:249-252). `acceptAudio`/`acceptVideo` are recomputed from the installed payload types after media is applied (Colibri2ConferenceHandler.kt:266-271).

## Rust design

`decision: replace`. In `crates/protocol`: `struct Media { media_type: MediaType, payload_types: Vec<PayloadType>, rtp_header_extensions: Vec<RtpHdrExt>, extmap_allow_mixed: bool }`. `MediaType` is a local enum (`audio`, `video`, plus unknown passthrough to keep R-pr-003 for new types — stock builds only use audio/video today, unverified). `extmap_allow_mixed` is a bool from element presence (fact 4); serialize the empty element only when true. `PayloadType` and `RtpHdrExt` are the shared jingle models; their fields belong to their own records. Parse errors mirror fact 5: `MissingAttribute("type")` and `InvalidMediaType`. The add-only semantics (fact 6) are handler behavior; keep the protocol type diff-able so the handler port can later add removal without a wire change.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Store payload types and header extensions as typed enums with `SmallVec` buffers (typical counts are under 10 audio and under 20 video entries) | Removes list-growth reallocation per media element; smaller cache footprint per IQ parse | low | Checklist item 1: these lists are the bulk of a relay-create IQ's children; join storms parse them once per endpoint (docs/10#6 gate M5) |

Checklist answers: allocations are the child list plus one object per child (per control message). Copies: one. Locks and syscalls: none. At 10x scale, relay creates with full codec lists dominate this file's cost; nothing breaks first. No section 2-4 technique applies — this is control-plane XML, and S6 targets the JSON bridge channel.

## Tests and fixtures

Round-trip in `src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java` (worklist item); the jicofo relay-media shape is covered by `ColibriTranscriptionTest` (jicofo worklist). Fixture `colibri2/media-audio-video`: one `<media type='audio'>` and one `<media type='video'>` with payload types, `rtp-hdrext` entries, and `extmap-allow-mixed` on video only, plus one IQ with an invalid `type` value for the error path.

## Open questions

1. The full `MediaType` enum and its `parseString` case rules live in the jitsi-utils dependency, which is not cloned under `reference/`. Resolve by pinning the jitsi-utils version and reading it; until then the Rust enum accepts lowercase `audio`/`video` only (unverified for other values). blocked: jitsi-utils is not cloned under reference/ (MediaType enum lives there); resolve by pinning and reading the jitsi-utils version before the protocol crate media module lands
