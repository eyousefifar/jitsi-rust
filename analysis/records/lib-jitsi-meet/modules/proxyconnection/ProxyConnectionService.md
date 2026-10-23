---
id: lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js
repo: lib-jitsi-meet
path: modules/proxyconnection/ProxyConnectionService.js
lang: js
loc: 331
kind: source
priority: 2
target: client
subsystem: client.proxyconnection
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["jingle session-initiate", "urn:xmpp:jingle:1"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js]]"
  - "[[lib-jitsi-meet:modules/proxyconnection/constants.ts]]"
  - "[[lib-jitsi-meet:modules/util/XMLUtils.ts]]"
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
---
## Purpose

`ProxyConnectionService` drives one direct-to-peer WebRTC connection outside a Jitsi conference, signaled over Jingle IQs carried in endpoint messages. Used for wireless screensharing development; the API is experimental (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js:15-19; lib-jitsi-meet:JitsiMeetJS.ts:136-141).

## In the system

Exposed as `JitsiMeetJS.ProxyConnectionService`. Embeds `ProxyConnectionPC`; pulls the P2P ICE config (TURN credentials) from the `JitsiConnection`'s jingle plugin (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js:47).

## Behavior notes

1. Strictly one peer: messages from a different jid while a connection exists get a `connection-error-encountered` rejection with details `rejected` (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js:95-110).
2. `processMessage` parses the stringified IQ, finds the `jingle` element, and dispatches on `action`; actions before `session-initiate` are ignored through a truthy guard on the peer connection (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js:99-125).
3. `connection-error`, `unavailable`, and `terminate` actions dispose the peer connection (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js:120-127).
4. Error replies are Jingle IQs with `reason` set to `general-error` by default, sent through the app-provided `onSendMessage` callback (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js:226-242).
5. Incoming video can be re-labeled as desktop via `convertVideoToDesktop`, and the received stream is wrapped as a `JitsiLocalTrack` for the consumer (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js:261-275).

## Rust design

No port. Behavior reference for a possible Rust-based wireless screensharing peer: the message flow is plain Jingle over the endpoint-message path, and the server stack sees none of it. No `xmpp` crate change is required to support or block it.

## Performance opportunities

None applies. Signaling-event-driven single-peer control code (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test beyond `constants.spec.ts`. No new fixtures required.

## Open questions

none
