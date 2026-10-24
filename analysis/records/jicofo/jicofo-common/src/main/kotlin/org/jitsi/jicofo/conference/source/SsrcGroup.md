---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt
lang: kt
loc: 89
kind: source
priority: 1
target: focus
subsystem: control.source-signaling
status: done
decision: port
risk: low
requirements: [R-fc-004, R-fc-005]
touchpoints: ["ssrc-group (urn:xmpp:jingle:apps:rtp:ssma:0)"]
rust_crates: [serde_json, quick-xml]
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt", "jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupTest.kt"]
fixtures_needed: ["source-signaling/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupSemantics.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceGroupPacketExtension.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]]"
---
## Purpose

`SsrcGroup` is the focus-side description of one SSRC grouping, the equivalent of an `a=ssrc-group` SDP line (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt:26-31). Clients signal it in Jingle; the focus forwards it to the bridge, where it becomes the simulcast and RTX group structure of `MediaSources`.

## In the system

`EndpointSourceSet.fromJingle` parses it from Jingle `ssrc-group` children (EndpointSourceSet.kt:186-188), and `Extensions.kt` parses bridge feedback groups the same way (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt:53). It lives in [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]] sets next to [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]] values. The bridge-side counterpart is the group list inside [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]].

## Behavior notes

1. Fields: `semantics` ([[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupSemantics.kt]]), an ordered `ssrcs` list, and `mediaType` which defaults to VIDEO when not given (SsrcGroup.kt:27-31).
2. `fromPacketExtension` parses the semantics string and converts a parse failure into `IllegalArgumentException` (SsrcGroup.kt:51-57). The SSRC list preserves the XML order, which is load-bearing: the first SIM SSRC is the bridge's target SSRC and the second FID SSRC is the RTX SSRC (EndpointSourceSet.kt:264-277).
3. `toPacketExtension` writes the semantics string and one child `ssrc` element per SSRC (SsrcGroup.kt:34-39).
4. `compactJson` encodes the group as a JSON array with a one-letter semantics head: `["s",1,2,3]` for SIM, `["f",1,2]` for FID (SsrcGroup.kt:63-81). This is part of the client-facing `JsonMessage` sources blob.
5. `toJson` is a debug format (SsrcGroup.kt:83-88).
6. Equality includes the media type, so the same group signaled for audio and video counts as two groups (SsrcGroup.kt:27-31, data-class equality).

## Rust design

Port as `struct SsrcGroup { semantics: SsrcGroupSemantics, ssrcs: Vec<u32>, media_type: MediaType }` with derived equality and hash. Keep the SSRC order; document that the first element is the primary. XML conversion moves to `crates/protocol`. The compact JSON ports exactly, including the one-letter head, because clients parse it (docs/04-protocol-reference.md XEP-0339 row).

## Performance opportunities

none applies. Groups are few (up to 4 per endpoint per the validator comment, ValidatingConferenceSourceMap.kt:294) and signaling-rate (docs/10-performance-playbook.md#5).

## Tests and fixtures

`EndpointSourceSetTest.kt` covers group parse, serialize, compact JSON, and the strip-simulcast interaction. Reuse the `source-signaling/` fixture: a SIM group of three SSRCs, an FID pair, and one invalid-semantics group.

## Open questions

1. Whether any code path constructs an audio `SsrcGroup` in practice; the default media type is VIDEO and the constructor default suggests no. Resolve by grepping call sites during the port. Currently unverified. resolved: no audio SsrcGroup construction in the corpus: SsrcGroup.kt:59 carries the parsed mediaType, and the only default ctor use (ValidatingConferenceSourceMap.kt:334) is the VIDEO default
