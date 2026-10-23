---
id: lib-jitsi-meet:JitsiConferenceEvents.ts
repo: lib-jitsi-meet
path: JitsiConferenceEvents.ts
lang: ts
loc: 586
kind: source
priority: 0
target: client
subsystem: client.conference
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
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/KeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/ManagedKeyHandler.js]]"
  - "[[lib-jitsi-meet:JitsiConferenceEvents.spec.ts]]"
---
## Purpose

`JitsiConferenceEvents` is the string enum of the public conference event names. The `jitsi-meet` app subscribes to these on the `JitsiConference` emitter. It is the contract between the client library and the UI.

## In the system

Pure data. Producers are `JitsiConference` and `JitsiConferenceEventManager` (lib-jitsi-meet:JitsiConference.ts, lib-jitsi-meet:JitsiConferenceEventManager.ts). The spec file `JitsiConferenceEvents.spec.ts` verifies the constants (unverified content).

## Behavior notes

1. The enum defines 99 event constants. Values are stable strings, mostly prefixed `conference.` (lib-jitsi-meet:JitsiConferenceEvents.ts:1-586, count from the constant list).
2. Three private events carry the underscore prefix and are not part of the public API: `_MEDIA_SESSION_ACTIVE_CHANGED`, `_MEDIA_SESSION_STARTED`, and `_P2P_FALLBACK_NEEDED` (lib-jitsi-meet:JitsiConferenceEvents.ts:573-585). The conference emits and consumes them internally (lib-jitsi-meet:JitsiConference.ts:749-751, 1697-1699).
3. The event names are UI-facing only. They never cross the wire. The wire-visible counterparts are MUC presence, Jingle, and bridge-channel messages that `JitsiConferenceEventManager` translates (lib-jitsi-meet:JitsiConferenceEventManager.ts:65-759).
4. Naming style is inconsistent by history: snake_case values like `conference.audio_input_state_changed` and camelCase values like `conference.bridgeBweStatsReceived` coexist (lib-jitsi-meet:JitsiConferenceEvents.ts:7, 104). A reimplementation must match the exact strings if it wants to run against the stock app code.
5. Documented payload shapes sit in the JSDoc of each constant, for example `AV_MODERATION_CHANGED` carrying `{ enabled, mediaType, actor }` (lib-jitsi-meet:JitsiConferenceEvents.ts:42-52).

## Rust design

No port. Behavior reference. When the client workstream defines a typed event bus for a Rust headless client or for Nitro event delivery, this enum is the vocabulary list. Model it as a Rust enum with `#[serde(rename)]` to the exact strings, keeping the three private events out of the public type.

## Performance opportunities

None applies. The file holds constant strings. It has no runtime behavior (docs/10-performance-playbook.md#5: no allocations, copies, locks, syscalls, or scale cost).

## Tests and fixtures

Upstream reference test: `JitsiConferenceEvents.spec.ts` (constant checks, unverified). No fixtures. Consumer records that emit these events link back here.

## Open questions

none.
