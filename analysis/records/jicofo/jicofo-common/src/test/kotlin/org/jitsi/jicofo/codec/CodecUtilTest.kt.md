---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt
lang: kt
loc: 175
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt]]"
---

## Purpose

Pins the Jingle payload-type and RTP header-extension sets that CodecUtil builds for offers, per media type, under config changes and `OfferOptions`.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt]], called by the offer factory when focus builds audio/video descriptions. Runs with `IsolationMode.InstancePerLeaf` so each `withNewConfig` block sees fresh config (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt:28).

## Behavior notes

1. Every video codec gets clockrate 90000, `nack` and `transport-cc` feedback, and no `goog-remb`; its rtx PT carries parameter `apt=<primary pt>` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt:36-50,64-79,94-108).
2. A disabled codec produces no payload-type extension; a configured PT override is honored (`vp8.pt=123` yields id 123) (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt:52-59,81-88,110-117).
3. Opus is id from config, clockrate 48000, 2 channels; `red` is absent unless `jicofo.codec.audio.opus.red.enabled=true`, then it carries parameter value `111/111` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt:121-136).
4. Header-extension URIs: ssrc-audio-level audio-only, sdes:mid both media, transport-wide-cc both media; tcc is dropped by `OfferOptions(tcc = false)` and by config (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt:139-172).

## Rust design

Port into the `crates/focus` jingle offer tests. Keep the three URI vectors verbatim: `urn:ietf:params:rtp-hdrext:ssrc-audio-level`, `urn:ietf:params:rtp-hdrext:sdes:mid`, `http://www.ietf.org/id/draft-holmer-rmcat-transport-wide-cc-extensions-01` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt:141,147,157). Assert on Rust enum/struct equivalents of the extensions, not raw XML.

## Performance opportunities

None applies. Offer construction happens once per conference invite.

## Tests and fixtures

decision: port. Already listed in the source record's `tests_to_port`. Needs the config test harness plus a `CodecConfig` default fixture; see [[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt]].

## Open questions

none.
