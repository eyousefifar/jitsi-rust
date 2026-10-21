# util.lib.lua — notes sidecar

Companion to `util.lib.md`. Everything here is derived from the batch read of jitsi-meet:resources/prosody-plugins/util.lib.lua (845 lines) and greps over `reference/jitsi-meet/resources/prosody-plugins/` on 2026-10-21.

## Consumer inventory (grep, this directory)

- 48 of the sibling plugins do `module:require "util"`.
- `room_jid_match_rewrite` or `room_jid_split_subdomain` users: 23 files, including mod_auth_token.lua, mod_muc_domain_mapper.lua, mod_room_metadata_component.lua, mod_speakerstats_component.lua, mod_visitors.lua, mod_visitors_component.lua, mod_system_chat_message.lua, mod_av_moderation_component.lua.
- `get_room_from_jid` used as a bare Lua global (no local import of it) in: mod_muc_flip.lua, mod_muc_jigasi_invite.lua, mod_muc_breakout_rooms.lua, mod_token_verification.lua, mod_visitors.lua, mod_muc_password_check.lua.
- `strip_jwt_signature` users: mod_muc_auth_ban.lua, mod_muc_size.lua, mod_token_verification.lua.
- `filter_identity_from_presence` users: mod_visitors.lua, mod_muc_displayname.lua.
- `get_ip` users: mod_filter_iq_jibri.lua, mod_rate_limit.lua.
- `is_moderated` users: mod_muc_wait_for_host.lua, mod_muc_allowners.lua.
- `async_handler_wrapper` users: all HTTP endpoint modules (mod_system_chat_message.lua, mod_turncredentials_http.lua, mod_test_observer_http.lua routes use `module:provides` directly, others).

## Global-leak mechanism

The library defines most helpers as global functions (`function get_room_from_jid(...)` at :130, `get_room_by_name_and_subdomain` at :147, `extract_subdomain` at :305, `get_occupant_by_real_jid` at :165, `room_jid_split_subdomain` at :51) while also returning an export table at :801-845. Prosody loads required libs into an environment where these assignments become visible to subsequently loaded plugin files, so callers may use either form. Consequence for the port: any Rust module boundary must expose exactly one canonical path per helper; duplicate implementations of `get_room_from_jid` would drift.

## JID rewrite grammar (exact)

- Virtual (client-facing) room JID: `room@<prefix>.<sub>.<base>/<nick>`; without a tenant: `room@<prefix>.<base>/<nick>`.
- Internal (MUC component) room JID: `[sub]room@<muc_domain>/<nick>` where `muc_domain = <prefix>.<base>` by default.
- `target_subdomain_pattern` (:32) = `^<prefix>%.(<no-dot>++)%.<base>$`; only single-label subdomains match.
- `roomless_iqs` (:35) maps `stanza.id -> original to` and is consumed by the first `internal_room_jid_match_rewrite` call with that id (:96-100). It is never swept; a roomless IQ whose reverse lookup never runs leaks one entry. In the Rust port this is a TTL map.
- `muc_domain_base` unset means the module host (:23).

## Cache semantics

- `split_subdomain_cache`, `extract_subdomain_cache`, `internal_room_jid_cache` (util.lib.lua:42-44): Prosody `util.cache` LRU, size 1000 each, keyed by the full JID or node. Values are pure functions of the key, so no invalidation is needed for correctness, only for memory.
- `room.is_vpaas` memoization (:565-586) writes onto the room object; `room.speakerStats`, `room.jitsiMetadata`, `room._data` follow the same "attach state to the room" idiom across the plugin family.

## Port ordering notes

1. `RoomJid` typed rewrite lands first: token/util.lib.lua's `verify_room`, mod_muc_domain_mapper, and the visitor records all cite its semantics.
2. `classify_occupant` second: focus/jibri/transcriber filtering appears in mod_speakerstats_component, mod_visitors, mod_visitors_component, mod_muc_breakout_rooms.
3. `http_get_with_retry` third: token/util key refresh and the reservations client depend on its timeout/retry/max-age contract (30 s per attempt, 3 retries default at token/util.lib.lua:25).
