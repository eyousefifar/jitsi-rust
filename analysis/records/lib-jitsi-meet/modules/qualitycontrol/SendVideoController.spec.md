---
id: lib-jitsi-meet:modules/qualitycontrol/SendVideoController.spec.ts
repo: lib-jitsi-meet
path: modules/qualitycontrol/SendVideoController.spec.ts
lang: ts
loc: 359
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
tests_to_port: ["modules/qualitycontrol/SendVideoController.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/qualitycontrol/SendVideoController.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/MediaSessionEvents.ts]]"
---
## Purpose

Tests send-side resolution constraint propagation between the JVB session, the P2P session, and bridge channel `SenderSourceConstraints` messages.

## In the system

Karma unit test. Mock jingle sessions emit `REMOTE_SOURCE_CONSTRAINTS_CHANGED`; the controller decides which session applies which maxHeight (lib-jitsi-meet:modules/qualitycontrol/SendVideoController.spec.ts:32, 79-345).

## Behavior notes

1. JVB-active: the bridge constraint applies to all sessions; a stale constraint from a non-active session is dropped; values clamp to `min(preferred, remote)`; `maxHeight=-1` normalizes to MAX_LOCAL_RESOLUTION; unchanged values skip propagation (lib-jitsi-meet:modules/qualitycontrol/SendVideoController.spec.ts:97-150).
2. P2P race: when P2P becomes active the controller uses the P2P content-modify constraint and ignores later bridge constraint updates (lib-jitsi-meet:modules/qualitycontrol/SendVideoController.spec.ts:152-217).
3. Bridge SenderSourceConstraints: the bridge cannot disable a source the p2p peer receives; the p2p constraint wins while p2p is active and is re-applied when JVB returns (lib-jitsi-meet:modules/qualitycontrol/SendVideoController.spec.ts:219-290).
4. `configureConstraintsForLocalSources` applies preferred resolution when no remote constraint exists, else `min(preferred, remote)` (lib-jitsi-meet:modules/qualitycontrol/SendVideoController.spec.ts:292-316).

## Rust design

Port as a constraint store `{ per-session stored constraints, active session id, preferred height }` with the min-clamp and -1 normalization rules in the client Rust core.

## Performance opportunities

None applies. Event-driven, one message per constraint change (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the four groups to the client Rust core. The bridge constraint message shape feeds the colibri-channel schema (docs/05, C2).

## Open questions

none.
