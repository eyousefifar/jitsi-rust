---
id: lib-jitsi-meet:modules/xmpp/sha1.ts
repo: lib-jitsi-meet
path: modules/xmpp/sha1.ts
lang: ts
loc: 174
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: drop
risk: low
requirements: [R-xs-004]
touchpoints: ["XEP-0115 entity capabilities ver hash"]
rust_crates: [sha1]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/caps-ver.txt"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/Caps.ts]]"
---

## Purpose

Vendored SHA-1 and HMAC-SHA-1 (FIPS 180-1, BSD, Paul Johnston 2.1a) reduced to the entry points Strophe needs: `b64_sha1`, `b64_hmac_sha1`, `str_sha1`, `str_hmac_sha1`, `binb2str` (lib-jitsi-meet:modules/xmpp/sha1.ts:166-173).

## In the system

The only main-tree importer is `Caps.ts`, which calls `sha1.b64_sha1(sortedIdentities + sortedFeatures)` to compute the XEP-0115 `ver` hash from sorted disco identities and features (lib-jitsi-meet:modules/xmpp/Caps.ts:8, 44-59).

## Behavior notes

1. Classic SHA-1 over big-endian 32-bit words with the padding appended in place (sha1.ts:18-61).
2. HMAC-SHA-1 with the standard 0x36/0x5C pads; keys longer than 64 bytes are hashed first (sha1.ts:84-98).
3. `str2binb` masks each `charCodeAt` with 0xFF, so characters above U+00FF lose their high byte — hashing is correct only for ASCII input (sha1.ts:118-128). Disco identity and feature strings are ASCII in practice, so the `ver` hash is stable.
4. `safe_add` and `rol` emulate 32-bit wraparound and rotate (sha1.ts:104-115).

## Rust design

Drop. This is a vendored crypto primitive in a client behavior-reference file; the port uses the Rust `sha1` crate wherever the `crates/xmpp` server must compute an XEP-0115 `ver` (Prosody `mod_caps` parity, [R-xs-004]). No JavaScript port is needed for the client workstream (docs/05). The only contract to preserve is the exact `ver` input string: sorted identities as `category/type/lang/name<` plus sorted features each with a trailing `<`, then base64 of the digest (Caps.ts:44-59) — add a known-answer fixture.

## Performance opportunities

None applies. The hash runs once per disco-info publication (Caps.ts:59), not on any message or packet path.

## Tests and fixtures

None to port (decision `drop`). Fixture: a fixed identities+features vector with its expected base64 `ver`, stored as `xmpp/caps-ver.txt`, to pin the `crates/protocol`/`crates/xmpp` caps implementation against stock clients.

## Open questions

none.
