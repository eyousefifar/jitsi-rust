---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsServer.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsServer.kt
lang: kt
loc: 58
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: replace
risk: medium
requirements: [R-ar-010]
touchpoints: [DTLS-SRTP fingerprints, SRTP]
rust_crates: [str0m, ring]
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsRole.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsServerImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/CertificateInfo.kt]]"
---

## Purpose

The server half of the DTLS role. It runs BouncyCastle's `DTLSServerProtocol.accept` against a `TlsServerImpl`, waits for an incoming ClientHello, completes the handshake, and reports the negotiated SRTP profile, role, and keying material.

## In the system

`DtlsStack.actAsServer` builds one when the peer signals `setup=active`; `DtlsStack.start` calls `start()`/`accept()` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt:128-144, 181-184; jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt:164-170). The completion callback delivers `(chosenSrtpProtectionProfile, TlsRole.SERVER, srtpKeyingMaterial)` (DtlsStack.kt:133-140). This is the default bridge role because clients advertise `actpass` and the bridge answers `passive` until it has a role (DtlsTransport.kt:204-209).

## Behavior notes

1. `accept` is synchronous and returns the negotiated transport; the callback fires before the caller resumes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsServer.kt:43-52).
2. The server waits for the client's flight; the overall wait is bounded by `getHandshakeTimeoutMillis` (DtlsServer.kt:35; TlsServerImpl.kt:119). Retransmission inside the window is BouncyCastle-internal. `unverified`
3. Any throwable aborts, is logged at error level, and propagates (DtlsServer.kt:53-56).

## Rust design

`decision: replace` because str0m runs the DTLS server handshake internally (docs/07-rust-port-architecture.md#3.1). What must survive: the bridge becomes DTLS server exactly when the peer signals `setup=active` (docs/02-media-plane.md#3.2 item 1; DtlsTransport.kt:164-170), and the completion event carries the server-role keying material with the same client/server key-salt ordering (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt:147-170). The server-side EMS workaround in `TlsServerImpl` disappears if the chosen Rust stack always honors the RFC 5764 exporter; that must be verified against str0m behavior (see the TlsServerImpl record).

## Performance opportunities

None applies directly; once per endpoint, off the packet path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Covered by `DtlsTest`, which runs a full server-accept against an in-memory client (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:38-110). The Rust test mirrors it with two str0m endpoints.

## Open questions

none
