---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java
lang: java
loc: 288
kind: source
priority: 0
target: protocol
subsystem: protocol.colibri2
status: done
decision: replace
risk: high
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["media-source@jitsi:colibri2", "source@urn:xmpp:jingle:apps:rtp:ssma:0", "ssrc-group@urn:xmpp:jingle:apps:rtp:ssma:0"]
rust_crates: [quick-xml]
perf_items: 2
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/colibri2/MediaSourceTest.java"]
fixtures_needed: ["colibri2/sources-fid-synthetic", "colibri2/conference-modified-response"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sources.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceGroupPacketExtension.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
---
## Purpose

The `<media-source>` element (namespace `jitsi:colibri2`): one named source. Attributes `id` (the source name), `type` (media type), and `synthetic`; children are `<source>` SSRC elements and `<ssrc-group>` grouping elements (jitsi-xmpp-extensions:.../MediaSource.java:31-65). This is the wire identity of every forwarded stream in Colibri2.

## In the system

`<media-source>` children live inside `<sources>` ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sources.java]]:60-72), which is a child of endpoints and relays. The focus builds them from `EndpointSourceSet` grouped by source name, preserving the `synthetic` flag (jicofo:.../Extensions.kt:60-96, record fact 2). The bridge consumes each one: per-source SSRCs become receive SSRCs, groups become SSRC associations, video sources are rebuilt through `MediaSourceFactory`, audio becomes `AudioSourceDesc(ssrc, owner, id, synthetic)` (Colibri2ConferenceHandler.kt:289-311, 530-554). On create responses the bridge sends feedback sources with ids `jvb-a0`/`jvb-v0` (Colibri2ConferenceHandler.kt:144-169; handler record fact 4). Provider registered at IqProviderUtils.java:161-162.

## Behavior notes

1. Element `media-source`, namespace `jitsi:colibri2` (jitsi-xmpp-extensions:.../MediaSource.java:40-50).
2. `id` and `type` are mandatory at build (`IllegalArgumentException` when unset); `synthetic` defaults false and is serialized only when true (MediaSource.java:82-97, 129-132).
3. Children: `SourcePacketExtension` (`source`, namespace `urn:xmpp:jingle:apps:rtp:ssma:0`, attributes `ssrc`, `rid`, `name`, `videoType` — the element lives in the colibri v1 package) and `SourceGroupPacketExtension` (`ssrc-group`, attribute `semantics`) (MediaSource.java:99-107, 137-148; colibri/SourcePacketExtension.java:44-67; jingle/SourceGroupPacketExtension.java:36-46).
4. Parse validation: missing or unparseable `type` throws; missing `id` throws (MediaSource.java:266-285). An invalid `media-source` aborts the whole IQ parse.
5. The `id` (source name) flows through the whole media plane: it is echoed in `AudioSourceDesc` and in `MediaSourceFactory.createMediaSource(..., it.id, ...)` on the bridge (Colibri2ConferenceHandler.kt:300, 307, 544), and clients address sources by it. A dropped or mangled id breaks forwarding silently.
6. `synthetic` marks bridge-generated sources; the focus forwards them only to subscribed endpoints, and the bridge passes the flag into both the video and audio source descriptors (jicofo:.../Extensions.kt:72-74; Colibri2ConferenceHandler.kt:300, 307, 541).
7. Visitor endpoints with non-empty sources are rejected `bad_request` by the bridge (Colibri2ConferenceHandler.kt:280-285).

## Rust design

`decision: replace`. In `crates/protocol`: `struct MediaSource { id: String, media_type: MediaType, synthetic: bool, sources: Vec<Source>, ssrc_groups: Vec<SsrcGroup> }`. `Source { ssrc: u32, name: Option<String>, rid: Option<String>, video_type: Option<String> }` — parse `ssrc` as `u32` at the boundary and fail the element on non-numeric input (upstream defers to a string attribute; the SSRC accessor is verified long/decimal at colibri/SourcePacketExtension.java:176-199, so keep a fixture for a huge SSRC value). `SsrcGroup { semantics: String, ssrcs: Vec<u32> }`. Preserve facts 2-4: skip `synthetic` when false, require `id` and `type`, fail the parse on invalid values. Group order and source order are preserved (`Vec`), because the bridge maps FID/FEC groups positionally onto SSRCs downstream (Colibri2ConferenceHandler.kt:290-293). This type is shared with the `conference-modified` feedback-source path ([[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]] `parseSources`).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Reserve `sources`/`ssrc_groups` capacity from a first-pass child count, or parse into a reusable buffer per IQ | Avoids repeated Vec growth on large source lists (100 endpoints x 3 simulcast layers makes sources the largest part of a modify IQ) | low | Checklist item 1: one allocation growth per child today; join storm and mass re-invites parse these lists repeatedly (docs/10#6 gate M5) |
| Parse `ssrc` attributes directly from bytes to `u32` without an intermediate String | One String allocation per SSRC removed; SSRCs are the most repeated attribute in the corpus | low | Checklist item 1-2: most-repeated token gets the cheapest parse path |

Checklist answers: per media-source, allocations are one object per source/group plus attribute strings. Copies: one (event to model). Locks and syscalls: none. At 10x scale the sources list is what breaks first in IQ size and parse time; feedback sources in every create response double the parse volume. No section 2-4 technique applies (control-plane XML; S6 is the JSON channel).

## Tests and fixtures

Port `src/test/java/org/jitsi/xmpp/extensions/colibri2/MediaSourceTest.java` (worklist item) for build/parse round-trips. Risk is high, so fixtures are mandatory (docs/11 rule 3.1.4): `colibri2/sources-fid-synthetic` — a `<sources>` with one video `media-source` (id, two `source` children, one `ssrc-group` semantics `FID`, `synthetic='true'`) and one audio `media-source` with an unnamed source; `colibri2/conference-modified-response` — feedback sources with ids `jvb-a0`/`jvb-v0` consumed by the focus. Add an invalid-`type` and missing-`id` error fixture from fact 4.

## Open questions

1. `SourcePacketExtension.getSsrc` accessor type (Long vs String) and whether the SSRC attribute is always decimal. resolved: getSSRC returns long via Long.parseLong of the attribute string, -1 when absent; the setter masks 0xffffffffL & ssrc and writes a decimal string (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java:176-199) — the attribute is always decimal
2. Whether `videoType` on `source` is set by any stock sender today. Resolve by grepping lib-jitsi-meet and jicofo source-signaling paths when their records are written. resolved: no stock sender evidenced: jicofo's toEndpoint writes no videoType on sources (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt:98-132) and lib-jitsi-meet maps videoType from presence only; keep parse support
