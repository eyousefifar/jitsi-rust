---
id: lib-jitsi-meet:modules/proxyconnection/constants.ts
repo: lib-jitsi-meet
path: modules/proxyconnection/constants.ts
lang: ts
loc: 12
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
  - "[[lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js]]"
  - "[[lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js]]"
---
## Purpose

The `ACTIONS` enum names the six Jingle actions the proxy-connection pair acts on (lib-jitsi-meet:modules/proxyconnection/constants.ts:1-12).

## In the system

Consumed by `ProxyConnectionPC._onJingle` dispatch and by `ProxyConnectionService` message handling.

## Behavior notes

1. Values are the standard Jingle action strings: `session-accept`, `session-initiate`, `session-terminate`, `transport-info`, plus two custom ones: `connection-error-encountered` and `unavailable` (lib-jitsi-meet:modules/proxyconnection/constants.ts:6-11). The two custom actions are not part of XEP-0166; they exist only in this direct-peer channel.

## Rust design

No port. Behavior reference for the wireless-screen sharing integration path only; no server component parses these.

## Performance opportunities

None applies. Constant strings (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `constants.spec.ts` checks values (other agent's batch). No new fixtures required.

## Open questions

none
