---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/SrtpDecryptTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/SrtpDecryptTest.kt
lang: kt
loc: 120
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [SRTP, SRTCP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["srtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt]]"
---
## Purpose

Acceptance test for SRTP/SRTCP decryption through the transformer nodes, plus the per-SSRC context-cache policy on authentication failure.

## In the system

Drives `SrtpUtil.initializeTransformer` with the shared `SrtpSample` fixtures (profile, keying material, TLS role, cryptex=false) (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt]]).

## Behavior notes

1. Golden-byte decryption: `SrtpSample.incomingEncryptedRtcpPacket` decrypts to `expectedDecryptedRtcpPacket`, and the RTP sample likewise, compared with the buffer matchers (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/SrtpDecryptTest.kt:45-65).
2. Five RTP packets with a corrupted auth tag (last byte incremented) all fail, and `numCachedContexts` stays 0: no context is cached for an SSRC that never authenticates (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/SrtpDecryptTest.kt:70-79).
3. The first successful decryption caches exactly one context; SRTCP failures behave the same (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/SrtpDecryptTest.kt:81-111).
4. The LRU cap of the context map is deliberately untested here, since a single-key sample cannot drive eviction (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/SrtpDecryptTest.kt:67-69).

## Rust design

Port as `crates/bridge::srtp::decrypt::tests` over the Rust SRTP context. Requires the `SrtpSample` port first: `srtp/` fixtures holding the encrypted/expected packet binaries, keying material, profile, and role.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::srtp::decrypt::tests`. Fixtures needed: port `resources/srtp_samples/SrtpSample` into `analysis/fixtures/srtp/` (encrypted and expected plain bytes for RTP and RTCP, keying material, profile, role). Risk medium: wire-crypto parity depends on these goldens.

## Open questions

1. Where `SrtpSample`'s binary data lives and how to reproduce it. Resolve by reading `jitsi-media-transform/src/main/resources` (or the class's sibling files) when building `analysis/fixtures/srtp/`. resolved: SrtpSample.kt golden bytes live at jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/srtp_samples/ and are now extracted to analysis/fixtures/srtp/ (and rtp/srtp/) with provenance
