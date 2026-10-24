---
id: docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua
repo: docker-jitsi-meet
path: prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua
lang: lua
loc: 519
kind: config
priority: 2
target: shared
subsystem: xmpp.deployment.main
status: done
decision: replace
risk: medium
requirements: [R-xs-001, R-xs-002, R-xs-003, R-xs-005, R-xs-007, R-xs-010, R-xs-011, R-xs-020, R-xs-021, R-xs-022, R-xs-023, R-xs-024, R-xs-025]
touchpoints: ["XEP-0198 stream management", "BOSH (XEP-0124)", "XMPP WebSocket (RFC 7395)", "disco#info (XEP-0030)", "SASL ANONYMOUS mechanism", "conference-modify@jitsi:colibri2 (focus link)"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sasl/", "colibri2/"]
links:
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/brewery.cfg.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_auth_cyrus.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/prosody-plugins/sasl_cyrus.lua]]"
  - "[[docker-jitsi-meet:web/rootfs/defaults/settings-config.js]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_token_verification.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_features_identity.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_conference_duration.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_reservations.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_limits_exception.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_hide_all.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_filter_access.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_domain_mapper.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_rate_limit.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_rate_limit.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_max_occupants.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_password_whitelist.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_resource_validate.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_message_moderation.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_speakerstats_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_end_conference.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_polls_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua]]"
---
## Purpose

The main deployment topology: one template that renders every VirtualHost, MUC component, and internal component the stock Docker stack runs. It is the authoritative list of what the Rust `xmpp` crate must host in "client" mode (docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua:1-519).

## In the system

The prosody container renders this file into `conf.d/` when `PROSODY_MODE` is unset or `client` (docker-jitsi-meet:prosody/rootfs/etc/s6-overlay/scripts/config:55-64); the global `prosody.cfg.lua` includes it via `Include "conf.d/*.cfg.lua"` (docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua:451). Everything it enables is a Jitsi plugin in `reference/jitsi-meet/resources/prosody-plugins/`, each with its own record. The client learns the endpoints from `settings-config.js` (docker-jitsi-meet:web/rootfs/etc/s6-overlay/scripts/config:145-148).

## Behavior notes

1. Auth matrix on the main vhost `XMPP_DOMAIN` (docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua:125-177): `jwt` sets `authentication = $JWT_AUTH_TYPE` (default module `token`), `app_id`, optional `app_secret`, `allow_empty_token`, `asap_key_server`, `enable_domain_verification`, `signature_algorithm`; `ldap` uses `cyrus` plus module `auth_cyrus`; `matrix` uses `matrix_user_verification` with UVS settings; `hybrid_matrix_token` combines both; `internal` uses `internal_hashed` with `DIGEST-MD5` and `OAUTHBEARER` SASL mechanisms disabled; no auth uses `jitsi-anonymous`.
2. ASAP issuer/audience/allowner lists feed the token modules from `JWT_ACCEPTED_ISSUERS`, `JWT_ACCEPTED_AUDIENCES`, `JWT_ACCEPTED_ALLOWNER_ISSUERS` (jitsi-meet.cfg.lua:87-97).
3. Transport: `consider_bosh_secure` and `consider_websocket_secure` are always true (jitsi-meet.cfg.lua:99-100). WebSocket implies SMACKS with `smacks_max_unacked_stanzas = 5`, `smacks_hibernation_time = 60`, `smacks_max_old_sessions = 1` (jitsi-meet.cfg.lua:102-106). The SMACKS hibernation queue is stored in memory, all other stores keep the default backend (jitsi-meet.cfg.lua:108-110).
4. Main vhost module list (jitsi-meet.cfg.lua:182-216): `bosh`, `features_identity`, `websocket` + `smacks` (when `ENABLE_XMPP_WEBSOCKET`, default on), `conference_duration`, `muc_lobby_rooms` (lobby on by default), `muc_breakout_rooms` (on by default), `XMPP_MODULES` env extras, `auth_cyrus` (ldap only), `reservations`, `visitors` (when `ENABLE_VISITORS`), `jibri_session` (recording + metadata + jwt + recording enabled), and `filter_direct_messages`.
5. Room routing pointers on the main vhost: `main_muc = muc.meet.jitsi`, `lobby_muc = lobby.$domain`, `breakout_rooms_muc = breakout.$domain`, `reservations_api_prefix`, `visitors_ignore_list = { hidden domain }`, and `muc_lobby_whitelist = { hidden domain }` when recording or transcriptions are on (jitsi-meet.cfg.lua:218-238).
6. Guest vhost `XMPP_GUEST_DOMAIN` exists only when auth plus guests are enabled; it authenticates with `$GUEST_AUTH_TYPE` (default `jitsi-anonymous`), points at the same main MUC, sets `allow_anonymous_s2s = true` for visitors, and shares lobby and breakout pointers (jitsi-meet.cfg.lua:244-275).
7. The auth vhost always has `internal_hashed`, `limits_exception`, `smacks` (hibernation 15 s), and `jibri_session` under the same recording condition (jitsi-meet.cfg.lua:277-290). `unlimited_jids` exempts focus and JVB from the `limits` module (jitsi-meet.cfg.lua:71-74).
8. The hidden vhost (`hidden.meet.jitsi`, jibri recorder and jigasi transcriber accounts) exists only when recording or transcriptions are enabled, with `internal_hashed` plus SMACKS (jitsi-meet.cfg.lua:292-298). `recorder_prefixes` and `transcriber_prefixes` name those accounts for other plugins (jitsi-meet.cfg.lua:81-83).
9. Internal MUC component `internal-muc.meet.jitsi` (JVB + focus coordination): memory storage, `muc_hide_all`, `muc_filter_access`, `restrict_room_creation`, `muc_filter_whitelist = auth domain`, room cache 1000, no tombstones, no persistent rooms (jitsi-meet.cfg.lua:300-318).
10. Main MUC component `muc.meet.jitsi` (jitsi-meet.cfg.lua:320-421): `restrict_room_creation`, memory storage, `muc_hide_all`, `muc_meeting_id`, `XMPP_MUC_MODULES` extras, `$JWT_TOKEN_AUTH_MODULE` (default `token_verification`) when jwt/hybrid auth, matrix power-sync/affiliation/lobby-bypass modules per auth type, `muc_domain_mapper` when subdomains are on, `muc_rate_limit` + `rate_limit` when rate limits are on, `muc_max_occupants` when `MAX_PARTICIPANTS` is set, `muc_password_whitelist`, optional `filter_messages`, `muc_resource_validate` (with `anonymous_strict` and `anonymous_auth_methods`), and `muc_message_moderation` (on by default). Rooms are non-persistent with no tombstones (jitsi-meet.cfg.lua:420-421); `wait_for_host_disable_auto_owners` opts out of auto-owner promotion (jitsi-meet.cfg.lua:423-425).
11. Rate-limit tuning on the main MUC: `rate_limit_login_rate` 3/s, `rate_limit_session_rate` 200 B/s, `rate_limit_timeout` 60 s, IP whitelist with loopback plus `PROSODY_RATE_LIMIT_ALLOW_RANGES`, host whitelist for the hidden domain, and `rate_limit_cache_size` 10000 (jitsi-meet.cfg.lua:369-391).
12. Occupant access control: `muc_access_whitelist` and `muc_password_whitelist` both contain focus plus (conditionally) recorder and transcriber accounts; `muc_max_occupants` caps participants (jitsi-meet.cfg.lua:399-419).
13. Internal components, one per client-facing service (jitsi-meet.cfg.lua:427-519): `focus.$domain` as `client_proxy` forwarding to `focus@$auth_domain`; `speakerstats.$domain` bound to the main MUC; `endconference.$domain`; `avmoderation.$domain`; `metadata.$domain` with pointers to the main MUC and the breakout component; `audiotranslation.$domain` (opt-in); `visitors.$domain` with `auto_allow_visitor_promotion = true` and `always_visitors_enabled = true`; `polls.$domain` unless polls are disabled.
14. The lobby MUC `lobby.$domain` and breakout MUC `breakout.$domain` are ordinary `muc` components with hidden rooms, memory storage, no persistence, and optional rate limiting and max-occupants enforcement (jitsi-meet.cfg.lua:448-500).
15. Admin list: jigasi and jibri accounts when their passwords are set, plus focus and JVB, all on the auth domain (jitsi-meet.cfg.lua:58-69). `http_default_host` is the main domain (jitsi-meet.cfg.lua:85).

## Rust design

`decision: replace`: the Lua template becomes the default `Topology` value of the `xmpp` crate — a typed list of `VHost { domain, auth_backend, modules }` and `Component { jid, kind, muc_config }` entries. The port must keep the same JIDs, module-to-host mapping, and config keys because every stock client and component hard-codes the names in facts 4 to 13. Auth becomes an enum (`InternalHashed`, `Token`, `Anonymous`, plus optional LDAP/Matrix backends) implementing the R-xs-002 provider trait; the vhost list supports mixed backends, which is exactly what jwt main + jitsi-anonymous guest expresses here. The room-routing pointers (`main_muc`, `lobby_muc`, `breakout_rooms_muc`, `muc_component`) become typed handles between the MUC service and each component service (R-xs-007, R-xs-020 to R-xs-025). Per-host module sets map to feature flags on the server runtime so a deployment can disable lobby, breakout, visitors, or recording without code changes.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Static configuration. The knobs it sets (hibernation queue in memory, room caches 10000/1000, rate-limit cache size) become design constants in the Rust MUC and SMACKS implementations, per docs/10 section 5 item 5 |

## Tests and fixtures

No upstream tests: this is a config template. The port's acceptance is the xmpp crate integration suite driving the full topology — client joins via WebSocket+SMACKS on the main vhost, focus/AV moderation/metadata component IQs, lobby and breakout MUC routing — against captured Prosody stanzas. Fixtures: `sasl/` (internal_hashed and token handshakes on each vhost type) and `colibri2/` (focus client_proxy forwarding).

## Open questions

1. `matrix_user_verification`, `hybrid_matrix_token`, `matrix_power_sync`, `matrix_affiliation`, and `matrix_lobby_bypass` modules are referenced here but their sources live in external plugin repos; resolve by cloning `jitsi-meet` contrib plugins or marking these auth modes out of scope for M5. blocked: the matrix_* modules live in external plugin repos not under reference/ (missing clones); resolve if/when those features are ported
2. Exact `smacks_*` defaults when `ENABLE_XMPP_WEBSOCKET=0`: this file sets none (fact 3); confirm Prosody defaults when porting R-xs-003. resolved: Prosody defaults apply when unset: reference/prosody/plugins/mod_smacks.lua reads smacks_max_unacked_stanzas with default 0 (:73); the port uses Prosody option defaults for any smacks_* key the docker config omits
