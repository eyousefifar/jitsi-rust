# token/util.lib.lua — notes sidecar

Companion to `token/util.lib.md`. Derived from the full read of jitsi-meet:resources/prosody-plugins/token/util.lib.lua (665 lines) on 2026-10-21, plus the consumers' records.

## Verification flow (ordered, exact)

1. `session.auth_token == nil` -> allow only with `allowEmptyToken` (:327-333).
2. Key selection (:335-378):
   - `session.public_key` wins if present (extension point; no in-tree producer).
   - Else, when `asap_key_server` or `cacheKeysUrl` is set: split the JWT header, base64url-decode, JSON-decode; require `kid`; require `alg` present and `RS*` (any `RS` prefix passes, including RS384/RS512, while the verify itself uses the configured `signatureAlgorithm`). Key order: JWKS dict (`cachedKeys[kid]`) first, then the key-server fetch.
   - Else `appSecret`.
3. `jwt.verify(token, signatureAlgorithm, key, acceptedIssuers, acceptedAudiences)` (:381-387; primitive rules in the luajwtjitsi record).
4. Claim copy to session (:389-436) and the `jitsi-authentication-token-verified` global event (:439-442).
5. Optional `session.contextRequired` post-check (:444-446).

## Key-server URL shape

`<asap_key_server>/<sha256hex(kid)>.pem` (:296). Hex is lowercase (`util.hex.to`). Fetches go through `util.lib.lua`'s `http_get_with_retry` with 3 retries (nr_retries at token/util.lib.lua:25) and a 30 s per-attempt timeout. Successful fetches are cached per `kid` in the instance cache sized `jwt_pubkey_cache_size` (default 128, :29).

## JWKS refresh timeline (:204-262)

- Fetch runs in an async runner at construction and then on a timer.
- Success: JWKS `keys[]` entries map `kid -> jwk_to_pem(kid)`; top-level PEM certificates (Firebase) map `key -> ssl.loadcertificate(v):pubkey()`.
- Keys missing from the new snapshot are deleted after a 90-minute delay (:232-236), so in-flight tokens survive rotation.
- Reschedule: `cache-control: max-age - 60`; missing header -> 6 hours (:238-252).
- Failure: retry after 30 s (:254-258).

## verify_room rejection taxonomy (error tag, reason)

- `invalid-room-address` - no node in the address (:467-470).
- `room-does-not-exist` - room absent on the MUC host (:471-475).
- `authentication-required` - empty token allowed but room forbids anonymous (:477-482).
- `room-mismatch` - domain verification disabled and literal room differs (:500-506).
- `invalid-regex` - patterns disabled, room name too long (>128), too many quantifiers (>3), or the pattern fails to compile (:532-556).
- `room-name-does-not-match` - no room claim and `requireRoomClaim` set (:563-571).
- bare `false` - tenant mismatch on a room that forbids unauthenticated access (:574-580).
- `server-missing-config` - subdomain path without `muc_domain_base` (:598-603).

The final acceptance is an exact JID equality: the bare virtual address must equal `jid.join("[sub]room", muc_domain)` (subdomain case) or `jid.join(room, prefix.auth_domain)` (:605-617).

## Wildcards and patterns

- `room: "*"` authorizes every room; the actual room name is substituted for the subdomain/domain comparison (:518-529).
- `sub: "*"` authorizes every tenant; in the no-subdomain case the check then uses the whole `muc_domain` (:590-614).
- Pattern room claims are counted for quantifiers outside character classes (:70-97) and matched against the extracted room node, so a pattern can capture the room name used in the equality check (:553-557).
- Pattern claims are counted on the `regex_room_claim` metric at verification time (:427-431).

## Lua-pattern porting warning

The room claim is attacker-supplied-but-signature-verified input interpreted as a Lua pattern, not POSIX/PCRE. `%a`, `%d`, `%s`, `%w`, sets `[...]`, captures `()`, anchors, and `-` (lazy quantifier) all differ from regex. The Rust port must use a Lua-pattern-compatible matcher; a regex crate would silently change which room names a token authorizes. The three upstream caps (enabled flag, 128-char target, 3 quantifiers) bound the cost; keep them and the exact error tags.
