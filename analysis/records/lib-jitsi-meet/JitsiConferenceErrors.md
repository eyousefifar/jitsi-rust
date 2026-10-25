---
id: lib-jitsi-meet:JitsiConferenceErrors.ts
repo: lib-jitsi-meet
path: JitsiConferenceErrors.ts
lang: ts
loc: 153
kind: source
priority: 0
target: client
subsystem: client.conference
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["conference@jitsi.org/protocol/focus"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/Lobby.js]]"
  - "[[lib-jitsi-meet:JitsiConferenceErrors.spec.ts]]"
---
## Purpose

`JitsiConferenceErrors` is the string enum of conference failure reasons. The values are the strings the app UI switches on after `CONFERENCE_FAILED` events. `AUTH_ERROR_TYPES` is the sub-type vocabulary for `NOT_ALLOWED_ERROR` join failures.

## In the system

This file is pure data. `JitsiConferenceEventManager` maps XMPP failure events to these constants (lib-jitsi-meet:JitsiConferenceEventManager.ts:230, 246, 251-253). `JitsiConference` emits `CONFERENCE_FAILED` with `ICE_FAILED` and `OFFER_ANSWER_FAILED` (lib-jitsi-meet:JitsiConference.ts:1996, 1348). `ChatRoom` computes the `AUTH_ERROR_TYPES` value from the MUC presence or IQ error that Prosody sends (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1886-1936).

## Behavior notes

1. Error values are stable strings with the `conference.` prefix, for example `conference.iceFailed`, `conference.max_users` (lib-jitsi-meet:JitsiConferenceErrors.ts:5-118). They are part of the de-facto client-server contract surface: server plugins that reject joins determine which string the client shows.
2. Server-produced error families: `AUTHENTICATION_REQUIRED`, `CONFERENCE_MAX_USERS`, `CONFERENCE_TIME_LIMIT`, `RESERVATION_ERROR`, `VIDEOBRIDGE_NOT_AVAILABLE`, `GRACEFUL_SHUTDOWN`, `CONFERENCE_DESTROYED`. The event manager forwards them from `XMPPEvents` (lib-jitsi-meet:JitsiConferenceEventManager.ts:230-253; lib-jitsi-meet:modules/xmpp/moderator.js:566).
3. `AUTH_ERROR_TYPES` has six values: `general`, `no-main-participants`, `no-visitors-lobby`, `promotion-not-allowed`, `room-creation-restriction`, and `authentication-required` (lib-jitsi-meet:JitsiConferenceErrors.ts:123-130). `ChatRoom` picks them from distinct MUC error shapes (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1886-1936).
4. The connection-error family is prefixed `conference.connectionError`: plain, `.notAllowed`, `.membersOnly`, `.accessDenied` (lib-jitsi-meet:JitsiConferenceErrors.ts:21, 42, 81, 87).
5. Lines 133-153 re-export the same constants for backward compatibility with JavaScript callers. The values are identical (lib-jitsi-meet:JitsiConferenceErrors.ts:133-153).

## Rust design

No port. Client behavior reference. Two server-facing uses:

1. The `xmpp` and `focus` crates must produce the MUC and conference-IQ errors that map onto these strings. The mapping table lives in Prosody plugins and jicofo, not here; this file records only the client-visible vocabulary.
2. A Rust headless test client, if built, mirrors the enum as `enum ConferenceError { &str }` with identical string values so assertions compare bytes, not names.

## Performance opportunities

None applies. The file holds constant strings. There is no data path, no allocation, and no call frequency concern (docs/10-performance-playbook.md#5 items 1-6 are all trivially zero).

## Tests and fixtures

Upstream reference test: `JitsiConferenceErrors.spec.ts` checks the exported constants (lib-jitsi-meet:JitsiConferenceErrors.spec.ts). For the corpus: add each `conference.connectionError.*` string to the join-failure fixtures used by the `xmpp` crate conformance tests. No new fixture set is required by this file.

## Open questions

1. Which exact stanza each server plugin sends for `no-main-participants` versus `no-visitors-lobby`. `ChatRoom.ts:1886-1936` reads the client side. Resolve with the Prosody plugin records (`mod_muc_...` in the jitsi-meet prosody-plugins worklist). resolved: see analysis/records/jitsi-meet/resources/prosody-plugins/mod_visitors.md (corpus complete)
