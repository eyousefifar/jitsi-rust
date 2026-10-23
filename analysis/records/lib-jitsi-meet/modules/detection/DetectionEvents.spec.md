---
id: lib-jitsi-meet:modules/detection/DetectionEvents.spec.ts
repo: lib-jitsi-meet
path: modules/detection/DetectionEvents.spec.ts
lang: ts
loc: 27
kind: test
priority: 2
target: client
subsystem: client.detection
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/detection/DetectionEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/detection/DetectionEvents.ts]]"
  - "[[lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts]]"
---
## Purpose

Regression guard for the public string constants of `DetectionEvents`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `modules/detection/DetectionEvents.ts` and pins each value. The jitsi-meet app and lib-jitsi-meet internals consume the same strings, so the test guards the client API surface.

## Behavior notes

1. Pins 7 detection event strings, for example `DETECTOR_STATE_CHANGE = 'detector_state_change'`, `VAD_NOISY_DEVICE = 'detection.vad_noise_device'`, and `VAD_TALK_WHILE_MUTED = 'detection.vad_talk_while_muted'` (lib-jitsi-meet:modules/detection/DetectionEvents.spec.ts:14-20).
2. `NO_AUDIO_INPUT` uses the value `'no_audio_input_detected'`, not a `detection.` prefixed string (lib-jitsi-meet:modules/detection/DetectionEvents.spec.ts:16).
3. The unknown-members test closes the export set (lib-jitsi-meet:modules/detection/DetectionEvents.spec.ts:23-26).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table. The Rust client workstream consumes the table as a conformance check; the stock client stays untouched (docs/05, R-cl-001).

## Performance opportunities

None applies. The file holds compile-time string equality checks. It runs no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings. No wire capture needed.

## Open questions

none.
