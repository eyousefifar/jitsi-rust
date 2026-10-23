---
id: lib-jitsi-meet:service/RTC/IceRestartReason.ts
repo: lib-jitsi-meet
path: service/RTC/IceRestartReason.ts
lang: ts
loc: 23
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
tests_to_port: ["none (no spec file)"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
---
## Purpose

String enum classifying why an in-place ICE restart of the JVB session was requested.

## In the system

Consumed by `JitsiMeetJS.ts`, `JitsiConference.ts`, and `modules/xmpp/JingleSessionPC.ts`. Pure data.

## Behavior notes

1. Three values: `api`, `ice-failed`, `network-change` (lib-jitsi-meet:service/RTC/IceRestartReason.ts:12-22).
2. The JSDoc states the reason is telemetry only: the bridge and jicofo see a plain ice-restart with no reason attached (lib-jitsi-meet:service/RTC/IceRestartReason.ts:2-5).

## Rust design

Behavior reference. Useful to the bridge team as the client-side restart taxonomy behind ICE-restart rates (doc 02, M5 keyframe/PLI discipline analog).

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `none (no spec file)` pins the strings. No fixtures needed.

## Open questions

none.
