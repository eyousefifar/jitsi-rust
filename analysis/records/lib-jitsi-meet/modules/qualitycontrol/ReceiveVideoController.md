---
id: lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.ts
repo: lib-jitsi-meet
path: modules/qualitycontrol/ReceiveVideoController.ts
lang: ts
loc: 281
kind: source
priority: 2
target: client
subsystem: client.quality
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["colibri websocket JSON", "ReceiverVideoConstraints"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/qualitycontrol/QualityController.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:service/RTC/StandardVideoQualitySettings.ts]]"
---
## Purpose

`ReceiveVideoController` turns app-facing quality settings into the receiver video constraints message the bridge consumes: last-N, per-source max frame heights, and assumed bandwidth (lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.ts:25-29).

## In the system

Owned by `JitsiConference`; its constraints object is what `JitsiConference.setReceiverConstraints` sends over the bridge channel. `JitsiMeetJS.joinConference` seeds it with `maxHeight: 720`, `lastN: -1` (lib-jitsi-meet:JitsiMeetJS.ts:516-520).

## Behavior notes

1. Initial last-N is `startLastN`, else `channelLastN`, else unlimited; `maxFrameHeight` starts at the constant `MAX_HEIGHT` (lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.ts:54-90).
2. Default per-source constraints give every remote video source the same max height; `constraints` in the message carry per-source exceptions keyed by source name (lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.ts:92-114).
3. CPU-limited receive resolution clamps individual per-source heights to the global max (lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.ts:115-130, 248).
4. The message shape matches the bridge's `ReceiverVideoConstraints` JSON: `lastN`, `assumedBandwidthBps`, default `maxHeight`, and `constraints` map (lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.ts:17-23, defaults at 80-90). Wire format documented in docs/04 colibri websocket JSON.

## Rust design

No port. Behavior reference for the `bridge` crate's constraint handling: this file is the producer side of the receiver-constraints message. A Rust conformance client must build byte-identical JSON, including the `assumedBandwidthBps` field.

## Performance opportunities

None applies. One JSON message per constraint change (user action or adaptivity cycle) (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `ReceiveVideoController.spec.ts` (other agent's batch). Fixture: the receiver-constraints JSON from one real session, for bridge conformance. Not required by this record alone.

## Open questions

none
