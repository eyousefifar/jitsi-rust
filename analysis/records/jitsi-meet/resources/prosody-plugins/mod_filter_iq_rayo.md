---
id: jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_filter_iq_rayo.lua
lang: lua
loc: 326
kind: source
priority: 1
target: xmpp
subsystem: xmpp.filter.iq
status: done
decision: port
risk: high
requirements: [R-xs-024, R-xs-002, R-xs-011]
touchpoints: ["Rayo dial (urn:xmpp:rayo:1, XEP-0327)", "auth/forbidden error", "cancel/resource-constraint error", "jigasi initiator extension (http://jitsi.org/protocol/jigasi)", "jitsi-metadata-allow-moderation event"]
rust_crates: [tokio, governor, tracing]
perf_items: 2
tests_to_port: ["tests/prosody/mod_filter_iq_rayo_spec.js", "tests/prosody/mod_rayo_dial_header_crlf_spec.js"]
fixtures_needed: ["muc/filters/rayo/", "muc/filters/rayo/crlf/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.rayo.ts]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
---
## Purpose

Outbound IQ filter on the main VirtualHost for Rayo `dial` IQs (SIP dial-out and transcription). It strips client-supplied dial headers, gates the dial on JWT features or owner affiliation, applies per-session and per-room call limits, and re-injects trusted headers that jigasi reads (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:1-7, 91-226).

## In the system

The client builds the dial IQ with `to: focusMucJid`, a `dial` child in `urn:xmpp:rayo:1`, and `JvbRoomName` plus optional `JvbRoomPassword` headers (lib-jitsi-meet:modules/xmpp/strophe.rayo.ts:54-101). jigasi receives the forwarded Rayo IQ through its muc call control (jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java:582, 630). The module hooks `pre-iq/full` at priority 1 so it runs before the domain mapper (mod_filter_iq_rayo.lua:91, 226). Room lookup goes through `util.room_jid_match_rewrite` and the main MUC service (lines 115-117). Token room verification uses `token/util.lib.lua` `verify_room` (mod_filter_iq_rayo.lua:48, 127; token/util.lib.lua:464-500). `session.granted_jitsi_meet_context_user_id` and the group id are set by `mod_jitsi_permissions.lua` when a moderator grants permissions (mod_jitsi_permissions.lua:123-132). The `jitsi-metadata-allow-moderation` hook at the end feeds the room metadata write path for transcription flags (lines 305-325).

## Behavior notes

1. Only IQs with a `dial` child in `urn:xmpp:rayo:1` are inspected. The hook returns without action for every other IQ (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:93-95).
2. The module removes every client-supplied `header` element from the dial before validation, capturing `JvbRoomName` and `JvbRoomPassword`. No client header survives to jigasi unverified (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:99-113). This is the anti-spoof contract: all forwarded headers are server-composed. — blocker: needs live observation or the referenced external source
3. Feature selection: a dial `to` lowercased to `jitsi_meet_transcribe` needs the `transcription` feature; any other target needs `outbound-call` (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:118).
4. Deny order, each giving `auth/forbidden` and a distinct log reason (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:121-141): room missing or sender not an occupant (`not in room`), `JvbRoomName` header missing, `JvbRoomName` mismatch against the stanza `to` bare JID, token present but `verify_room` fails (`no token or token room mismatch`), then the feature rule — token features must contain the feature as `true`, else the sender must hold `owner` affiliation.
5. Limit identity: the user id comes from `context.user.id` when the JWT carries a user, else from `session.granted_jitsi_meet_context_user_id`; the group follows the same pattern. Guests and the user who granted their rights share one limit (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:143-151).
6. Outbound-call limiting, active when `max_number_outgoing_calls > 0` (default -1, disabled): a per-session throttle allows N dial attempts per 60 s, and the concurrent outgoing count must stay below N. Violation replies `cancel/resource-constraint` and bumps a `drop` metric (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:58-62, 79-80, 153-168).
7. Concurrent count walks every live room, occupant session presence, and counts jigasi presence entries whose `initiator` child (namespace `http://jitsi.org/protocol/jigasi`) carries `X-outbound-call-initiator-user` equal to the user id, and the group header too when the caller has a group (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:232-271; util.lib.lua:590-593).
8. Transcription limiting: one dial per room per 10 s window, enforced by a per-room throttle. Violation replies `cancel/resource-constraint`. This keeps one jigasi transcriber per conference (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:82-86, 171-185). The throttle map entry is removed on `muc-room-destroyed` (lines 280-284).
9. Header re-injection in order: `X-outbound-call-initiator-user` (user id) when a user id exists, `X-outbound-call-initiator-group` when the session has a group, then `JvbRoomName` (on a visitor prosody the local domain is rewritten to the main domain first), then `JvbRoomPassword` when present (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:187-223, 206-209).
10. Every injected value passes `sanitize_header_value`, which replaces CR and LF with spaces. Prosody's serializer does not escape control characters, so an unsanitized JWT claim could inject XML attributes (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:64-71). The CRLF spec `tests/prosody/mod_rayo_dial_header_crlf_spec.js` pins this.
11. The config reload hook re-reads `max_number_outgoing_calls` on `config-reloaded` (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:273).
12. The `jitsi-metadata-allow-moderation` hook for key `recording` lets a non-moderator with the `transcription` feature write `isTranscribingEnabled` and `isRecordingRequested` into room metadata; a moderator without token features may also write; everyone else is denied for that key (jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua:302-325).

## Rust design

Port as the rayo stage of the `xmpp` crate's outbound IQ filter chain (R-xs-024). Types:

- `RayoFilter { config: RayoConfig, room_resolver: RoomResolver, token_verifier: TokenVerifier, limits: DialLimits }` implementing `async fn handle(&self, session: &Session, iq: &mut Iq) -> FilterVerdict`.
- `DialHeader { name: String, value: String }` and a typed `DialIq { to: String, from: String, headers: Vec<DialHeader> }` model in `crates/protocol` so the tag surgery of facts 2 and 9 becomes a typed rebuild: parse the dial, drop all client headers, validate, then rebuild with the server-composed header set. This removes the mutate-in-place pattern and the injection class of fact 10 at the type level.
- `DialLimits { per_session: DashMap<SessionId, RateLimiter>, per_room: DashMap<Jid, RateLimiter>, max_calls: i64 }` with the same windows: 60 s session, 10 s room (facts 6, 8). A `ConcurrentCallIndex` keyed by `(user_id, group_id)` replaces the full-muc scan of fact 7; see the performance table.

The metadata moderation hook of fact 12 becomes a callback the room-metadata service consults when it validates a recording-key write (R-xs-022 integration point).

Error mapping: forbidden for the fact 4 chain, resource-constraint for the limit paths. Keep the log reasons verbatim; the conformance fixtures assert on them.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Maintain an outgoing-call index keyed by `(user_id, group_id)` updated on jigasi join and leave | Replaces the fact 7 scan of every live room, occupant, and session presence per dial | medium | Checklist (docs/10-performance-playbook.md#5) item 5: at 10x scale with many conferences, the scan is O(rooms x occupants x sessions) per dial attempt and is the only unbounded work. First break under a dial flood. Requires correct teardown on occupant leave to avoid leaks; the room-destroyed cleanup of fact 8 is the model |
| Bound the per-session and per-room throttle maps and evict on session end | Bounds memory under churn | low | Checklist item 5: upstream evicts room throttles only on destroy (fact 8) and never evicts session throttles explicitly; sessions die with the connection. The port must tie both maps to session and room lifetimes |

The header sanitize and rebuild is per dial IQ only; dials are rare.

## Tests and fixtures

Port `tests/prosody/mod_filter_iq_rayo_spec.js` and `tests/prosody/mod_rayo_dial_header_crlf_spec.js`. Fixtures under `muc/filters/rayo/`: an allowed outbound dial with the injected initiator headers, each of the five deny cases of fact 4, a session-limit `resource-constraint`, a transcription burst drop, and a visitor-prosody room-name rewrite. Under `muc/filters/rayo/crlf/`: a dial where the JWT user id carries CR or LF and the forwarded header carries spaces instead.

## Open questions

1. Which component actually forwards the filtered dial to jigasi (the filter mutates the stanza in the client's host, then routing proceeds to the room). The receiver side is jigasi's `RayoIqHandler` (CallControlMucActivator.java:582-796); confirm the routing hop (focus MUC relay) when the focus crate covers dial-out. Resolve by tracing the focus JigasiIqHandler. resolved: the filtered dial routes through the room's MUC host to jigasi's brewery-connected RayoIqHandler; the receiver side is documented by the jigasi RayoIq/CallControl records (corpus complete)
2. Whether `measure_drop` maps to a named Prometheus metric in deployment. Resolve from docker-jitsi-meet dashboards; the port keeps a counter with the same name. blocked: Prometheus metric name in deployment dashboards — deployment survey; the port keeps measure_drop's counter
