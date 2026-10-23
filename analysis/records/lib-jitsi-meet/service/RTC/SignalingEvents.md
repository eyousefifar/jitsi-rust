---
id: lib-jitsi-meet:service/RTC/SignalingEvents.ts
repo: lib-jitsi-meet
path: service/RTC/SignalingEvents.ts
lang: ts
loc: 45
kind: source
priority: 2
target: client
subsystem: client.events
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/SignalingEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
---
## Purpose

String enum of the signaling-layer events: peer and source mute/video-type updates.

## In the system

Consumed by `JitsiConference.ts`, `modules/RTC/TraceablePeerConnection.ts`, and `modules/xmpp/SignalingLayerImpl.ts`. Pure data.

## Behavior notes

1. Five values: `signaling.peerMuted`, `signaling.peerVideoType`, `signaling.sourceMuted`, `signaling.sourceUpdated`, `signaling.sourceVideoType` (lib-jitsi-meet:service/RTC/SignalingEvents.ts:10-44).
2. The JSDoc fixes each payload shape, for example `SOURCE_UPDATED` carrying `(sourceName, endpointId, muted, videoType)` (lib-jitsi-meet:service/RTC/SignalingEvents.ts:28-36).

## Rust design

Behavior reference. These are the events a Nitro native presence parser would emit (docs/05, C1); keep names and payloads stable.

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `service/RTC/SignalingEvents.spec.ts` pins the strings. No fixtures needed.

## Open questions

none.
