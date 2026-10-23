---
id: lib-jitsi-meet:service/RTC/SignalingLayer.ts
repo: lib-jitsi-meet
path: service/RTC/SignalingLayer.ts
lang: ts
loc: 224
kind: source
priority: 2
target: client
subsystem: client.signaling
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/xmpp/SignalingLayerImpl.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[lib-jitsi-meet:JitsiParticipant.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
  - "[[lib-jitsi-meet:modules/proxyconnection/CustomSignalingLayer.ts]]"
---
## Purpose

The signaling-layer contract: source-name vocabulary, `ISourceInfo`/`IPeerMediaInfo` shapes, and the abstract `SignalingLayer` class that maps endpoints and sources to media info.

## In the system

Consumed by `JitsiParticipant.ts`, `JitsiConference.ts`, `modules/sdp/SDP.ts`, `modules/proxyconnection/ProxyConnectionService.js`, and implemented by `modules/xmpp/SignalingLayerImpl.ts`.

## Behavior notes

1. `getSourceNameForJitsiTrack` builds `<endpointId>-<a|v><idx>`, for example `endpointA-v0` (lib-jitsi-meet:service/RTC/SignalingLayer.ts:33-37).
2. `getMediaTypeFromSourceName` reads the letter after the last `-` and throws on invalid names; `getEndpointIdFromSourceName` strips the trailing `-v0`/`-a0.en` suffix with a regex and throws when it does not match (lib-jitsi-meet:service/RTC/SignalingLayer.ts:46-80).
3. `isTranslatedSourceName` detects translated-source names (lib-jitsi-meet:service/RTC/SignalingLayer.ts:109-124).
4. The `ISourceInfo` shape is `{ sourceName, muted?, videoType? }` and `IPeerMediaInfo` adds codec info; both are presence-derived wire shapes shared with the focus (lib-jitsi-meet:service/RTC/SignalingLayer.ts:10-21).

## Rust design

Port the four pure source-name functions into `crates/protocol` as the canonical source-name codec: the bridge, focus, and clients all parse these names, so one Rust implementation plus shared fixtures removes drift. The class itself stays TS (R-cl-003).

## Performance opportunities

None applies. Pure string functions on short names (docs/10-performance-playbook.md#5).

## Tests and fixtures

Covered indirectly by `modules/xmpp/SignalingLayerImpl.spec.ts`; add direct unit tests for the name parser round-trip when porting.

## Open questions

The track index comment says "or sender idx? - to be figured out" upstream (lib-jitsi-meet:service/RTC/SignalingLayer.ts:30); the exact semantics of the index remain unverified.
