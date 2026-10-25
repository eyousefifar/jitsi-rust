---
id: jitsi-meet:resources/prosody-plugins/token/jwk.lib.lua
repo: jitsi-meet
path: resources/prosody-plugins/token/jwk.lib.lua
lang: lua
loc: 140
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: replace
risk: medium
requirements: [R-xs-002]
touchpoints: ["JWK (RFC 7517) RSA public keys", "ASAP key server responses"]
rust_crates: [jsonwebtoken, base64, rsa]
perf_items: 0
tests_to_port: ["tests/prosody/lua/jwk_spec.lua"]
fixtures_needed: ["jwt/jwk/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua]]"
---
## Purpose

Converts an RSA JWK (`n`, `e` in base64url) into a PEM `PUBLIC KEY` block, using a hand-written ASN.1 DER encoder. `token/util.lib.lua` calls it for every key in a JWKS response from `cache_keys_url` (token/jwk.lib.lua:1-10; token/util.lib.lua:213-223).

## In the system

Part of the RS256 key path: the JWKS fetcher in `token/util.lib.lua` maps `kid -> PEM` with `jwk_to_pem`, and `luajwtjitsi` verifies signatures with those PEM keys (token/util.lib.lua:216-222). The direct-certificate branch (Firebase-style PEM input) does not go through this library (token/util.lib.lua:225-229).

## Behavior notes

1. `jwk_to_pem` returns nil when `n` or `e` is missing; there is no error message (token/jwk.lib.lua:93-96).
2. Modulus and exponent are base64url-decoded with padding added as needed, then wrapped as ASN.1 INTEGERs with a leading zero byte when the high bit is set (token/jwk.lib.lua:30-37, 81-90, 97-99).
3. The output is a SubjectPublicKeyInfo: SEQUENCE(AlgorithmIdentifier(rsaEncryption OID 1.2.840.113549.1.1.1, NULL), BIT STRING(RSAPublicKey SEQUENCE(n, e))) (token/jwk.lib.lua:101-131).
4. DER lengths use the short form under 128 and the long forms 0x81/0x82/0x83 above it; nothing larger is supported (token/jwk.lib.lua:14-27).
5. PEM output wraps base64 at 64 characters with `-----BEGIN/END PUBLIC KEY-----` (token/jwk.lib.lua:65-78).
6. `M.ASN1` exposes the encoder for unit tests (token/jwk.lib.lua:137-139).

## Rust design

Decision: replace. `jsonwebtoken`'s JWK support (or the `rsa` crate plus `base64`) parses RSA JWKS keys natively; hand-writing DER is unnecessary risk. Port the acceptance contract instead: `fn jwk_to_pem(jwk: &Jwk) -> Option<String>` semantics become `Result<VerifyingKey, JwkError>`, mapping missing `n`/`e` to a typed error. Verify equivalence with the upstream fixtures: the same JWK must produce a byte-identical PEM (fact 3), which the ported unit test checks exactly.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): key conversion runs once per JWKS refresh (token/util.lib.lua:232-252 schedules refreshes hourly at most), never per token.

## Tests and fixtures

Port `tests/prosody/lua/jwk_spec.lua` (jitsi-meet:tests/prosody/lua/jwk_spec.lua). Fixtures under `jwt/jwk/`: the test RSA JWK and the PEM produced by this library, so the Rust output must match byte for byte (facts 2-5).

## Open questions

1. Whether any deployment feeds an EC JWK here and silently gets nil. Upstream returns nil for anything without `n`/`e` (fact 1); confirm no EC-only JWKS exists in supported deployments. Unverified. blocked: EC-only JWKS deployments — survey supported deployments; upstream returns nil for non-RSA keys (fact 1)
