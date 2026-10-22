---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/SsrcCacheTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/SsrcCacheTest.kt
lang: kt
loc: 162
kind: test
priority: 2
target: bridge
subsystem: media.audio
status: done
decision: port
risk: medium
requirements: []
touchpoints: [RTP, "audio-sources-map"]
rust_crates: [rand]
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/SsrcCacheTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt]]"
---

## Purpose

Property-style test of `AudioSsrcCache` RTP rewriting: bounded slot pool, recency-based eviction, and stable mid assignment when mid demux is enabled.

## In the system

Drives `AudioSsrcCache.rewriteRtp` with a seeded `Random` and 200 `PacketGenerator` streams through a `PacketChecker` that validates every rewritten packet. Consumes the `AudioSourcesMap` bridge message on a fake endpoint.

## Behavior notes

1. With limit 50, a 100000-iteration schedule where the top-10 streams send and a random stream is promoted to head keeps the checker's live stream set at or below the limit (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/SsrcCacheTest.kt:57-77).
2. With `midDemux = true` and pool size 2, each accepted source gets a stable mid slot; the third source remaps the least-recently-used slot (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/SsrcCacheTest.kt:79-101).
3. Every slot assignment is announced to the endpoint as an `AudioSourcesMap` message with exactly one `mappedSources` entry (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/SsrcCacheTest.kt:88-94).
4. The random seed is `System.currentTimeMillis()` and printed on failure — the port must log its seed the same way for reproducibility (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/SsrcCacheTest.kt:45).

## Rust design

Port as `crates/bridge/tests/ssrc_cache_test.rs` using `rand` with a stored seed. Port `PacketGenerator`/`PacketChecker` as fixture builders; assert the mid strings ("a0", ...) and eviction order.

## Performance opportunities

none applies — correctness test for a rewrite path; throughput is covered by the perf playbook elsewhere.

## Tests and fixtures

Port fully; needs `rtp/` fixtures only insofar as PacketGenerator synthesizes packets itself (no external files).

## Open questions

none
