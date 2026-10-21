---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/VideoType.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/VideoType.kt
lang: kt
loc: 27
kind: source
priority: 1
target: focus
subsystem: control.source-signaling
status: done
decision: port
risk: low
requirements: [R-fc-002, R-fc-004]
touchpoints: ["source (urn:xmpp:jingle:apps:rtp:ssma:0)", "SourceInfo presence (jitsi-meet)"]
rust_crates: [serde]
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt", "jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfoTest.kt"]
fixtures_needed: ["source-signaling/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfo.kt]]"
---

## Purpose

The enum of client-declared video source kinds: `Camera` and `Desktop` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/VideoType.kt:18-20). The focus uses it to tell screenshare sources apart from camera sources in the source-signaling model.

## In the system

[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]] parses it from the Jingle `source` element and writes it back (Source.kt:52, 72-74). The MUC `SourceInfo` presence parser also parses client video types with it (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfo.kt:35-40). The bridge receives the value only indirectly; colibri2 `MediaSource` signaling carries source names, and receivers derive the type from the name suffix.

## Behavior notes

1. `toString` lowercases, so XML and JSON carry `camera` and `desktop` (VideoType.kt:22).
2. `parseString` matches case-insensitively against the variant names and throws `IllegalArgumentException` for anything else, including null (VideoType.kt:24-25).
3. Exactly two values exist. There is no unknown or passthrough variant; an unrecognized client video type fails source parsing, which fails the whole Jingle source parse (`IllegalArgumentException`, EndpointSourceSet.kt:164-165).

## Rust design

Port as a two-variant enum with lowercase serialization and case-insensitive parsing returning a typed error. The wire strings `camera` and `desktop` are the contract; keep them in one place.

## Performance opportunities

none applies. A two-value parse at signaling rate (docs/10-performance-playbook.md#5).

## Tests and fixtures

`SourceTest.kt` covers the video-type round trip through `Source` XML, and `SourceInfoTest.kt` covers the MUC `SourceInfo` JSON path. Add one invalid video type to the `source-signaling/` fixture with its parse error.

## Open questions

none.
