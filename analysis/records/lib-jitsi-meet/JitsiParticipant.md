---
id: lib-jitsi-meet:JitsiParticipant.ts
repo: lib-jitsi-meet
path: JitsiParticipant.ts
lang: ts
loc: 434
kind: source
priority: 2
target: client
subsystem: client.conference
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["jitsi-participant-metadata presence", "SourceInfo presence"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts]]"
  - "[[lib-jitsi-meet:service/RTC/SignalingLayer.ts]]"
---
## Purpose

`JitsiParticipant` is the client-side model of one conference member: identity, role, mute state, and the per-media source map that source-name signaling fills (lib-jitsi-meet:JitsiParticipant.ts:15-18).

## In the system

Constructed by `JitsiConference` when MUC presence creates a member; updated by the signaling layer through `ChatRoom`. `getSources` feeds source-name-based track matching in `JitsiRemoteTrack`.

## Behavior notes

1. The participant id is the JID resource: `Strophe.getResourceFromJid(jid)` at construction (lib-jitsi-meet:JitsiParticipant.ts:82). The initial role is the string `'none'` (lib-jitsi-meet:JitsiParticipant.ts:87).
2. The source model is `Map<MediaType, Map<sourceName, ISourceInfo>>` where `ISourceInfo` is `{muted, videoType}` (lib-jitsi-meet:JitsiParticipant.ts:32, 98-109). `_setSources` lazily creates the inner map per media type (lib-jitsi-meet:JitsiParticipant.ts:136-152). This mirrors the source-name presence model the bridge consumes (docs/04 presence `audiomuted`/`videomuted`).
3. `setProperty` emits `PARTICIPANT_PROPERTY_CHANGED` on the conference emitter only when the value changed, passing participant, name, old value, new value (lib-jitsi-meet:JitsiParticipant.ts:406-418).
4. `isModerator` is an exact string comparison against `'moderator'` (lib-jitsi-meet:JitsiParticipant.ts:318-320); role values come from MUC affiliation mapping in `ChatRoom`.
5. `isHiddenFromRecorder` and `isVideoHiddenFromRecorder` read the string flags `hidden-from-recorder` and `video-hidden-from-recorder` from the JWT identity object, compared as strings against `'true'` (lib-jitsi-meet:JitsiParticipant.ts:303-313).
6. `getTracks` returns a defensive copy of the track array; `_isMediaTypeMuted` folds over tracks and treats non-matching media types as pass (lib-jitsi-meet:JitsiParticipant.ts:121-126, 259-261).

## Rust design

No port. Client behavior reference. Two server-facing facts:

1. The `recorder` crate must set `hidden-from-recorder` in the JWT identity for invisible recording participants; the flag is identity-carried, not presence-carried.
2. The `focus`/`bridge` source-name model must stay consistent with the `{muted, videoType}` pair per source name; a Rust conformance client replicates this map when parsing presence.

## Performance opportunities

None applies. State container updated at presence-event frequency. The per-call array copy in `getTracks` is event-rate, not per-packet (docs/10-performance-playbook.md#5 items 1-6).

## Tests and fixtures

Upstream reference tests: `JitsiConference.spec.ts` participant creation paths. For the corpus: a presence snapshot fixture with source names plus a JWT identity fixture carrying `hidden-from-recorder`. No new fixture set is required by this file alone.

## Open questions

1. Who sets `supportsDTMF` on a participant. The field exists (lib-jitsi-meet:JitsiParticipant.ts:85, 431-433) but this file has no setter; resolve by grepping `JitsiConference.ts` for `_supportsDTMF`. resolved: set from the caps feature 'urn:xmpp:jingle:dtmf:0' (lib-jitsi-meet:JitsiConference.ts:1616), consumed at :4398
