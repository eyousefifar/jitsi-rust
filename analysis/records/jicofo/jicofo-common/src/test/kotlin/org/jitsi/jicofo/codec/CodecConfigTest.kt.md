---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt
lang: kt
loc: 288
kind: test
priority: 2
target: focus
subsystem: focus.jingle.codec
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt]]"
---

## Purpose

Pins the full default codec/payload-type and RTP-extension tables of `CodecConfig`, the -1-disables rule, and the legacy-over-new config precedence.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt]]. The PT table is wire-visible: these numbers land in Jingle offers clients parse (see docs/04). Uses `withLegacyConfig`/`withNewConfig`.

## Behavior notes

1. Default video PTs: av1 41 (rtx 42), vp8 100 (rtx 96), vp9 101 (rtx 97), h264 107 (rtx 99), all enabled with rtx enabled (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt:27-46).
2. Default audio: opus pt 111, minptime 10, inband FEC on; opus red disabled and its `pt()` getter throws while disabled (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt:48-53).
3. Default RTP extension IDs and enable flags: framemarking 9 off, abs-send-time 3 on, tof 2 off, videoContentType 7 off, rid 4 off, tcc 5 on, audioLevel 1 on, mid 10 on, av1DependencyDescriptor 11 on (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt:55-80).
4. Disabling a codec (flag, pt=-1, or rtx-pt=-1) also disables its rtx and makes `pt()`/`rtxPt()` throw; a pt set together with enabled=true stays disabled when pt=-1 (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt:83-112,154-192).
5. Overrides work for both config systems (`org.jitsi.jicofo.VP8_PT=111`, `jicofo.codec.video.vp8.pt=111`, extension enable/id keys) (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt:114-257).
6. With both systems present, legacy wins in both directions (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt:265-286).

## Rust design

Port into the `crates/focus` codec-config tests. Port the two default tables (PT table, extension-ID table) as const data and assert them verbatim; they are the wire contract for offers. Encode "disabled" as `Option<u8>` so the throwing getters become `None` returns; the tests then assert `is_none()` instead of throw.

## Performance opportunities

None applies. Startup-time config read; docs/10 section 5 checklist items target per-packet work, absent here.

## Tests and fixtures

decision: port. Add to `tests_to_port` of [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt]] (it previously listed only CodecUtilTest). Needs the HOCON/legacy test harness from [[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt]]. No fixtures.

## Open questions

none.
