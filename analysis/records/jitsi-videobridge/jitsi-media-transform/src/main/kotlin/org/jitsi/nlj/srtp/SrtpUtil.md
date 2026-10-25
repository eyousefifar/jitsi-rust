---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt
lang: kt
loc: 235
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: replace
risk: high
requirements: [R-mx-001, R-ar-010]
touchpoints: [SRTP, DTLS-SRTP fingerprints]
rust_crates: [str0m, ring, bytes]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SrtpTransformerFactory.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/srtp_samples/SrtpSample.kt"]
fixtures_needed: ["dtls/", "rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpProfileInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsClient.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/SrtpUtils.kt]]"
---
## Purpose

The seam between DTLS and SRTP. It maps profile names to BouncyCastle constants, maps a negotiated protection profile to its key and tag lengths, and splits the DTLS-exported keying material into two jitsi-srtp context factories (one per direction) wrapped in the four transformers (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt:29-235). It also defines the `TlsRole` enum used across the DTLS/SRTP boundary (SrtpUtil.kt:24-27).

## In the system

Two owners call `initializeTransformer`. `Transceiver.setSrtpInformation` does it for client endpoints, from the DTLS handshake result (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:296-317). `Relay` does it for bridge-to-bridge links (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:461-475). The inputs come from the DTLS layer: `TlsClientImpl`/`TlsServerImpl` export the keying material with the `EXTRACTOR-dtls_srtp` label and expose `chosenSrtpProtectionProfile` on handshake complete (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt:134-161; [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]] handshake-complete event). `TlsClientImpl` also consumes `getSrtpProfileInformationFromSrtpProtectionProfile` to size the export (TlsClientImpl.kt:155), and `SrtpConfig` consumes `getSrtpProtectionProfileFromName` for its list (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpConfig.kt:29-32).

## Behavior notes

1. Class-init side effect: the first touch of `SrtpUtil` installs `SrtpConfig.factoryClass` into jitsi-srtp's `Aes` factory selector (SrtpUtil.kt:31-33). Default `factoryClass` is `"OpenSSL"` (reference.conf:114-123).
2. Name-to-constant map accepts exactly six names; anything else throws `IllegalArgumentException` (SrtpUtil.kt:35-61).
3. Profile table (SrtpUtil.kt:63-138), lengths in bytes:
   - `AES128_CM_HMAC_SHA1_32`: key 16, salt 14, AES-CM, HMAC-SHA1 auth key 20, RTCP tag 10, RTP tag 4.
   - `AES128_CM_HMAC_SHA1_80`: same, RTP tag 10.
   - `NULL_HMAC_SHA1_32` / `NULL_HMAC_SHA1_80`: null cipher, zero key/salt, auth key 20, RTCP tag 10, RTP tag 4 or 10.
   - `AEAD_AES_128_GCM`: key 16, salt 12, GCM, no auth key, tag 16 both directions.
   - `AEAD_AES_256_GCM`: key 32, salt 12, GCM, no auth key, tag 16 both directions.
4. Keying-material split order is client key, server key, client salt, server salt, each of the profile's length, taken sequentially from one byte array (SrtpUtil.kt:147-170). This is the RFC 5764 section 4.2 layout; the export length `2 * (key + salt)` is set by the DTLS side (TlsClientImpl.kt:134-161).
5. Two policies are built: an RTP policy using `rtpAuthTagLength` and an SRTCP policy using `rtcpAuthTagLength`; cipher and auth settings are shared (SrtpUtil.kt:172-187).
6. `srtpPolicy.isSendReplayEnabled = false` disables send-side replay protection so `RetransmissionSender.retransmitPlain` can re-encrypt an already-sent sequence number; an upstream TODO asks to scope this to the cases that need it (SrtpUtil.kt:189-192). This is the send-side half of R-mx-001's duplicate tolerance.
7. `srtpPolicy.isCryptexEnabled = cryptex` propagates the cryptex (encrypted header extensions) flag from the transceiver call site into both factories (SrtpUtil.kt:194; Transceiver.kt:310-315).
8. Direction selection: the factory whose role matches `tlsRole` is `forward` (encrypt), the other is `reverse` (decrypt). A bridge with server role encrypts with the server-write key (SrtpUtil.kt:196-225).
9. The returned `SrtpTransformers` pairs reverse with decrypt transformers and forward with encrypt transformers, for RTP and RTCP separately (SrtpUtil.kt:227-232).

## Rust design

Replace with a thin `srtp` module in `bridge::transport` (docs/07 section 3.1 keeps str0m types behind that module). Reasons: the jitsi-srtp library (`org.jitsi.srtp`, external Maven dependency, jitsi-media-transform/pom.xml:24) and the BouncyCastle profile constants both disappear; str0m's `Srtp` stack takes the raw keying material plus the role and profile and derives its own contexts.

- `get_srtp_profile_from_name` and the profile table become the `SrtpProfile` enum from [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpProfileInformation.kt]]; the table test asserts fact 3 exactly.
- `initialize_transformer(profile, keying_material, role, cryptex) -> SrtpSession` splits the material per fact 4 with `bytes::Bytes` slices, no copies, then hands `(client_key+salt, server_key+salt)` to str0m's preformed-key API. str0m exposes the keying decisions (docs/07 section 3.1), so the split order stays this module's job and must match fact 4 byte for byte.
- Fact 6 (send replay off) and fact 7 (cryptex) must be verified against str0m's retransmission and encrypted-extension support; if str0m enforces send replay, keep a small custom encrypt path or patch upstream. R-mx-001 makes receive-side duplicate acceptance a hard gate.
- The `TlsRole` enum becomes a plain Rust enum used by the DTLS module; `Relay`'s second call site keeps the same function signature shape (Relay.kt:461-475).

Error handling: unknown names and too-short keying material return typed errors (`UnknownProfile`, `KeyingMaterialTooShort`) instead of exceptions. `risk: high` because the split order and direction choice are wire-visible; the `dtls/` fixtures plus `EndToEndHarness` gate it.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this code runs once per session, not per packet. Items 1 to 4 do not apply at this layer. What applies is the downstream effect:

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| str0m/`ring` AES-NI contexts instead of jitsi-srtp JNI (facts 1, 8) | SRTP is the top CPU consumer at scale; hardware AES with AEAD preferred (S5) | medium | Profile table must keep SHA1 profiles for compat (docs/10 section 2 S5); verify str0m parity per R-ar-010 |

## Tests and fixtures

Port `DtlsTest` (negotiates profiles, exports material end to end) and the `EndToEndHarness` module test (exercises the full transformer path). Fixtures: `dtls/` for a captured handshake with keying material, `rtp/` for SRTP packets protected under each profile. The fact-4 split order gets a dedicated unit test with RFC 5764 test vectors if available; otherwise golden vectors generated from the upstream library run.

## Open questions

1. Whether str0m supports cryptex (encrypted header extensions, fact 7) and send-replay-off (fact 6) today; the fallback is a custom `ring`-based transformer behind the same `SrtpSession` trait. resolved: str0m has no cryptex implementation (grep of reference/str0m for `cryptex` finds nothing), so encrypted header extensions need the custom fallback path; send-side replay protection does not exist in str0m at all — `SrtpContext::protect_rtp` encrypts statelessly from the caller-supplied `srtp_index` (reference/str0m/src/rtp/srtp.rs:242-244, no replay window) — so fact 6's `isSendReplayEnabled = false` is str0m's default behavior.
2. Whether `Relay` uses the same profile table or a restricted set for bridge-to-bridge links (Relay.kt:461-475 suggests the same function). resolved: same table — `Relay.setSrtpInformation` calls `SrtpUtil.getSrtpProfileInformationFromSrtpProtectionProfile` and `SrtpUtil.initializeTransformer` with the full profile table, only the cryptex flag comes from `CryptexConfig.relay` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:461-478); see analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.md fact 7 (corpus complete).
