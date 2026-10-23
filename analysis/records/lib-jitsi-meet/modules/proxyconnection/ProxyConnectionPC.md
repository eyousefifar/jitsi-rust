---
id: lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js
repo: lib-jitsi-meet
path: modules/proxyconnection/ProxyConnectionPC.js
lang: js
loc: 411
kind: source
priority: 2
target: client
subsystem: client.proxyconnection
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["jingle session-initiate"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js]]"
  - "[[lib-jitsi-meet:modules/proxyconnection/CustomSignalingLayer.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
---
## Purpose

`ProxyConnectionPC` wraps a real `JingleSessionPC`-shaped peer connection for the direct-peer path: it reuses the conference's peer-connection plumbing with a stub room and the `CustomSignalingLayer` (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js:19-22, 273-276).

## In the system

Constructed and driven only by `ProxyConnectionService`, which feeds it `jingle` elements and receives callbacks.

## Behavior notes

1. Action dispatch covers `session-accept`, `session-initiate`, `session-terminate`, and `transport-info`; other actions are ignored (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js:85-98).
2. The underlying peer connection is initialized with a stub room, the RTC module, the custom signaling layer, and a minimal config, then the normal JingleSessionPC machinery handles offers, answers, and transport updates (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js:156-276).
3. `dispose` disposes the session and every associated `JitsiTrack` (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js:383).
4. The received remote stream is converted into a local track for the consumer, optionally labeled as desktop (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js:261-275 per service callbacks).

## Rust design

No port. Behavior reference only; demonstrates that the Jingle session code is reusable outside the MUC. For the `focus` crate this is evidence that Jingle session-terminate/initiate handling must not assume room context invariants beyond what the session itself carries.

## Performance opportunities

None applies. Single-peer signaling control code (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test. No new fixtures required.

## Open questions

none
