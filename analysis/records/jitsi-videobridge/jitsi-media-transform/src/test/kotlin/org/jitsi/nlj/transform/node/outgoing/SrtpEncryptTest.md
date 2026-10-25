---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/SrtpEncryptTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/SrtpEncryptTest.kt
lang: kt
loc: 90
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

Acceptance test for SRTP/SRTCP encryption through the transformer nodes: encrypted output must match the `SrtpSample` golden bytes byte-for-byte.

## In the system

Drives `SrtpUtil.initializeTransformer` with the shared `SrtpSample` (profile, keying material, TLS role, cryptex=false) (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt]]).

## Behavior notes

1. `outgoingUnencryptedRtcpPacket` encrypts to exactly `expectedEncryptedRtcpPacket`, and the RTP sample likewise, compared with the buffer matchers (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/SrtpEncryptTest.kt:49-88).
2. A builder-created NACK (mediaSourceSsrc=123, missing seq 10..20 step 2) survives encryption with its RTCP packet type intact — the header is preserved and only auth/MKI bytes are appended (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/SrtpEncryptTest.kt:60-77).
3. Cryptex is explicitly not covered (TODO upstream) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/SrtpEncryptTest.kt:44).

## Rust design

Port as `crates/bridge::srtp::encrypt::tests` over the Rust SRTP context, sharing the `srtp/` fixtures with `SrtpDecryptTest`. The NACK round-trip becomes: build NACK via the Rust builder, encrypt, re-parse the header, assert packet type.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::srtp::encrypt::tests`. Fixtures needed: the same `analysis/fixtures/srtp/` set as the decrypt test (plaintext and expected-encrypted binaries for RTP and RTCP, keying material, profile, role). Risk medium: golden-byte crypto parity.

## Open questions

1. Same as SrtpDecryptTest: exact `SrtpSample` binary layout, resolved when building `analysis/fixtures/srtp/`. resolved: same golden bytes, now in analysis/fixtures/srtp/ (SrtpSample.kt extraction with provenance)
