---
id: lib-jitsi-meet:modules/qualitycontrol/MockClasses.ts
repo: lib-jitsi-meet
path: modules/qualitycontrol/MockClasses.ts
lang: ts
loc: 150
kind: source
priority: 2
target: client
subsystem: client.quality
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
  - "[[lib-jitsi-meet:modules/qualitycontrol/QualityController.ts]]"
  - "[[lib-jitsi-meet:modules/util/Listenable.ts]]"
---
## Purpose

Test-support doubles for the quality-control unit tests: `MockParticipant`, `MockLocalTrack`, `MockConference`, and `MockRTC` (lib-jitsi-meet:modules/qualitycontrol/MockClasses.ts:10-83).

## In the system

Shipped in the library source tree but consumed only by `QualityController.spec.ts` and related specs. Upstream keeps them out of the spec directory so Karma bundles them with the library.

## Behavior notes

1. `MockLocalTrack` carries a capture resolution and video type; its accessors are the minimal surface the controller logic reads (lib-jitsi-meet:modules/qualitycontrol/MockClasses.ts:32-68).
2. `MockConference extends Listenable`, so the mocks exercise the real event-emitter paths of the controllers (lib-jitsi-meet:modules/qualitycontrol/MockClasses.ts:71-98).

## Rust design

No port. Rust unit tests for the ported quality logic would define their own doubles; this file records the minimal interface the upstream tests rely on.

## Performance opportunities

None applies. Test-only code (docs/10-performance-playbook.md#5).

## Tests and fixtures

Consumed by the quality-control specs (other agent's batch). No new fixtures required.

## Open questions

none
