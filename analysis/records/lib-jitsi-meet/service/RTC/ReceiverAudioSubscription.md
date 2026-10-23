---
id: lib-jitsi-meet:service/RTC/ReceiverAudioSubscription.ts
repo: lib-jitsi-meet
path: service/RTC/ReceiverAudioSubscription.ts
lang: ts
loc: 100
kind: source
priority: 2
target: client
subsystem: client.rtc
status: done
decision: adapt
risk: low
requirements: []
touchpoints: [colibri-json]
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/ReceiverAudioSubscription.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/ReceiveAudioController.ts]]"
---
## Purpose

The audio-subscription model: which remote audio sources the local endpoint asks the bridge to forward, plus a normalizer for the legacy message shape.

## In the system

Consumed by `JitsiConference.ts`, `modules/RTC/BridgeChannel.ts`, and `modules/qualitycontrol/ReceiveAudioController.ts`. The message rides the bridge channel to the videobridge.

## Behavior notes

1. The current message shape is `{ all, exclude, include }` where the fields combine rather than exclude each other; `include` adds opt-in sources such as bridge-injected translated audio on top of the `all` baseline (lib-jitsi-meet:service/RTC/ReceiverAudioSubscription.ts:35-52).
2. `normalizeReceiverAudioSubscription` maps the legacy `{ mode, list }` shape: `NONE` to all-false, `INCLUDE` to all-false-plus-list, `EXCLUDE` to all-true-plus-list, and anything else (including `ALL`) to all-true (lib-jitsi-meet:service/RTC/ReceiverAudioSubscription.ts:77-93).
3. Missing fields on a current message default to `{ all: true, exclude: [], include: [] }` (lib-jitsi-meet:service/RTC/ReceiverAudioSubscription.ts:95-99).

## Rust design

This is the client half of the bridge's route-loudest/audio-subscription control. Port the message schema as a serde struct in the colibri-channel model (docs/05, C2) and the normalizer as a pure function; the bridge crate should mirror the same schema.

## Performance opportunities

None applies. One small message per subscription change (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the seven normalizer vectors from the upstream spec into the Rust schema tests.

## Open questions

none.
