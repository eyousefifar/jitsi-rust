---
id: lib-jitsi-meet:service/RTC/MediaDirection.ts
repo: lib-jitsi-meet
path: service/RTC/MediaDirection.ts
lang: ts
loc: 25
kind: source
priority: 2
target: client
subsystem: client.events
status: done
decision: adapt
risk: low
requirements: []
touchpoints: [SDP, Jingle]
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/MediaDirection.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/sdp/LocalSdpMunger.ts]]"
---
## Purpose

String enum of the SDP direction attribute values.

## In the system

Consumed by `modules/sdp/RtxModifier.js`, `modules/sdp/LocalSdpMunger.ts`, `modules/sdp/SdpTransformUtil.ts`, and `modules/sdp/SdpSimulcast.ts`. Pure data.

## Behavior notes

1. Four values: `inactive`, `recvonly`, `sendonly`, `sendrecv` (lib-jitsi-meet:service/RTC/MediaDirection.ts:9-24).
2. The values map 1:1 to the SDP direction attribute and to Jingle `senders` values in the standard translation.

## Rust design

Behavior reference. Port as a Rust enum in the SDP model of `crates/protocol`; the TraceablePeerConnection direction workaround (see its spec record) keys on these values.

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `service/RTC/MediaDirection.spec.ts` pins the strings. No fixtures needed.

## Open questions

none.
