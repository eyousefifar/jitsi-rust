---
id: lib-jitsi-meet:modules/xmpp/moderator.spec.js
repo: lib-jitsi-meet
path: modules/xmpp/moderator.spec.js
lang: js
loc: 74
kind: test
priority: 2
target: client
subsystem: client.xmpp
status: done
decision: port
risk: low
requirements: []
touchpoints: [conference@http://jitsi.org/protocol/focus]
rust_crates: []
perf_items: 0
tests_to_port: ["modules/xmpp/moderator.spec.js"]
fixtures_needed: ["conference-iq/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[lib-jitsi-meet:JitsiConnectionErrors.ts]]"
  - "[[lib-jitsi-meet:JitsiConnectionEvents.ts]]"
---
## Purpose

Tests the conference IQ error path in `Moderator._handleIqError`: the room time limit mapping.

## In the system

Karma unit test. It builds real error IQs (`<iq type="error"><conference xmlns="http://jitsi.org/protocol/focus"/><error type="cancel">...`) and calls the private handler (lib-jitsi-meet:modules/xmpp/moderator.spec.js:12-20).

## Behavior notes

1. A `resource-constraint` stanza error, whether as an element or only as jicofo's text (`XMPPError: resource-constraint - cancel`), maps to `CONNECTION_FAILED` with `TIME_LIMIT_ERROR` and never to `CONFERENCE_REQUEST_FAILED` (lib-jitsi-meet:modules/xmpp/moderator.spec.js:41-62).
2. Unrelated errors such as `service-unavailable` stay on the generic failure path (lib-jitsi-meet:modules/xmpp/moderator.spec.js:64-72).
3. The error callback runs in all handled cases (lib-jitsi-meet:modules/xmpp/moderator.spec.js:50, 61).

## Rust design

The text-fallback rule encodes a jicofo behavior quirk that `crates/focus` must reproduce for stock-client compatibility: when the focus reports the time limit through text only, the client must still classify it. Port the classification table to `crates/protocol` (conference IQ error mapping).

## Performance opportunities

None applies. Per conference-create failure (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the three cases into `crates/protocol` conference IQ tests. Fixture `analysis/fixtures/conference-iq/`.

## Open questions

none.
