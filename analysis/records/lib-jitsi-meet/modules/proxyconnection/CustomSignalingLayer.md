---
id: lib-jitsi-meet:modules/proxyconnection/CustomSignalingLayer.ts
repo: lib-jitsi-meet
path: modules/proxyconnection/CustomSignalingLayer.ts
lang: ts
loc: 130
kind: source
priority: 2
target: client
subsystem: client.proxyconnection
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js]]"
  - "[[lib-jitsi-meet:service/RTC/SignalingLayer.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
---
## Purpose

`CustomSignalingLayer` is the stripped `SignalingLayer` for proxy connections: it tracks only SSRC ownership and answers every source-name or media-info query with "unknown" (lib-jitsi-meet:modules/proxyconnection/CustomSignalingLayer.ts:12-14).

## In the system

Constructed by `ProxyConnectionPC` and handed to `peerConnection.initialize` in place of `SignalingLayerImpl` (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js:273-276).

## Behavior notes

1. `getPeerMediaInfo`, `getPeerSourceInfo`, `getTrackSourceName`, `setTrackMuteStatus`, and `setTrackVideoType` are stubs: empty object, undefined, or false, because a direct peer connection has no source-name signaling (lib-jitsi-meet:modules/proxyconnection/CustomSignalingLayer.ts:26-50, 89-99).
2. SSRC ownership is a plain map with conflict logging: re-assignment logs an error but the new owner wins (lib-jitsi-meet:modules/proxyconnection/CustomSignalingLayer.ts:81-92).
3. `setSSRCOwner` throws `TypeError` for non-number SSRCs, matching the base-class contract (lib-jitsi-meet:modules/proxyconnection/CustomSignalingLayer.ts:77-80).
4. `updateSsrcOwnersOnLeave` removes every SSRC owned by the departing endpoint (lib-jitsi-meet:modules/proxyconnection/CustomSignalingLayer.ts:101-115).

## Rust design

No port. Client behavior reference. Confirms the minimal signaling surface a raw peer connection needs: SSRC-to-endpoint ownership only. The Rust conformance client for P2P links can reuse this reduced model.

## Performance opportunities

None applies. Map operations at signaling-event frequency (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated upstream test. No new fixtures required.

## Open questions

none
