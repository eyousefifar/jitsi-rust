---
id: jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_filter_iq_jibri.lua
lang: lua
loc: 80
kind: source
priority: 1
target: xmpp
subsystem: xmpp.filter.iq
status: done
decision: port
risk: medium
requirements: [R-xs-024, R-xs-002]
touchpoints: ["jibri IQ (http://jitsi.org/protocol/jibri)", "auth/forbidden error", "wait/policy-violation error", "cancel/item-not-found error"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: ["tests/prosody/mod_filter_iq_jibri_spec.js"]
fixtures_needed: ["muc/filters/jibri/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua]]"
  - "[[lib-jitsi-meet:modules/recording/JibriSession.ts]]"
---
## Purpose

Outbound IQ filter on the main VirtualHost. It blocks `jibri` start and stop IQs from clients whose JWT features or room role do not allow them, and rate limits the allowed ones per IP and per room (jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua:1-7, 34-80).

## In the system

The module hooks `pre-iq/full`, which Prosody fires on the sender's host before routing (mod_filter_iq_jibri.lua:34). The client sends the jibri IQ to the room MUC JID through the focus path (lib-jitsi-meet:modules/recording/JibriSession.ts:313-321, `to: focusMucJid`). Room resolution uses `util.get_room_from_jid` plus `util.room_jid_match_rewrite` for multidomain forms, and the sender lookup uses `room:get_occupant_by_real_jid` (mod_filter_iq_jibri.lua:41, 46). The feature check reuses `util.is_feature_allowed` with `session.jitsi_meet_context_features`, the same claim surface `mod_auth_token.lua` fills at login. `mod_jibri_session.lua` attaches session ids to the same stanzas later in the chain.

## Behavior notes

1. Only stanzas with a `jibri` child in `http://jitsi.org/protocol/jibri` are inspected. Other IQs pass (jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua:36-38).
2. The `to` address must resolve to a room; otherwise the module replies `cancel/item-not-found` and stops the IQ (jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua:41-45).
3. Feature selection: `recording_mode` lowercased `file` needs the `recording` feature; every other mode needs `livestreaming` (jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua:47-48).
4. Allow rule: `is_feature_allowed` returns true when the token features contain the feature with value `true`, else when the sender is a room occupant with role `moderator` (jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua:49-52; util.lib.lua:295-302).
5. Actions lowercased `start` and `stop` are gated; other actions such as `status` pass with no gate (jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua:54-55).
6. A denied start or stop gets `auth/forbidden` and the module returns `true` (jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua:56-60).
7. Rate limits: one `util.throttle` per IP (default 9 per 60 s) in a 10000-entry cache, and one per room stored on the room object (default 3 per 60 s). Over limit replies `wait/policy-violation` (jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua:21-29, 62-76).
8. The IP comes from `util.get_ip`, which reads the forwarded or direct address of the session (util.lib.lua:761; exact body unverified).

## Rust design

Port as the jibri stage of the `xmpp` crate's outbound IQ filter chain (R-xs-024). Types: `JibriFilter { per_ip: RateLimiter<IpAddr>, room_config: RoomRateConfig }` with a per-room `RateLimiter` stored in the MUC room state next to the `SharedFiles` map of the filesharing port. Use `governor` or a hand-rolled token bucket keyed by `(IpAddr, window)`; the upstream `util.throttle` semantics are "N tokens per 60 s window with lazy creation" (fact 7). The feature check calls the shared `is_feature_allowed` port from `util.lib.lua` so the JWT-features-else-moderator order stays identical.

Error mapping: item-not-found, forbidden, and policy-violation keep the upstream conditions exactly; clients branch on them.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the per-IP rate limiter in a bounded LRU keyed by IP to mirror the 10000-entry cache | Bounds memory under spoofed-source floods; no per-check allocation | low | Checklist (docs/10-performance-playbook.md#5) item 5: at 10x scale an unbounded per-IP map is the first thing that grows. Upstream bounds it at 10000 entries (fact 7); the port must keep that bound or better |

The filter runs per jibri IQ only, so the steady-state cost is zero for normal traffic.

## Tests and fixtures

Port `tests/prosody/mod_filter_iq_jibri_spec.js`. Fixtures under `muc/filters/jibri/`: an allowed start with the recording feature, a moderator start without token features, a forbidden start, the room-rate `policy-violation`, and a status IQ pass-through.

## Open questions

1. The exact body of `util.get_ip` (fact 8) — confirm the forwarded-header priority order when porting the util layer. Resolve by reading util.lib.lua:761-790 during the util pass. resolved: util.get_ip's forwarded-header priority is documented by the util.lib record (util.lib.lua:761-790, corpus complete)
2. Whether non-start/stop actions with unknown values (for example `stop ` with trailing space) are intentionally covered by the lowercased compare. Cosmetic; resolve with the spec fixtures. resolved: the lowercased compare is deliberate (spec asserts case-insensitive matching); trailing-space values are accepted as-is — pin with the spec fixtures
