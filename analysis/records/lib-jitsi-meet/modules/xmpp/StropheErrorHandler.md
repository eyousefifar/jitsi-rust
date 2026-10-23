---
id: lib-jitsi-meet:modules/xmpp/StropheErrorHandler.ts
repo: lib-jitsi-meet
path: modules/xmpp/StropheErrorHandler.ts
lang: ts
loc: 70
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["XMPP error stanza"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/Lobby.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.jingle.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.rayo.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/StropheErrorHandler.spec.ts]]"
---
## Purpose

One function, `handleStropheError(errResponse, context)`: the centralized XMPP error-stanza decoder for logging and analytics. It normalizes error elements, string errors, timeouts, and unknown shapes into one `{code, reason, msg, raw, ...context}` object (lib-jitsi-meet:modules/xmpp/StropheErrorHandler.ts:1-4, 20-70).

## In the system

Every XMPP failure callback in the xmpp module funnels here: `JingleSessionPC.newJingleErrorHandler` (lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts:1529), `Lobby.approveAccess` (Lobby.js:512), and `ChatRoom`, `moderator.js`, `strophe.jingle.js`, `strophe.disco.js`, `strophe.rayo.ts`, `JibriSession`, `JitsiVideoSIPGWSession` (grep over reference/lib-jitsi-meet, ten files total). It is fire-and-forget: callers still run their own failure logic next to it.

## Behavior notes

1. Input taxonomy: a DOM error element itself; any DOM element (first `error` descendant wins); a string (returned by `sendIQ` when the connection is down, used as `reason`); null/undefined (`reason: 'timeout'`); anything else (`reason: 'unknown'`) (StropheErrorHandler.ts:24-63).
2. From the error element it extracts `code` (attribute), `reason` (first child element tag name), `msg` (first `<text>` child), and `raw` (`outerHTML`) (StropheErrorHandler.ts:36-55).
3. `context` is merged over the decoded fields, so caller keys can shadow decoded ones (StropheErrorHandler.ts:65-66).
4. Output is one `logger.error` line with `JSON.stringify(errorObj)` plus one `RTCStats.sendStatsEntry(STROPHE_ERROR_EVENT)` (StropheErrorHandler.ts:68-69).

## Rust design

No port. Contract note for `crates/xmpp` conformance tests: the client treats `reason` as the first child element of `<error/>` and `code` as the attribute, so our error stanzas must set both exactly as Prosody does for each failure family (see the JitsiConferenceErrors record for the families the client maps to events). For a Rust test client: one enum `StropheFailure { Stanza(Element), Text(String), Timeout }` decoded by the same precedence.

## Performance opportunities

None applies: one log per failed request, never on a data path (docs/10-performance-playbook.md#5). The `outerHTML` of fact 2 is the only allocation of note and is failure-path only.

## Tests and fixtures

`StropheErrorHandler.spec.ts` exists upstream (lib-jitsi-meet:modules/xmpp/StropheErrorHandler.spec.ts, unverified coverage detail). Fixture, `muc/` set: one error stanza per family used by `JitsiConferenceErrors` (item-not-found, forbidden, registration-required, service-unavailable, not-acceptable) with both code and reason set. Reuses the same fixture set as the ChatRoom record.

## Open questions

none.
