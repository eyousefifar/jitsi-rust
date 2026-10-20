---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsConfig.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsConfig.kt
lang: kt
loc: 76
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: adapt
risk: low
requirements: [R-ar-010]
touchpoints: [DTLS-SRTP fingerprints]
rust_crates: [config, str0m]
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsServerImpl.kt]]"
---

## Purpose

Typed, validated configuration for the DTLS stack: handshake timeout, cipher suites, the local fingerprint hash function, and the accepted remote fingerprint hash functions. All values come from `jmt.dtls.*` properties with defaults in `reference.conf`.

## In the system

`TlsClientImpl` and `TlsServerImpl` read `cipherSuites` and `handshakeTimeout` on every handshake (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt:130-132; TlsServerImpl.kt:97-119). `DtlsUtils.generateCertificateInfo` reads `localFingerprintHashFunction` when minting a certificate and `acceptedFingerprintHashFunctions` when verifying remote ones (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsUtils.kt:66, 187). This is the whole config surface for docs/02-media-plane.md#3.2 items 2-3.

## Behavior notes

1. Properties and defaults: `handshake-timeout = 30 seconds`; cipher suites `TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256`, `TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256`, `TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256`, `TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256`, `TLS_DHE_RSA_WITH_AES_128_GCM_SHA256`; `local-fingerprint-hash-function = sha-256`; `accepted-fingerprint-hash-functions = [sha-512, sha-384, sha-256]` in decreasing strength order (jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:47-66).
2. The cipher-suite list must be non-empty and every name must be a BouncyCastle `CipherSuite` constant; anything else fails config lookup (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsConfig.kt:30-38, 72-76).
3. Hash functions are validated against the digest algorithm registry; `MD5` and `MD2` are rejected outright (DtlsConfig.kt:62-70).
4. Hash function strings are lowercased on retrieval; input capitalization is irrelevant (DtlsConfig.kt:69).
5. The accepted list must be non-empty (DtlsConfig.kt:46-55).
6. Handshake timeout reaches BouncyCastle as a plain millisecond value via `getHandshakeTimeoutMillis` (DtlsConfig.kt:26-28; TlsClientImpl.kt:132). The timeout is a total handshake deadline; DTLS record retransmission inside it is BouncyCastle-internal. `unverified` — BC internals are outside this repo.

## Rust design

Port as a `DtlsConfig` struct in `bridge::transport` loaded once at startup via the `config` crate (docs/07-rust-port-architecture.md#3.2). Keep the four knobs and the defaults. Change only the cipher-suite vocabulary: map each IANA name to the equivalent suite offered by the str0m/rustls DTLS setup, and fail startup on unknown names, matching fact 2's fail-closed behavior. Keep `sha-256` for the local fingerprint and the `[sha-512, sha-384, sha-256]` accept order exactly — they are wire-facing (XEP-0320 `fingerprint` elements). The 30-second handshake deadline becomes the endpoint's DTLS setup timeout when driving str0m's sans-IO handshake.

## Performance opportunities

None applies. Config is read at startup and at handshake time only; no packet path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port `DtlsConfigTest` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsConfigTest.kt:25-122): valid suites, invalid name, empty list, wrong type, hash-function validation with mixed capitalization, forbidden MD5, and empty accepted list. In Rust these become unit tests on the config loader with overridden TOML.

## Open questions

none
