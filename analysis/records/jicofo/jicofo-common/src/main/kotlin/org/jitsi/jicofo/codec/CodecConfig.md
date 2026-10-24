---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt
lang: kt
loc: 183
kind: source
priority: 2
target: focus
subsystem: focus.jingle.codec
status: done
decision: port
risk: medium
requirements: [R-fc-004]
touchpoints: ["Jingle (XEP-0166)", "RTP over Jingle (XEP-0167)"]
rust_crates: [config, serde]
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt", "jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/OfferOptions.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt]]"
---
## Purpose

Typed config for every codec, RTX pairing, and RTP header extension the focus offers, plus the enabled/pt gate each offer entry checks (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt). It is the source of every payload-type number and extension ID jicofo signals.

## In the system

`Config.config` is a singleton (CodecConfig.kt:116-182). Sole production consumer is `CodecUtil` (same package; see [jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt]); `JingleOfferFactory` reads `extmapAllowMixed` directly (jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java:139-141, 159-161).

## Behavior notes

1. The enable gate is `enabled && pt > 0`; `enabled()` returns that conjunction and `pt()` throws `IllegalStateException("$name is not enabled.")` otherwise (CodecConfig.kt:33-36). A configured pt of 0 silently disables the codec.
2. `RtxCodecConfig` adds `rtx-pt` with the same gate shape: `rtxEnabled() = enabled() && rtxPt > 0`, and `rtxPt()` throws when off (CodecConfig.kt:41-50).
3. Video codecs (av1, vp8, vp9, h264) use `RtxCodecConfigWithLegacy`: legacy keys `org.jitsi.jicofo.ENABLE_<NAME>`, `<NAME>_PT`, `<NAME>_RTX_PT` under `LEGACY_BASE = "org.jitsi.jicofo"` (CodecConfig.kt:52-75, 118-127, 178), with new keys `jicofo.codec.video.<name>.{enabled,pt,rtx-pt}`. Legacy is tried first (order in the config blocks).
4. `enableRemb` defaults false on the base class; only the legacy-backed video configs override it, reading `jicofo.codec.video.<name>.enable-remb` from new config only (CodecConfig.kt:38, 72-74).
5. `OpusConfig` adds `minptime`, `use-inband-fec`, and a nested `red` CodecConfig at `jicofo.codec.audio.opus.red` (CodecConfig.kt:77-92).
6. `RtpExtensionConfig` is `enabled` + `id`; the legacy variant takes only a legacy enabled flag name (e.g. `org.jitsi.jicofo.ENABLE_TOF`) and reads `id` from new config (CodecConfig.kt:94-114). Instances: audio-level, av1-dependency-descriptor, video-layers-allocation, tof, abs-send-time, rid, tcc, mid, video-content-type, framemarking (CodecConfig.kt:136-172).
7. `extmapAllowMixed` reads `jicofo.codec.rtp-extensions.extmap-allow-mixed` (CodecConfig.kt:173-175).
8. `telephone-event` is a plain `CodecConfig` at `jicofo.codec.audio.telephone-event` (CodecConfig.kt:133).

## Rust design

One deserialized `CodecConfig` struct in `crates/focus` (docs/07 `config` crate): `codecs: { video: {av1, vp8, vp9, h264}: RtxCodec {enabled, pt, rtx_pt, enable_remb}, audio: {opus: {..., red}, telephone_event} }`, `rtp_extensions: map<name, {enabled, id}>`, `extmap_allow_mixed: bool`. Keep the gate semantics of fact 1 as a method `enabled()` on the struct. Precedence: upstream new-config keys are the source of truth; legacy keys (fact 3) go through the same legacy-mapping table as the JicofoConfig record. `pt()` failures become `Result`/typed errors at offer-build time, not panics.

## Performance opportunities

none applies. Config parses once at startup; offer building reads immutable values (checklist item 5, docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the `CodecUtilTest.kt` cases that pin this file: per-codec default enabled, per-codec disable via `jicofo.codec.video.vp8.enabled=false`, pt override via `vp8.pt=123` (CodecUtilTest.kt:33-63 in the upstream test). Legacy-key behavior has no upstream test; cover the mapping table with a Rust unit test. No wire fixtures.

## Open questions

1. The shipped defaults for each pt/id/enable-remb live in `jicofo-common/src/main/resources/reference.conf` (not read here). Resolve before writing the Rust default set; the JingleOfferFactory record's open question 1 names the same file. resolved: defaults enumerated in jicofo-common/src/main/resources/reference.conf:5-101 (av1 pt 41 / rtx-pt 42 / enable-remb true; opus pt 111 minptime 10 use-inband-fec true; rtp-extensions audio-level id 1, extmap-allow-mixed true, ...)
