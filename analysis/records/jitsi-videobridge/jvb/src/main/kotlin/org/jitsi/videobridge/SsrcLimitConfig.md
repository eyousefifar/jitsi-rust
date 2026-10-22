---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcLimitConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/SsrcLimitConfig.kt
lang: kt
kind: source
loc: 34
priority: 1
target: bridge
subsystem: control.config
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
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcLimitConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
---

## Purpose

Holds the per-endpoint SSRC remapping limits: `videobridge.ssrc-limit.video` and `videobridge.ssrc-limit.audio`. These size the `VideoSsrcCache` and `AudioSsrcCache` LRU maps of every endpoint.

## In the system

`Endpoint` reads both values once at construction: `VideoSsrcCache(SsrcLimitConfig.config.maxVideoSsrcs, ...)` and `AudioSsrcCache(SsrcLimitConfig.config.maxAudioSsrcs, ...)` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:385, 390). The values bound how many remote sources one endpoint can receive with rewritten SSRCs; beyond that the cache remaps the least recently used slot (SsrcCache.kt:360-371).

## Behavior notes

1. `maxVideoSsrcs` reads `videobridge.ssrc-limit.video`, default 50 (SsrcLimitConfig.kt:22-24; reference.conf:439-442).
2. `maxAudioSsrcs` reads `videobridge.ssrc-limit.audio`, default 50 (SsrcLimitConfig.kt:26-28; reference.conf:443-445).
3. Unlike the companion-object configs, this class instantiates one instance in `companion object.config` and reads the delegates lazily on that instance (SsrcLimitConfig.kt:30-33). The values are still read once per process.

## Rust design

One `SsrcLimitConfig { max_video_ssrcs: u32, max_audio_ssrcs: u32 }` struct, loaded at startup into the shared config `Arc` next to the other `*Config` structs. Keep the key names and defaults so existing deployments port unchanged. The `SsrcCache` port takes these as constructor parameters, so the dependency is explicit and testable with small values.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Two constants read at startup. No data path (docs/10-performance-playbook.md#5) |

## Tests and fixtures

No upstream test targets this file (worklist has no `test_of` entry for it; unverified beyond the worklist). The port test asserts both defaults. No fixture. `decision: port` with `tests_to_port` empty per docs/11 section 3.1 rule 2: the file is two constant reads.

## Open questions

- None.
