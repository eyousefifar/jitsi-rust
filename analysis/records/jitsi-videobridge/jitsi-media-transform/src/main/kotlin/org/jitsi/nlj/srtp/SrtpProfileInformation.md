---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpProfileInformation.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpProfileInformation.kt
lang: kt
loc: 26
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: adapt
risk: low
requirements: [R-ar-010]
touchpoints: [SRTP]
rust_crates: [str0m, ring]
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsServerImpl.kt]]"
---

## Purpose

One data class with the key and tag lengths of one SRTP protection profile: cipher key length, cipher salt length, cipher and auth algorithm selectors, auth key length, and the RTCP and RTP auth tag lengths (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpProfileInformation.kt:18-26). It carries one row of the profile table from `SrtpUtil` to the DTLS and transformer layers.

## In the system

`SrtpUtil.getSrtpProfileInformationFromSrtpProtectionProfile` is the only producer (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt:63-138). Consumers are the DTLS policy classes, which use `cipherKeyLength` and `cipherSaltLength` to size the exported keying material (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt:134-161), and `Transceiver.setSrtpInformation`, which logs it before building transformers (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:296-317).

## Behavior notes

1. All seven fields are plain `Int` bytes or jitsi-srtp algorithm constants; the class holds no behavior (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpProfileInformation.kt:18-26).
2. The two tag lengths differ per direction for the SHA1 profiles: RTP tag 4 or 10 bytes, RTCP tag always 10 bytes (SrtpUtil.kt:65-111). AEAD profiles use a 16-byte tag on both (SrtpUtil.kt:113-135).

## Rust design

Adapt, not port: replace the struct with a `SrtpProfile` enum whose variants (`Aes128CmSha1_80`, `Aes128CmSha1_32`, `NullSha1_80`, `NullSha1_32`, `AeadAes128Gcm`, `AeadAes256Gcm`) carry the lengths as associated constants. A struct of loose ints invites mixing key and salt lengths; an enum makes the profile table exhaustive and the jitsi-srtp algorithm selectors (`SrtpPolicy.AESCM_ENCRYPTION` and friends, SrtpUtil.kt:69-70) disappear with the library swap. This is safe: every consumer reads only the lengths (fact 2, TlsClientImpl.kt:134-161). str0m's `SrtpProfile` type covers the same set (docs/07 section 3.1, R-ar-010).

## Performance opportunities

None applies. The type exists at setup time only; it is never on the packet path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port `DtlsTest`, which negotiates real profiles end to end; the enum's length constants are asserted in a table-driven unit test derived from `SrtpUtil` facts (SrtpUtil.kt:63-138). No wire fixture needed.

## Open questions

none
