---
id: jitsi-meet:resources/prosody-plugins/mod_reservations.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_reservations.lua
lang: lua
loc: 695
kind: source
priority: 1
target: xmpp
subsystem: xmpp.reservations
status: done
decision: port
risk: high
requirements: [R-xs-010, R-xs-011, R-xs-025]
touchpoints: ["conference IQ (http://jitsi.org/protocol/focus)", "reservation-error error child with error-code", "POST/GET/DELETE /conference reservation API", "create-persistent-lobby-room event"]
rust_crates: [tokio, reqwest, serde_json, quick-xml, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["xmpp/reservation-error.xml", "http/reservations/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ReservationErrorPacketExt.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_max_occupants.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_persistent_lobby.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

A Prosody-side port of Jicofo's reservation system. It intercepts the conference IQ that a client sends to the focus component, validates the room reservation against an external HTTP API, holds the IQ until the answer arrives, then either forwards it to the focus or rejects it with a `reservation-error` IQ error (jitsi-meet:resources/prosody-plugins/mod_reservations.lua:1-17).

## In the system

The IQ gate sits on the VirtualHost (`pre-iq/host`) and infers the focus host from the `focus_component` option or `focus.<muc_mapper_domain_base>` (582-613, 120-128). The client sees rejections through `lib-jitsi-meet:modules/xmpp/moderator.js:554-558`, which parses the exact error stanza this module builds; the wire element is owned by the [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ReservationErrorPacketExt.java]] record, which already links here. Room-lifecycle integrations attach to the main MUC component: `max_occupants` feeds `mod_muc_max_occupants` through `room._data.max_occupants`, `password` sets the room password, and `lobby` fires `create-persistent-lobby-room` which the persistent-lobby record handles (682-695, 646-680).

## Behavior notes

1. The gate matches only IQ sets addressed to the focus host carrying a `conference` child in `http://jitsi.org/protocol/focus`. A room that already exists passes through unchecked; breakout rooms skip by default (`reservations_skip_breakout_rooms`); anything else creates a reservation, returns true, and withholds the IQ (jitsi-meet:resources/prosody-plugins/mod_reservations.lua:582-613).
2. Reservation state is `{status PENDING|SUCCESS|FAILED, mail_owner = bare creator JID, conflict_id, start_time, expires_at, error_text, error_code}` plus a pending-event queue and an `api_call_triggered` latch (209-240). Events arriving while PENDING queue up; the first one triggers the API call; later arrivals after completion route immediately (254-267).
3. The API call is a POST to `{prefix}/conference` with a form-encoded body (`name`, `start_time` as a Java-format date, `mail_owner`) and configured headers including a Prosody User-Agent (130-138, 371-393).
4. The request wrapper retries when the response code is 0 or satisfies `reservations_api_should_retry_for_code` (default: code >= 500), up to `reservations_api_retry_count` (3) with a 3-second delay. A separate timeout task (default 20 s) destroys the request and fires the timeout callback; timed-out calls never retry (97-101, 161-196).
5. A 200/201 response validates: case-insensitive room-name match, `id`, `mail_owner`, numeric `duration`; optional `max_occupants` must be a number >= 1, optional `password` must be a string (both enforced even when their integrations are off), optional `lobby` accepts boolean true or the string "true"; `start_time` must parse (398-465). An invalid payload fails the reservation with 500 "Invalid response from reservation server" (498-506).
6. Success sets `expires_at = start_time + duration`, stores the integration fields when enabled, and routes the queued events (270-291).
7. A 409 response must carry `conflict_id`; the module then GETs `{prefix}/conference/{conflict_id}` and treats 200 as a normal success payload (508-530).
8. Any other response fails the reservation with that code and the JSON body's `message`, or the generic "Rejected by reservation server". A nil response code fails with 500 "Could not contact reservation server"; a timeout fails with 500 "Reservation lookup timed out" (470-496).
9. A FAILED reservation is retained for 30 seconds so existing clients receive the failure before a new query can repeat (301-307).
10. Routing of a settled event: FAILED replays the stored error to every queued event; SUCCESS with an expired reservation replies error 419 "Reservation expired"; valid SUCCESS forwards the original IQ through `prosody.core_post_stanza`; an impossible state rejects with 500 (327-352). The queue drains with `table.remove` from the end, so queued events route in LIFO order (320-323).
11. The error stanza is an IQ error with `error type='cancel'`, a `service-unavailable` defined condition, a text child, and `<reservation-error xmlns='http://jitsi.org/protocol/focus' error-code='N'/>` (355-368).
12. A 60-second sweeper evicts expired reservations: if the room is still active it destroys the room with reason "Scheduled conference duration exceeded." and relies on the destroyed hook for cleanup; if the room is gone it drops the entry (546-577).
13. On `muc-room-destroyed` (priority -1, health-check rooms excluded) the module drops the reservation and issues DELETE `{prefix}/conference/{conflict_id}` when one exists (617-643).
14. On `muc-room-created` the module applies the reserved `max_occupants` into `room._data.max_occupants` and sets the reserved room password; on `muc-room-pre-create` it fires `create-persistent-lobby-room` when the reservation says lobby (646-680).
15. Differences from jicofo's version, stated in the header: no client-side recreate-without-API on failed DELETE, and `conflict_id` accepts any string instead of an int (4-11).

## Rust design

Port as the `xmpp` crate reservations service (R-xs-025). Types: `Reservation { state: ReservationState, meta: ReservationMeta, pending: Vec<PendingConferenceIq> }`, keyed by room JID in one map owned by the service task. The HTTP client is `reqwest` with the configured headers; the retry policy of fact 4 becomes a `should_retry(code) -> bool` closure plus `tokio::time::timeout`, replacing the dual callback/timeout-task construction. Settled routing becomes one function returning `Route::Forward | Route::Error(ReservationError { code, text }) | Route::Expired`, and the IQ forward goes through the router exactly once.

Preserve the wire shape of fact 11 byte for byte; the client parses `error>reservation-error` (moderator.js:554). Decide the queue order explicitly in the port: upstream routes LIFO (fact 10); keep it unless a fixture shows clients depend on FIFO, and note the choice in the port. The expiry sweeper becomes one interval task that destroys over-due rooms through the lifecycle arbiter, so the DELETE of fact 13 still fires exactly once.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Hold pending conference IQs per room and coalesce concurrent creations behind one in-flight API call | One API round trip per room instead of one per client retry burst; join-storm joins stop piling on the reservation backend | low | Checklist (docs/10-performance-playbook.md#5) items 3 and 5: at the docs/10 gate M5 join storm of 500/s, every new room pays one HTTP call before any IQ moves. The upstream latch (fact 2) already coalesces; the port must keep one in-flight call per room and never call per pending event |

## Tests and fixtures

No upstream spec exists for this module (unverified; none found under jitsi-meet/tests/prosody), so `tests_to_port` stays empty. Fixtures: `xmpp/reservation-error.xml` (already required by the ReservationErrorPacketExt record) plus `http/reservations/` samples: a 200 conference payload (all fields), a 409 with `conflict_id`, a 500 with a JSON message, a timeout, and an expired-reservation 419 reply. Wire fixtures must show the exact error stanza of fact 11.

## Open questions

1. Which real reservation backends exist against this API contract, and whether any depends on the form-encoded POST of fact 3. Resolve from the jicofo reservation.md contract and deployment integrations. blocked: real reservation backends — jicofo reservation contract (docs/03) + deployment integrations survey
2. Whether the LIFO drain of fact 10 is observable to clients when several clients race the first join. Resolve with a multi-client race fixture. blocked: LIFO drain observability — needs a multi-client race fixture
3. Whether `room:destroy` on expiry (fact 12) must use a specific XMPP destroy reason for client display parity. Resolve against the client's destroy-reason handling. blocked: destroy-reason parity — resolve against the client's destroy-reason handling (ChatRoom records, corpus)
