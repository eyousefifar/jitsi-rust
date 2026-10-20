---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpConfig.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpConfig.kt
lang: kt
loc: 38
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: port
risk: low
requirements: [R-ar-010]
touchpoints: [SRTP]
rust_crates: [str0m, ring, config]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsServerImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpProfileInformation.kt]]"
---

## Purpose

Holds the three SRTP settings read from config: the early-discard bound, the protection-profile preference list, and the crypto factory class. It is the single place that maps config names to the values the DTLS and SRTP layers use (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpConfig.kt:23-37).

## In the system

`TlsClientImpl` and `TlsServerImpl` read `protectionProfiles` to build the DTLS `use_srtp` extension and pick the negotiated profile (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt:124-127, 105-120). `SrtpDecryptTransformer` reads `maxConsecutivePacketsDiscardedEarly` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt:231). `SrtpUtil`'s companion init reads `factoryClass` and installs it into the jitsi-srtp `Aes` factory (SrtpUtil.kt:31-33).

## Behavior notes

1. `maxConsecutivePacketsDiscardedEarly` comes from `jmt.srtp.max-consecutive-packets-discarded-early`. Default is `-1`, which means authenticate all packets (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpConfig.kt:25-27; jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:101-105).
2. `protectionProfiles` comes from `jmt.srtp.protection-profiles` as a list of names. Each name is converted with `getSrtpProtectionProfileFromName` at read time; an unknown name throws (SrtpConfig.kt:29-32).
3. Default profile order is `SRTP_AEAD_AES_128_GCM`, then `SRTP_AES128_CM_HMAC_SHA1_80` (reference.conf:106-112).
4. `factoryClass` is optional (`jmt.srtp.factory-class`). Default is `"OpenSSL"`, the native AES provider of the jitsi-srtp library; null lets the library pick (SrtpConfig.kt:34-36; reference.conf:114-123).

## Rust design

Port as a `SrtpConfig` struct loaded once at startup by the `config` crate (docs/07 section 3.2). Fields: `max_consecutive_packets_discarded_early: i32`, `protection_profiles: Vec<SrtpProfile>`, and no factory-class field.

Two changes are safe. First, the profile list becomes parsed enum values, so an invalid name fails at config load instead of first use. Second, `factory-class` is dropped: it selects a JVM crypto provider for jitsi-srtp (SrtpUtil.kt:31-33). The Rust port uses `ring`/`aws-lc` AES-NI through str0m, which makes the provider choice moot (docs/10 section 2 S5, R-ar-010).

## Performance opportunities

None applies. This file runs once at startup and never touches the packet path (checklist docs/10-performance-playbook.md#5 item 1: zero per-packet allocations, reads only).

## Tests and fixtures

No upstream unit test targets this file. Its values are exercised through `DtlsTest` profile negotiation and the transformers. The port covers it with a config-load test asserting the defaults of facts 1 to 3. That is the written reason for an empty `tests_to_port` (docs/11 section 3.1 rule 2).

## Open questions

none
