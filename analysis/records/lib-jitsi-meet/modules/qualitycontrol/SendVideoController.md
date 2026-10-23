---
id: lib-jitsi-meet:modules/qualitycontrol/SendVideoController.ts
repo: lib-jitsi-meet
path: modules/qualitycontrol/SendVideoController.ts
lang: ts
loc: 212
kind: source
priority: 2
target: client
subsystem: client.quality
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["SenderVideoConstraints", "jitsi-participant-metadata presence"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/qualitycontrol/QualityController.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
---
## Purpose

`SendVideoController` manages per-session, per-source send max-frame heights across all media sessions (JVB and P2P) of one conference, applying the bridge's sender constraints to the local encoders (lib-jitsi-meet:modules/qualitycontrol/SendVideoController.ts:16-22).

## In the system

Owned by `JitsiConference`. The bridge delivers per-source sender constraints; this class maps them onto `TraceablePeerConnection` encoder settings.

## Behavior notes

1. Constraints live in a `WeakMap<JingleSessionPC, Map<sourceName, height>>` so each media session keeps its own values across JVB-to-P2P switches (lib-jitsi-meet:modules/qualitycontrol/SendVideoController.ts:28-36).
2. Constraints received for an inactive session are stored, not applied, so the session is correct when it later becomes active (lib-jitsi-meet:modules/qualitycontrol/SendVideoController.ts:55-70).
3. A bridge height of `-1` normalizes to `MAX_LOCAL_RESOLUTION` (lib-jitsi-meet:modules/qualitycontrol/SendVideoController.ts:63-68, 74-76).
4. Changes propagate to the local source's encode resolution only when the value actually changed (lib-jitsi-meet:modules/qualitycontrol/SendVideoController.ts:77-84).

## Rust design

No port. Behavior reference for the `bridge` crate: sender-side constraints are bridge-to-client orders; this file defines how stock clients interpret `-1` (unlimited, up to local max) and per-source keys. A conformance client should react identically.

## Performance opportunities

None applies. Encoder constraint application happens on bridge messages, not per frame (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `SendVideoController.spec.ts` (other agent's batch). No new fixtures required.

## Open questions

none
