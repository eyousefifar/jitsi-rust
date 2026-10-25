---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt
lang: kt
loc: 170
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: replace
risk: high
requirements: [R-ar-010]
touchpoints: [DTLS-SRTP fingerprints, SRTP]
rust_crates: [str0m, ring]
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt"]
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsClient.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/CertificateInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpProfileInformation.kt]]"
---
## Purpose

The BouncyCastle DTLS client policy for the bridge: which protocol version, cipher suites, and extensions to offer, how to answer the server's certificate request, how to pick the SRTP protection profile, and how to export the SRTP keying material when the handshake completes.

## In the system

Constructed by `DtlsClient`, which runs it through `DTLSClientProtocol.connect` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsClient.kt:39, 45). It reads suites and timeout from `DtlsConfig` and the profile list from `SrtpConfig` (TlsClientImpl.kt:130, 132; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpConfig.kt:29-32). The exported `srtpKeyingMaterial` and `chosenSrtpProtectionProfile` flow to the `handshakeComplete` event and arm SRTP (DtlsClient.kt:47-52; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt:140-170).

## Behavior notes

1. Protocol version offered: DTLS 1.2 only (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt:163).
2. Cipher suites come from config: ECDSA-ECDH-AES128-GCM, RSA-AES128-GCM, ECDSA/RSA-CHACHA20-POLY1305, DHE-RSA-AES128-GCM (TlsClientImpl.kt:130; jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:51-61).
3. ClientHello extensions: it adds the `use_srtp` extension carrying the full `SrtpConfig.protectionProfiles` list with an empty MKI, plus a `renegotiation_info` extension (TlsClientImpl.kt:105-120). Default profile order is `SRTP_AEAD_AES_128_GCM`, then `SRTP_AES128_CM_HMAC_SHA1_80` (reference.conf:106-112).
4. Profile selection takes the first entry of the local list that appears in the server's list — bridge preference wins, not server preference (TlsClientImpl.kt:122-128; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsUtils.kt:85-92).
5. Client certificate: a lazily built ECDSA-SHA256 signer over the stack certificate, offered only when the server requests one (TlsClientImpl.kt:78-97).
6. The remote certificate is handed to the stack's verifier before the handshake can complete (TlsClientImpl.kt:99-101; DtlsStack.kt:208-216).
7. On completion it logs the negotiated version and exports keying material with the `EXTRACTOR-dtls_srtp` label; length is `2 * (cipherKeyLength + cipherSaltLength)` of the chosen profile (TlsClientImpl.kt:134-161). Split order downstream is client key, server key, client salt, server salt (SrtpUtil.kt:147-170).
8. DTLS session resumption: the last session is cached and offered on the next handshake via `getSessionToResume`; resume vs establish is only logged, both succeed (TlsClientImpl.kt:62, 74, 137-153).
9. Handshake deadline is the configured timeout in milliseconds (TlsClientImpl.kt:132).
10. Alerts: raised/received alerts are logged; `close_notify` is downgraded to debug/info (TlsClientImpl.kt:165-169; DtlsUtils.kt:292-323).

## Rust design

`decision: replace` because str0m/ring run the handshake (docs/07-rust-port-architecture.md#3.1, #3.2); no BouncyCastle callback surface is ported. The record is the acceptance checklist for the str0m configuration:

- Offer DTLS 1.2 only at parity start; verify str0m does not silently offer 1.3 (fact 1). DTLS 1.3 clients must still interoperate with a 1.2-preferring bridge. str0m's `Config` defaults to `DtlsVersion::Dtls12` and switches only on explicit `set_dtls_version` (reference/str0m/src/config.rs:779, 899; reference/str0m/crates/proto/src/crypto/provider.rs:121-129), so the port stays at 1.2 unless it opts in.
- Enable the fact-2 suite set. The bridge certificate is ECDSA P-256 (see the DtlsUtils record), so the ECDSA suites must stay first.
- str0m must send `use_srtp` with the fact-3 profile list and empty MKI, and select by bridge-preference order (fact 4). If str0m picks by peer order instead, selection diverges from upstream when both sides list GCM and SHA1_80 in different orders.
- The `dtls_srtp` exporter output of length `2*(key+salt)` with the fact-7 split must feed the SRTP context factories; str0m exposes the keying material, so this is wiring, not logic.
- Keep the last-session cache semantics or verify str0m handles session tickets per its own policy; resumption is an optimization, not a wire requirement (fact 8).
- The handshake timeout from `DtlsConfig` bounds the whole exchange (fact 9).

## Performance opportunities

None applies. Handshake-time code, once per endpoint; no steady-state packet work (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port `DtlsTest` in-memory loopback (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:38-110). Add a `dtls/` fixture holding a captured handshake pcap between a stock Chrome client (DTLS client role) and the bridge, so the use_srtp extension bytes and suite list can be diffed against what str0m emits.

## Open questions

- Does str0m apply local or peer preference order when choosing the SRTP protection profile? Resolve by reading the str0m DTLS code in `reference/str0m` during M2 wiring; if peer order, override locally.
