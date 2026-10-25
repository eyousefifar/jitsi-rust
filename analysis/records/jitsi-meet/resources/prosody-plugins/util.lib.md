---
id: jitsi-meet:resources/prosody-plugins/util.lib.lua
repo: jitsi-meet
path: resources/prosody-plugins/util.lib.lua
lang: lua
loc: 845
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: high
requirements: [R-xs-004, R-xs-010, R-xs-011]
touchpoints: ["MUC room JID (multidomain `[sub]room@conference.domain`)", "XEP-0045 presence status codes", "HTTP bearer tokens"]
rust_crates: [tokio, reqwest, quick-xml]
perf_items: 2
tests_to_port: ["tests/prosody/lua/util_spec.lua"]
fixtures_needed: ["muc/jid-rewrite/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_short_lived_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_system_chat_message.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_turncredentials_http.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_time_restricted.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_token_affiliation.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_speakerstats_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_token_verification.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_measure_message_count.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_allowners.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_auth_ban.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_census.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_cleanup_backend_services.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_displayname.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_domain_mapper.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_end_meeting.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_filter_access.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_flip.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_hide_all.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_kick_participant.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_limit_messages.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_max_occupants.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_password_check.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_resource_validate.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_size.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_wait_for_host.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_persistent_lobby.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_polls_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_presence_identity.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_rate_limit.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_reservations.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua]]"
---
## Purpose

The shared helper library for every Jitsi Prosody plugin: JID rewriting between virtual and internal multidomain forms, room lookup, occupant classification (focus/jibri/jigasi/transcriber/admin), presence identity filtering, an async HTTP GET with retry, and small table/string utilities. 48 of the sibling plugins require it (jitsi-meet:resources/prosody-plugins/util.lib.lua:1-845; see the [notes sidecar](util.lib-notes.md) for the full consumer inventory).

## In the system

Configuration comes from the requiring module's context: `muc_mapper_domain_prefix` (default `conference`), `muc_mapper_domain_base`, `muc_mapper_domain` (util.lib.lua:20-26). The JID rewrite pair is the backbone of multidomain deployments: `room_jid_match_rewrite` maps `room1@conference.foo.example.com` to `[foo]room1@conference.example.com`, and `internal_room_jid_match_rewrite` maps back (util.lib.lua:30-32, 65-91, 93-125). Room lookups go through Prosody's `hosts[host].modules.muc` (util.lib.lua:130-141). The deeper JID grammar, cache behavior, and consumer inventory live in the [notes sidecar](util.lib-notes.md).

## Behavior notes

1. `room_jid_split_subdomain` splits a room JID and extracts the tenant subdomain via the pattern `<prefix>.<sub>.<base>`, caching results in a 1000-entry LRU keyed by the full JID (util.lib.lua:32, 42, 51-63).
2. `room_jid_match_rewrite` rewrites the node to `[sub]room` and the host to `muc_domain`; with no node (roomless IQs such as disco to the component) it records `stanza.id -> original to` in `roomless_iqs` for the reverse mapping (util.lib.lua:71-91).
3. `internal_room_jid_match_rewrite` consults `roomless_iqs` first (consuming the entry), then a 1000-entry cache, then rewrites `[sub]room@muc.domain` back to the virtual `room@conference.sub.domain`; non-MUC-host JIDs pass through unchanged (util.lib.lua:94-125).
4. `get_room_from_jid` resolves the component by host and calls its `modules.muc.get_room_from_jid`; no host or no muc module means nil (util.lib.lua:130-141).
5. `get_room_by_name_and_subdomain` builds `[sub]room@muc_domain` when the subdomain is set and differs from the base domain (util.lib.lua:147-158).
6. `get_occupant_by_real_jid` searches the main room and then every active breakout room (util.lib.lua:165-184).
7. `async_handler_wrapper` runs an HTTP handler in a Prosody async runner and copies `status_code`, `headers`, and `body` into the response, keeping the connection open (util.lib.lua:186-225).
8. `update_presence_identity` strips any existing `identity` element first so clients cannot spoof it, then rebuilds `identity/user/<key>` children, skipping keys that are not valid XML names (util.lib.lua:237-289).
9. `is_feature_allowed` treats a feature as allowed when the token features map says `"true"`/true, else falls back to the moderator flag (util.lib.lua:295-301).
10. `extract_subdomain` parses the `[sub]room` node, derives `customer_id` from a `vpaas-magic-cookie-` prefix, and caches by node (util.lib.lua:42, 305-321).
11. `strip_jwt_signature` returns `header.payload` only, or `[redacted]` for malformed values, so logs never carry a usable credential (util.lib.lua:361-375).
12. Occupant classifiers: `is_healthcheck_room` (prefix `__jicofo-health-check`), `is_focus` (nick suffix `/focus`), `is_focus_nick` (`focus`), `is_focus_jid` (node `focus`), `is_jibri`/`is_transcriber` (configurable prefixes), `is_sip_jigasi` (jigasi initiator child), `is_sip_jibri_join` (jibri feature + email prefix), `is_vpaas` (tenant prefix, memoized on the room object) (util.lib.lua:377-409, 560-641).
13. `http_get_with_retry` GETs a URL with a 30 s timeout per attempt, `retry` attempts, an optional bearer header, and parses `cache-control: max-age` into a `cache_for` value; late callbacks after timeout are logged and dropped (util.lib.lua:14, 434-506).
14. `is_admin` checks the JID against the global and host `admins` option sets (util.lib.lua:11-12, 769-776).
15. `process_host_module` runs the callback immediately when the host exists, else waits on `host-activated` at priority -100 (util.lib.lua:644-660).
16. Several modules call `get_room_from_jid`, `get_room_by_name_and_subdomain`, or `extract_subdomain` as bare globals without importing them; the functions are defined as Lua globals in this file and leak into the shared environment (util.lib.lua:130, 147, 305; consumers listed in the [notes sidecar](util.lib-notes.md)).

## Rust design

Port as the `xmpp` crate's shared support module (R-xs-011). Types: `RoomJid { room: String, subdomain: Option<String>, domain: String }` with `to_virtual()`/`to_internal()` replacing the string rewrite pair; a bounded `moka`-style LRU (or `HashMap` with cap) replacing the three 1000-entry caches; `classify_occupant(jid, config) -> OccupantKind` replacing the classifier set. `http_get_with_retry` becomes `reqwest` with `tokio::time::timeout(30s)` and the same max-age parse. The global-leak pattern of fact 16 disappears; the port resolves everything through explicit imports, which is behavior-safe because the globals and the returned table expose the same functions.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the string JID rewrite with typed parse-once `RoomJid` values | Removes repeated split/match/format per stanza touching a room JID | medium | Checklist items 1-2 (docs/10-performance-playbook.md#5): every join, message, and affiliation event on a multidomain deployment runs `room_jid_match_rewrite` plus `jid.split` (facts 1-3). Parse once at the stanza boundary and pass the typed value; the wire JIDs stay identical |
| Key the rewrite cache by (room JID) only, as upstream, but bound entries by count and drop on room destroy | Bounded memory at 10k rooms | low | Checklist item 5: upstream's three caches hold 1000 entries each with no invalidation on room destroy (fact 1, 3); stale entries are harmless (pure functions of the JID) but memory grows with tenant count |

## Tests and fixtures

Port `tests/prosody/lua/util_spec.lua` (jitsi-meet:tests/prosody/lua/util_spec.lua): the rewrite round trips, extract_subdomain/vpaas cases, strip_jwt_signature, and the classifier sets. Fixtures under `muc/jid-rewrite/`: virtual and internal JID pairs for single-domain, tenant, and roomless-IQ cases (facts 1-3).

## Open questions

1. Whether any deployment sets `muc_mapper_domain_prefix` to something with regex metacharacters; the escape of both prefix and base at util.lib.lua:28-29 suggests it is supported. Resolve by checking docker-jitsi-meet configs. Unverified. blocked: regex-metacharacter prefixes in muc_mapper_domain_prefix — deployment survey (docker-jitsi-meet templates)
2. Does anything consume `cache_for` (fact 13) besides token/util's key refresh scheduling? Resolve with a grep during the xmpp crate port. resolved: cache_for has no consumers besides token/util's key refresh (grep over the plugin set = 0)
