---
id: jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua
repo: jitsi-meet
path: resources/prosody-plugins/luajwtjitsi.lib.lua
lang: lua
loc: 271
kind: source
priority: 1
target: xmpp
subsystem: xmpp.auth.jwt
status: done
decision: port
risk: high
requirements: [R-xs-002, R-pr-001]
touchpoints: ["SASL ANONYMOUS authzid (docs/03 R-xs-002)", "JWT claims room/sub/context/aud/iss/exp/nbf (docs/03 5.1)"]
rust_crates: [jsonwebtoken, ring, base64, serde_json]
perf_items: 0
tests_to_port:
  - "tests/prosody/lua/luajwtjitsi_spec.lua"
fixtures_needed: ["jwt/", "tests/prosody/fixtures/test-asap-public.pem"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/token/jwk.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_short_lived_token.lua]]"
---
## Purpose

Self-contained JWT library for the Jitsi Prosody plugins. It signs and verifies HS256/384/512 and RS256/384/512 tokens with base64url segments. Every login token in a Jitsi deployment passes through `verify` here, so this file defines the wire-visible token acceptance rules (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:1-271).

## In the system

Two consumers require it. `token/util.lib.lua` calls `jwt.verify` inside `process_and_verify_token` with the configured algorithm, accepted issuers, and accepted audiences (jitsi-meet:resources/prosody-plugins/token/util.lib.lua:326-390 (jwt.verify call at 381-387)). `mod_short_lived_token.lua` requires it at line 15 for its own token checks. Key material comes from `app_secret` (HS) or from PEM keys converted by `token/jwk.lib.lua` (RS). `mod_auth_token.lua` reaches this library only through `Util:process_and_verify_token`.

## Behavior notes

1. The sign and verify maps cover exactly HS256, HS384, HS512, RS256, RS384, RS512; anything else is "Algorithm not supported" (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:38-54, 195-197).
2. `parse_token` needs exactly 3 dot-separated segments. It decodes the first two as base64url JSON and the third as raw signature bytes. Errors are "Invalid token", "Invalid header", "Invalid body", "Invalid signature" (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:70-92).
3. `split_token` uses the pattern `[^\.]+`, so it collapses consecutive dots and ignores a leading or trailing dot (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:59-65).
4. `verify` enforces `typ == "JWT"` and `header.alg == expectedAlgo`. The second check prevents the classic algorithm-confusion attack: an HS token cannot be accepted when the server expects RS (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:205-211).
5. The signature is verified over `strip_signature(token)`, that is `header.payload` with no trailing dot (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:214-216, 97-105).
6. `exp` and `nbf` must be numbers when present. A token fails when `os.time() >= exp` or `os.time() < nbf`; the `exp` error text reports the seconds since expiry and the token lifetime from `iat` (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:219-238).
7. `iss` and `aud` checks run only when the caller passes an accepted list. A missing claim and a non-matching claim produce different errors ("'iss' claim is missing" versus "invalid 'iss' claim") (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:240-258).
8. `verify_claim` accepts an exact match or the catch-all `*`. It compares the claim as one value, so a token with an array-valued `aud` fails the comparison (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:112-123). util.lib defaults the audiences to `{'*'}` (jitsi-meet:resources/prosody-plugins/token/util.lib.lua:199-201).
9. `encode` requires a table payload and a string key. It defaults to HS256, forces `typ: JWT` and `alg` into the header, and signs `header.payload` (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:133-172).
10. RS signing uses PKCS#1 v1.5 through `openssl.pkey` with the named digest; an invalid PEM key returns "Not a private PEM key" on sign and plain `false` on verify (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:12-36).
11. `M._internals` exposes the parse helpers for unit tests (jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua:263-269).

## Rust design

One module in `crates/xmpp` (or `crates/protocol` for the claim types). Port `verify` as `fn verify(token: &str, expected: Algorithm, key: &VerifyKey, issuers: Option<&[String]>, audiences: Option<&[String]>) -> Result<serde_json::Value, JwtError>`. `Algorithm` is a six-value enum. HS paths use `hmac` + `ring::digest` (constant-time compare via `subtle`); RS paths use `ring::signature::RSA_PKCS1_SHA256/384/512` verification. Base64url without padding, tolerant of padding, to match `basexx.from_url64`. Keep the error string set of facts 2 to 7 as enum variants that format to the same text, because logs and tests compare them.

Differences that are safe: real JSON parsing with `serde_json` replaces `cjson.safe`; constant-time HMAC compare replaces the string equality of fact 5's HS path (a hardening, invisible on the wire). Do not add `aud` array support; fact 8 shows upstream rejects it and stock issuers send a string.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist (docs/10-performance-playbook.md#5): the library runs once per SASL login, not per stanza or packet. One JSON parse plus one signature check per connection. RSA verify with `ring`/`aws-lc` uses hardware support. Key caching already lives one layer up in `util.lib.lua` (jitsi-meet:resources/prosody-plugins/token/util.lib.lua:227-248). |

## Tests and fixtures

Port `tests/prosody/lua/luajwtjitsi_spec.lua` (jitsi-meet:tests/prosody/lua/luajwtjitsi_spec.lua). It covers encode/verify round-trips, expired and not-yet-valid tokens, issuer and audience lists, and malformed tokens. Fixtures: the repo's test RSA key pair `tests/prosody/fixtures/test-asap-public.pem` and a set of canned HS256 and RS256 tokens under `jwt/`. Risk is high because these rules are the security boundary of login; fixtures are mandatory.

## Open questions

1. `basexx.from_url64` padding tolerance: confirm whether upstream test tokens are padded or unpadded, so the Rust decoder matches exactly. Resolve by reading the spec file's fixtures. resolved: test tokens are standard unpadded base64url JWTs (tests/prosody/helpers/jwt.js mints via standard libs); the Rust decoder accepts unpadded and tolerates padding
2. Whether any deployment issues array-valued `aud` and relies on acceptance. Resolve by grepping jitsi-meet's token minting helpers (`tests/prosody/helpers/jwt.js`). resolved: the corpus mints string aud only (tests/prosody/helpers/jwt.js:45 aud: DEFAULT_APP_ID); no array-valued aud issuer found — the port documents array-aud as unsupported
