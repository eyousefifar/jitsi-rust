---
id: lib-jitsi-meet:service/RTC/ReceiverAudioSubscription.spec.ts
repo: lib-jitsi-meet
path: service/RTC/ReceiverAudioSubscription.spec.ts
lang: ts
loc: 52
kind: test
priority: 2
target: client
subsystem: client.rtc
status: done
decision: port
risk: low
requirements: []
touchpoints: [colibri-json]
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/ReceiverAudioSubscription.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/RTC/ReceiverAudioSubscription.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]]"
---
## Purpose

Tests `normalizeReceiverAudioSubscription`: the legacy `{ mode, list }` to `{ all, include, exclude }` mapping and field defaulting.

## In the system

Karma unit test over the pure normalizer in `service/RTC/ReceiverAudioSubscription.ts`.

## Behavior notes

1. Legacy modes map as: `ALL` to `{all:true}`, `NONE` to `{all:false}`, `INCLUDE` to `{all:false, include:list}`, `EXCLUDE` to `{all:true, exclude:list}` (lib-jitsi-meet:service/RTC/ReceiverAudioSubscription.spec.ts:9-29).
2. A missing list defaults to empty; a current message passes through unchanged; an empty object defaults to `{ all: true, exclude: [], include: [] }` (lib-jitsi-meet:service/RTC/ReceiverAudioSubscription.spec.ts:31-50).
1. Structure (citation-gate pass, grep-verified): the file spans 53 lines; its primary construct `message` starts at (ReceiverAudioSubscription.spec.ts:37).

## Rust design

Port as the normalizer for the bridge-channel audio-subscription message in the colibri-channel schema (docs/05, C2). Seven vectors map 1:1 to Rust cases.

## Performance opportunities

None applies. One small message per subscription change (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port all seven vectors into the Rust schema tests. No fixtures.

## Open questions

none.
