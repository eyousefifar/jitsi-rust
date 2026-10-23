---
id: lib-jitsi-meet:modules/qualitycontrol/QualityController.ts
repo: lib-jitsi-meet
path: modules/qualitycontrol/QualityController.ts
lang: ts
loc: 638
kind: source
priority: 2
target: client
subsystem: client.quality
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["ForwardedSources", "colibri websocket JSON"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/SendVideoController.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/statistics.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
---
## Purpose

`QualityController` is the local endpoint's adaptivity brain: from connection stats it decides codec downgrades, last-N cuts, and receive-resolution drops, and reverses them on a ramp (lib-jitsi-meet:modules/qualitycontrol/QualityController.ts:130-134).

## In the system

Created by `JitsiConference`; consumes `statistics` connection stats and drives `ReceiveVideoController`, `SendVideoController`, and `CodecSelection`.

## Behavior notes

1. CPU-limited last-N: floor at `MIN_LAST_N` while limited; when unlimited last-N is requested the client ramps up only to 25, computed as half the currently forwarded sources; normal ramp is +1 per `lastNRampupTime` seconds (60 s default) (lib-jitsi-meet:modules/qualitycontrol/QualityController.ts:34, 246-278).
2. `NOT_DECODING_THRESHOLD_CYCLES = 6` consecutive not-decoding cycles mark a stream undecodable; `P2P_FALLBACK_HOLD_CYCLES = 3` holds the P2P fallback decision (lib-jitsi-meet:modules/qualitycontrol/QualityController.ts:38-42).
3. The decision order on send-side limitation: lower encode resolution first, then cut lastN by half per iteration, and only then consider codec downgrade (lib-jitsi-meet:modules/qualitycontrol/QualityController.ts:349-410).
4. `FixedSizeArray` is a small ring buffer used to average per-stream stats over cycles (lib-jitsi-meet:modules/qualitycontrol/QualityController.ts:99-128).
5. This is the client-side copy of doc-09 3.2's decode-fps feedback loop: the SFU sees the result (last-N, receiver constraints) rather than the loop itself (docs/09-rustdesk-transport-lessons.md#3.2).

## Rust design

No port. Behavior reference for the `bridge` crate: it must expect clients to shrink last-N and receiver constraints under CPU pressure and to ramp back slowly. For the Nitro client, this controller is the JS fallback while a native damped controller (docs/10 C6) does the same job with less JS work.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| C6: native damped decode-fps feedback loop, JS controller as fallback | Prevents death spirals with fewer JS wakeups | Oscillation; must copy dampers from docs/09 | docs/10-performance-playbook.md#3; the loop runs per getStats cycle per stream |

## Tests and fixtures

Upstream reference test: `QualityController.spec.ts` (other agent's batch). Fixture: a stats-cycle series driving a last-N cut and ramp. Not required by this record alone.

## Open questions

1. Exact interplay between `MIN_LAST_N` and forwarded-source halving when both trigger in one cycle (lib-jitsi-meet:modules/qualitycontrol/QualityController.ts:246-278). Resolve in a second pass with the spec file.
