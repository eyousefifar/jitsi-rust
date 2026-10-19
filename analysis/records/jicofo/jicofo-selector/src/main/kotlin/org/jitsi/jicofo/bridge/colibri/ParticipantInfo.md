---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ParticipantInfo.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ParticipantInfo.kt
lang: kt
loc: 78
kind: source
priority: 0
target: focus
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: ["endpoint@jitsi:colibri2"]
rust_crates: []
perf_items: 0
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriSessionManager.kt]]"
---

## Purpose

Per-participant Colibri2 state: the endpoint parameters copied at allocation, the mutable mute/source state, and the ICE-restart generation bookkeeping. One instance exists per allocated endpoint. Cited as a collaborator by [[jicofo:.../Colibri2Session.kt]].

## In the system

Constructed only in `ColibriV2SessionManager.doAllocate` (jicofo:.../ColibriV2SessionManager.kt:643), from a `ParticipantAllocationParameters` (jicofo:.../ColibriSessionManager.kt:157-171). All fields are guarded by the manager's `syncRoot` (jicofo:.../ParticipantInfo.kt:48-49, 55-56, 61-62). Consumers: `toEndpoint` in [[jicofo:.../Extensions.kt]] reads the capability flags; the session methods (`updateParticipant`, `restartIce`, `updateRemoteParticipant`, `updateForceMute`) take it as the participant handle (Colibri2Session.kt:209, 238, 381).

## Behavior notes

1. Immutable allocation inputs copied from the parameters: `id`, `statsId`, `useSctp`, `medias`, `supportsPrivateAddresses`, `useSsrcRewriting`, `useRtpMidDemux`, `visitor`, `diarize`, plus the owning `session` (jicofo:.../ParticipantInfo.kt:27-39).
2. Mutable state initialized from the parameters: `audioMuted`/`videoMuted` from `forceMuteAudio`/`forceMuteVideo`, and `sources` (jicofo:.../ParticipantInfo.kt:41-43). The manager updates the mute flags optimistically before sending (jicofo:.../ColibriV2SessionManager.kt:306-313).
3. ICE-restart bookkeeping: `lastRelayedIceGeneration` (out-of-order discard), `lastAnsweredIceGeneration` (tag only the first credentials of a round), `lastSignaledIceUfrag` (recognize the restart answer), all `GENERATION_UNSPECIFIED`/null initially (jicofo:.../ParticipantInfo.kt:46-63). The manager is the only writer (jicofo:.../ColibriV2SessionManager.kt:884-894, 1011-1028).
4. `toJson` renders the debug-state node used by the manager's `debugState` (jicofo:.../ParticipantInfo.kt:65-77; jicofo:.../ColibriV2SessionManager.kt:1051-1074).

## Rust design

A `ParticipantInfo` struct in `crates/focus`: immutable fields plus a `mutable: Mutex`-free design — the struct lives inside the manager's single lock scope (actor task), so plain fields behind the manager's `&mut` suffice; no independent synchronization. `lastSignaledIceUfrag: Option<String>`, generation fields `Option<u32>` mirroring `GENERATION_UNSPECIFIED`. Keep `serde_json` only for the debug-state endpoint; it is not on any signaling path.

## Performance opportunities

None applies. One instance per endpoint, created at join time; no per-message or per-packet work (docs/10 section 5 item 6).

## Tests and fixtures

No dedicated test file; the struct's semantics (mute deltas, ICE generation guards) are exercised by `ColibriV2SessionManagerTest`. No fixtures beyond the manager record's `colibri2/` set.

## Open questions

none
