---
id: lib-jitsi-meet:modules/qualitycontrol/QualityController.spec.ts
repo: lib-jitsi-meet
path: modules/qualitycontrol/QualityController.spec.ts
lang: ts
loc: 502
kind: test
priority: 2
target: client
subsystem: client.quality
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/qualitycontrol/QualityController.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/qualitycontrol/QualityController.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts]]"
  - "[[lib-jitsi-meet:service/statistics/Events.ts]]"
---
## Purpose

Tests the inbound-video degradation detector (`_processInboundVideoStats`) and the p2p fallback signal, including threshold, hysteresis, and per-SSRC tracking.

## In the system

Karma unit test feeding `INBOUND_VIDEO_STATS`-shaped data through a mocked peerconnection and counting emitted RTC/analytics events (lib-jitsi-meet:modules/qualitycontrol/QualityController.spec.ts:214-452).

## Behavior notes

1. No event fires after one bad cycle or after THRESHOLD-1 bad cycles; exactly at THRESHOLD consecutive bad cycles it fires `stopped=true` for both RTCStats and analytics (lib-jitsi-meet:modules/qualitycontrol/QualityController.spec.ts:260-301).
2. While the issue persists no second event fires; when the SSRC disappears from stats after activation it fires `stopped=false`; disappearing before activation fires nothing (lib-jitsi-meet:modules/qualitycontrol/QualityController.spec.ts:287-332).
3. One good cycle resets the counter; a resolved-then-recurring issue re-fires; multiple SSRCs track independently and resolve separately, with an all-clear cycle resolving all (lib-jitsi-meet:modules/qualitycontrol/QualityController.spec.ts:334-432).
4. The p2p fallback signal needs SUSTAINED cycles, fires only once while the condition persists, and only when the p2p session is active; the lower analytics threshold still fires earlier (lib-jitsi-meet:modules/qualitycontrol/QualityController.spec.ts:454-501).
5. Stats from a peerconnection that is not the active session never fire events (lib-jitsi-meet:modules/qualitycontrol/QualityController.spec.ts:251-258).

## Rust design

Port as a per-SSRC state machine `{ bad_cycles, active }` with THRESHOLD and SUSTAINED constants, one instance per inbound video stream, plus a dispose that drops state silently.

## Performance opportunities

None applies. O(active SSRCs) per stats cycle, no per-packet work (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the threshold/hysteresis table and the p2p sustained-signal table to the client Rust core quality module. No fixtures.

## Open questions

none.
