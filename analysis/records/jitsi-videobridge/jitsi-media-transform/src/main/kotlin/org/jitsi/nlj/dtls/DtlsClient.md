---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsClient.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsClient.kt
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/CertificateInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
---

## Purpose

The client half of the DTLS role. It runs BouncyCastle's `DTLSClientProtocol.connect` against a `TlsClientImpl` and the stack's datagram transport, blocks until the handshake finishes, then reports the negotiated SRTP profile, role, and keying material.

## In the system

`DtlsStack.actAsClient` builds one when the peer signals `setup=passive`; `DtlsStack.start` calls `start()`/`connect()` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt:146-163, 181-184; jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt:171-175). The handshake-complete callback forwards `(chosenSrtpProtectionProfile, TlsRole.CLIENT, srtpKeyingMaterial)` into the stack's event handler, which `DtlsTransport` uses to arm SRTP (DtlsStack.kt:152-159; DtlsTransport.kt:126-135).

## Behavior notes

1. `connect` is synchronous: `DTLSClientProtocol.connect(tlsClient, datagramTransport)` returns only when the handshake completes, and the callback fires before the caller resumes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsClient.kt:43-52).
2. The client sends the initial ClientHello; retransmission timing is BouncyCastle-internal and bounded by `getHandshakeTimeoutMillis` (DtlsClient.kt:35; TlsClientImpl.kt:132). `unverified` for the retransmit schedule itself.
3. Any exception aborts the connection, is logged at error level, and propagates (DtlsClient.kt:53-56).

## Rust design

`decision: replace` because str0m runs the DTLS client handshake internally (docs/07-rust-port-architecture.md#3.1); no port of `DTLSClientProtocol` happens. What must survive the swap: the bridge becomes DTLS client exactly when the peer's signaled `setup` is `passive` (see the DtlsStack record), the use_srtp offer carries the configured profile list (see TlsClientImpl), and on completion the same `(profile, DtlsRole::Client, keying_material)` event reaches the SRTP layer with the same key/salt split (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt:147-170). In `bridge::transport::dtls`, client mode becomes `str0m`'s `DtlsSetup::Active`-equivalent configuration driven by the endpoint task; no thread blocks.

## Performance opportunities

None applies directly; the handshake is once per endpoint. The design keeps it off the packet path entirely (docs/10-performance-playbook.md#5 items 1-4).

## Tests and fixtures

Covered by `DtlsTest`, which wires a client stack to a server stack in-memory and asserts both handshakes complete and application data flows both ways (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:38-110). The Rust equivalent drives two str0m DTLS endpoints through an in-memory datagram pump.

## Open questions

none
