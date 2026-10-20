---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsUtils.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsUtils.kt
lang: kt
loc: 323
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: adapt
risk: high
requirements: [R-ar-010]
touchpoints: [DTLS-SRTP fingerprints, SRTP]
rust_crates: [str0m, rcgen, ring]
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt"]
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/CertificateInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsServerImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
---

## Purpose

Static helpers for the DTLS stack: self-signed certificate generation, SRTP protection-profile selection, RFC 8122 fingerprint verification, fingerprint formatting, a custom DTLS keying-material exporter, and alert logging helpers.

## In the system

`DtlsStack`'s companion calls `generateCertificateInfo` at startup and every 24 hours (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt:287-295), and its verification hook calls `verifyAndValidateCertificate` per handshake (DtlsStack.kt:208-216). Both TLS policy classes call `chooseSrtpProtectionProfile` when they read the peer's use_srtp extension (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt:122-128; TlsServerImpl.kt:89-95), and `TlsServerImpl` calls the custom exporter on non-EMS connections (TlsServerImpl.kt:138-147). The module-level `BC_TLS_CRYPTO` is the shared crypto instance for both policies (DtlsUtils.kt:48-49).

## Behavior notes

Certificate generation:

1. `generateCertificateInfo` builds an EC P-256 key pair, self-signs an X.509 certificate, computes the local fingerprint with the configured hash function, and stamps the creation time (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsUtils.kt:62-79).
2. The certificate is valid from one day ago until seven days ahead; the serial number is the current time in milliseconds (DtlsUtils.kt:99-116).
3. Signature algorithm is SHA256withECDSA over the secp256r1 curve, per the rtcweb-security-arch MUST (DtlsUtils.kt:113, 119-135).
4. Subject and issuer CN is the literal string `TODO-APP-NAME TODO-APP-VERSION` (DtlsUtils.kt:63, 140-145).

Profile selection:

5. `chooseSrtpProtectionProfile` returns the first entry of our list that the peer also lists; no overlap is a `DtlsException` (DtlsUtils.kt:81-92).

Fingerprint verification (RFC 8122):

6. Every certificate in the peer's chain is checked, not just the first (DtlsUtils.kt:159-166).
7. For each certificate: walk the accepted hash functions in configured order (sha-512, sha-384, sha-256 by default); skip functions for which the peer signaled no fingerprints; for the first function with fingerprints, compute the certificate fingerprint and require an exact string match against one of them; mismatch aborts (DtlsUtils.kt:178-205). If no accepted function had fingerprints at all, that is also a failure (DtlsUtils.kt:200-205).
8. Fingerprints are computed over the DER encoding of the certificate (DtlsUtils.kt:211-221).
9. Formatting is uppercase hex octets joined by colons, for example `AA:BB:...` (DtlsUtils.kt:223-241). Comparison is exact string equality, so case and separator normalization never happens on our side (DtlsUtils.kt:192).

Keying material export:

10. The custom exporter builds the seed as clientRandom || serverRandom, optionally followed by a 2-byte length and context value, then runs the standard TLS PRF with the given master secret and label, and returns the requested length (DtlsUtils.kt:243-286). It exists so the server can export on non-EMS connections (TlsServerImpl.kt:138-147).

Alert logging:

11. `close_notify` raised or received logs at debug/info; every other alert logs with the current stack trace (raised) or at error level (received) (DtlsUtils.kt:292-323).

## Rust design

`decision: adapt`: certificate generation and the exporter are replaced by crates; the verification and selection semantics are ported by hand because they are wire contracts.

- Generation: `rcgen` mints the self-signed ECDSA P-256 certificate with the fact-2 validity window and the fact-4-style CN (use the real product name, not the upstream TODO placeholder). `ring::digest` computes the fingerprint over the DER encoding; formatting keeps uppercase hex with colons (facts 8-9) because that exact string goes into and comes from Jingle `fingerprint` elements (XEP-0320).
- Verification: port the fact-6/7 loop exactly into `bridge::transport::dtls`, keyed by the configured accepted-hash order. The Rust port should additionally lowercase both sides before comparing only if a fixture proves stock clients emit lowercase; upstream does byte-exact compare (fact 9), so default to byte-exact. Risk: a case mismatch rejects a valid peer — that matches upstream behavior, so it is the safe parity choice.
- Selection: port `choose_srtp_protection_profile(ours, theirs)` as a two-line function; both roles must pass the bridge's configured list as `ours` (fact 5; TlsClientImpl.kt:126-127; TlsServerImpl.kt:93-94).
- Export: str0m/ring expose the DTLS-SRTP exporter; the custom seed/PRF code disappears. Keep the `EXTRACTOR-dtls_srtp` label and the `2*(key+salt)` length; verify both EMS and non-EMS paths (fact 10).
- Alert handling: map str0m alerts to `tracing` with the same close_notify downgrade (fact 11).

## Performance opportunities

None applies. All functions run at startup, certificate rotation, or handshake time; none sit on the steady-state packet path (docs/10-performance-playbook.md#5 items 1-4).

## Tests and fixtures

Port `DtlsTest`, which exercises generation, verification success, and both handshake roles end to end (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:38-110). Add Rust unit tests for: fingerprint hex formatting (fact 9), rejection on mismatch, rejection when the peer only signals non-accepted hashes (fact 7), and profile selection preference (fact 5). Fixture: a `dtls/` capture containing the peer's signaled fingerprint strings verbatim, to pin the case/separators expectation of stock clients.

## Open questions

- Do all stock clients signal fingerprints in uppercase-colon form? Resolve with the `dtls/` fixture; if any lowercase variant appears in the wild, add normalization and record it here.
