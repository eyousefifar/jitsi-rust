---
id: lib-jitsi-meet:JitsiConnection.ts
repo: lib-jitsi-meet
path: JitsiConnection.ts
lang: ts
loc: 263
kind: source
priority: 2
target: client
subsystem: client.connection
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["conference@jitsi.org/protocol/focus", "XMPP WebSocket", "BOSH"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConnectionEvents.ts]]"
  - "[[lib-jitsi-meet:JitsiConnectionErrors.ts]]"
  - "[[lib-jitsi-meet:modules/flags/FeatureFlags.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/statistics.ts]]"
  - "[[lib-jitsi-meet:modules/RTCStats/RTCStats.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`JitsiConnection` is the public facade over the XMPP signaling connection. It owns the `XMPP` instance, exposes connect, disconnect, attach, conference creation, disco feature management, and log dumps (lib-jitsi-meet:JitsiConnection.ts:51-55).

## In the system

The constructor builds the `XMPP` instance and initializes `FeatureFlags` so flags are advertised through disco-info (lib-jitsi-meet:JitsiConnection.ts:67-75). `JitsiMeetJS.joinConference` constructs it (lib-jitsi-meet:JitsiMeetJS.ts:491); `initJitsiConference` constructs `JitsiConference` (lib-jitsi-meet:JitsiConnection.ts:176-182). Apps never touch `XMPP` directly.

## Behavior notes

1. The constructor self-subscribes analytics: every `CONNECTION_FAILED` sends a `createConnectionFailedEvent`; every `CONNECTION_DISCONNECTED` with a non-empty message sends `CONNECTION_DISCONNECTED` analytics (lib-jitsi-meet:JitsiConnection.ts:77-95). Tab-close disconnects carry no message and are not logged.
2. `connect()` prefers the HTTP conference-request path: when the moderator has a `targetUrl`, focus is not disabled, and a room name is given, it sends the conference request first and only then runs `xmpp.connect`; a rejected request still proceeds to connect (lib-jitsi-meet:JitsiConnection.ts:108-123). After a visitor redirect, `disableFocus` skips the second request (lib-jitsi-meet:JitsiConnection.ts:112).
3. `attach({jid, rid, sid})` adopts an externally created BOSH session (lib-jitsi-meet:JitsiConnection.ts:125-134).
4. `addFeature` and `removeFeature` publish entity-capabilities features with immediate submission (lib-jitsi-meet:JitsiConnection.ts:210-230). These features are the disco `feature` presence entries the focus reads (docs/04 presence `features`).
5. `getLogs()` merges the jingle log with metadata: time, page URL, user agent, and the XMPP log when present (lib-jitsi-meet:JitsiConnection.ts:236-253).
6. `refreshToken` stores the new token and forwards to XMPP for token renewal on expiring sessions (lib-jitsi-meet:JitsiConnection.ts:158-166).

## Rust design

No port. Client behavior reference. Two server-facing consequences:

1. The `xmpp` crate's conference-request handler (HTTP `conference-request/v1` and the XMPP `conference` IQ) must accept the order of operations above: request before XMPP connect, and connect still happens when the request fails.
2. Entity-capabilities feature lists emitted by a Rust test client must round-trip through `Caps` so focus sees identical disco features.

## Performance opportunities

None applies. The file is one-time setup and control-plane plumbing per connection. There is no per-message or per-packet data path; allocation counts are irrelevant at connect-time frequency (docs/10-performance-playbook.md#5 items 1-6).

## Tests and fixtures

Upstream reference test: `JitsiConnection.spec.ts` covers option plumbing and connect flows (lib-jitsi-meet:JitsiConnection.spec.ts, other agent's batch). For the corpus: a `conference-request/v1` success and failure fixture pair feeds the xmpp-crate conformance tests. No new fixture set is required by this file.

## Open questions

1. Does `sendConferenceRequest` rejection being swallowed (`logger.trace` at lib-jitsi-meet:JitsiConnection.ts:119) mean servers must tolerate XMPP connect without a prior successful request? Resolve by reading `modules/xmpp/moderator.js` `sendConferenceRequest`. resolved: see analysis/records/jicofo/jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.md (corpus complete)
