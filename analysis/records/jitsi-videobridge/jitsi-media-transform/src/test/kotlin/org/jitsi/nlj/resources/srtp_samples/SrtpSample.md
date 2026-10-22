---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/srtp_samples/SrtpSample.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/srtp_samples/SrtpSample.kt
lang: kt
loc: 162
kind: test
priority: 2
target: bridge
subsystem: media.transport
status: done
decision: port  # this file IS the test
risk: high
requirements: [R-mx-001]
touchpoints: [SRTP, RTCP]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/srtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SrtpTransformerFactory.kt]]"
---

## Purpose

Self-contained SRTP/SRTCP golden-vector set: one keying material, one profile, and exact before/after bytes for all four directions (decrypt RTP/RTCP, encrypt RTP/RTCP). The doc comment states this intent (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/srtp_samples/SrtpSample.kt:26-34).

## In the system

Consumed by the SRTP transform node specs (`SrtpDecryptTest.kt`, `SrtpEncryptTest.kt`); a standalone fixture, not a spec.

## Behavior notes

1. Profile is AES-128-CM with HMAC-SHA-1: key 16, salt 14, auth key 20, tag 10 bytes for both RTP and RTCP; TLS role CLIENT (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/srtp_samples/SrtpSample.kt:37-57).
2. The 60-byte keying material at lines 46-55 splits into session keys during transformer init, matching libsrtp derivation (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/srtp_samples/SrtpSample.kt:46-55).
3. The SRTCP decrypt sample is a compound packet (SR + SDES); the decrypted output keeps both, SDES CNAME `LQLGL25Nv350Wz8rz` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/srtp_samples/SrtpSample.kt:86-113).
4. Encryption grows RTP by the 10-byte tag (60 to 68 bytes) and RTCP appends the encrypted-flags index plus tag (24 to 38 bytes) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/srtp_samples/SrtpSample.kt:115-160).

## Rust design

Extract all six byte arrays plus keying material into `analysis/fixtures/rtp/srtp/` as hex files, then port as `crates/bridge::srtp::tests` table tests: decrypt(in) == out and encrypt(out) == in for each pair. Risk high satisfied by these fixtures. Safe: wire-exact vectors, the strongest SRTP parity check we get for free.

## Performance opportunities

none applies — a fixture file.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

Port target: `crates/bridge::srtp::tests::srtp_sample`. Fixtures first: `fixtures/rtp/srtp/{keying_material,enc_rtp,dec_rtp,enc_rtcp,dec_rtcp,plain_rtp_out,enc_rtp_out,plain_rtcp_out,enc_rtcp_out}.hex`.

## Open questions

none
