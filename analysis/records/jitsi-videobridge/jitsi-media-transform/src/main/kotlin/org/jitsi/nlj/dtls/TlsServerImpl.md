---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsServerImpl.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsServerImpl.kt
lang: kt
loc: 168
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsServer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/CertificateInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpProfileInformation.kt]]"
---
## Purpose

The BouncyCastle DTLS server policy for the bridge: same knob set as the client policy (version, suites, timeout, use_srtp) plus server-specific credentials, an optional client-certificate request, and an extended-master-secret workaround for exporting SRTP keying material.

## In the system

Constructed by `DtlsServer`, which runs it through `DTLSServerProtocol.accept` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsServer.kt:39, 45). This is the bridge's default posture: clients signal `setup=actpass`, so the bridge answers as DTLS server unless signaling says otherwise (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt:204-209; docs/02-media-plane.md#3.2 item 1).

## Behavior notes

1. Protocol version: DTLS 1.2 only (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsServerImpl.kt:167).
2. Cipher suites come from `DtlsConfig`, same list as the client (TlsServerImpl.kt:97).
3. The server reads the client's `use_srtp` list and picks the first entry of the local `SrtpConfig.protectionProfiles` list present there — bridge preference order on both roles (TlsServerImpl.kt:89-95; DtlsUtils.kt:85-92; jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:106-112).
4. The server's ServerHello `use_srtp` extension carries only the single chosen profile with an empty MKI (TlsServerImpl.kt:76-87).
5. Credentials: ECDSA-SHA256 signer for the ECDSA suites built from the stack certificate; an RSA decryptor is supplied but no RSA certificate exists, so it is effectively unused (TlsServerImpl.kt:99-111; see the DtlsUtils record for the EC P-256 certificate).
6. The server requests an optional client certificate restricted to `ecdsa_sign` with SHA256-ECDSA signatures (TlsServerImpl.kt:113-117). When one arrives, `notifyClientCertificate` forwards it to the stack's fingerprint verifier; verification failure aborts the handshake (TlsServerImpl.kt:157-159; DtlsStack.kt:208-216).
7. Session resumption: one cached session is offered for any session ID, ignoring the ID mapping (TlsServerImpl.kt:70-74, 124-135).
8. Handshake deadline is the configured timeout (TlsServerImpl.kt:119).
9. Keying material export has two paths. Without extended master secret, BouncyCastle refuses `context.exportKeyingMaterial`, so the code exports session parameters and calls the custom `DtlsUtils.exportKeyingMaterial` with that master secret. With extended master secret, it uses the normal context exporter. Both use the `EXTRACTOR-dtls_srtp` label and length `2 * (cipherKeyLength + cipherSaltLength)` (TlsServerImpl.kt:136-155; DtlsUtils.kt:247-286).
10. Split order downstream is client key, server key, client salt, server salt (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt:147-170).
11. Alert logging matches the client policy (TlsServerImpl.kt:161-165; DtlsUtils.kt:292-323).

## Rust design

`decision: replace` because str0m/ring run the handshake (docs/07-rust-port-architecture.md#3.1). This record is the acceptance checklist for the server side of the str0m swap:

- DTLS 1.2 server, fact-2 suites, `use_srtp` answer limited to one profile, selection by bridge-preference order (facts 1-4). If str0m answers with the full list instead of one profile, verify stock clients accept it; RFC 5764 allows one profile in the server answer, so keep one.
- Client-certificate request is how the bridge obtains the peer certificate for fingerprint verification (fact 6). str0m must surface the peer certificate regardless of whether it requests one; if it verifies fingerprints itself, keep the RFC 8122 hash-preference semantics from the DtlsUtils record.
- The EMS two-path export (fact 9) exists only to work around a BouncyCastle limitation: str0m receives the SRTP keys as `dimpl::KeyingMaterial` rather than through a TLS exporter (reference/str0m/crates/proto/src/crypto/mod.rs:18), so there are no exporter bytes to reproduce; the Rust port re-derives client/server key/salt splits from that material (fact 10). `unverified` whether dimpl negotiates EMS with non-EMS peers — blocker: dimpl 0.7.4 source is not cloned under `reference/`; cover both peers in the M2 DTLS spike.
- Keying material split and role wiring follow fact 10; see the SrtpUtil record for the context factories.

## Performance opportunities

None applies. Handshake-time policy, once per endpoint (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port `DtlsTest` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:38-110), which exercises the server path against an in-memory client. Extend the `dtls/` fixture set with a handshake trace where the client does not send a certificate; stock Jitsi clients never send one, yet fingerprints must still verify from the server's own ClientHello/Certificate flight. `unverified` which flight carries the client cert in the no-cert case — blocker: needs a Chrome-vs-bridge DTLS capture added to `analysis/fixtures/dtls/`; none exists yet.

## Open questions

- Do stock libwebrtc clients negotiate extended master secret for DTLS? Resolves which export path fact 9 exercises in production; check a Chrome-bridge pcap in the `dtls/` fixture.
