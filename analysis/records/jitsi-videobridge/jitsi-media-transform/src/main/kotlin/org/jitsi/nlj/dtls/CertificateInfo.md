---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/CertificateInfo.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/CertificateInfo.kt
lang: kt
loc: 34
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: replace
risk: medium
requirements: [R-ar-010]
touchpoints: [DTLS-SRTP fingerprints]
rust_crates: [str0m, rcgen, ring]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsServerImpl.kt]]"
---

## Purpose

Immutable value holder for the bridge's DTLS certificate. It bundles the key pair, the BouncyCastle TLS certificate, the fingerprint hash function, the computed fingerprint, and the creation time. The creation time drives certificate rotation.

## In the system

Only `DtlsUtils.generateCertificateInfo` constructs it (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsUtils.kt:62-79). `DtlsStack` snapshots one instance per stack at construction and keeps one process-wide instance with a 24-hour refresh in its companion (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt:60-64, 286-295). `TlsClientImpl` and `TlsServerImpl` read the key pair and certificate to build handshake credentials (TlsClientImpl.kt:81-96; TlsServerImpl.kt:99-111). The `localFingerprint` value is what `DtlsTransport.describe` puts into the Jingle `fingerprint` element signaled to peers (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt:210-211).

## Behavior notes

1. Fields: `keyPair`, `certificate` (BouncyCastle `org.bouncycastle.tls.Certificate`), `localFingerprintHashFunction`, `localFingerprint`, `creationTimestampMs` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/CertificateInfo.kt:28-34).
2. It is a `data class`; no methods, no logic (CertificateInfo.kt:28-34).

## Rust design

`decision: replace` because the BouncyCastle certificate type disappears with the str0m/ring swap (docs/07-rust-port-architecture.md#3.2). The struct survives in spirit as one `CertBundle` in `bridge::transport::dtls`: an `rcgen`-generated self-signed ECDSA P-256 certificate, its ring-computed SHA-256 fingerprint formatted as uppercase colon hex (see the DtlsUtils record), and `created_at: Instant` for the same 24-hour rotation. `str0m` accepts a certificate plus key at DTLS setup; the fingerprint string still feeds Colibri2/Jingle transport signaling, so the format must not change.

## Performance opportunities

None applies. This is construction-time state, not per-packet work (docs/10-performance-playbook.md#5 items 1-4: no allocation, copy, lock, or syscall on any data path).

## Tests and fixtures

No dedicated upstream test. `tests_to_port` is empty because coverage comes from `DtlsTest`, which exercises certificate generation, fingerprint matching, and full handshakes in both roles (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:38-118). Port that test per the DtlsStack record.

## Open questions

none
