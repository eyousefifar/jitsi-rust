---
id: lib-jitsi-meet:modules/RTC/TraceablePeerConnection.spec.ts
repo: lib-jitsi-meet
path: modules/RTC/TraceablePeerConnection.spec.ts
lang: ts
loc: 184
kind: test
priority: 2
target: client
subsystem: client.rtc
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/RTC/TraceablePeerConnection.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TPCUtils.ts]]"
---
## Purpose

Tests transceiver direction policy (the audio-active workaround) and remote-track removal bookkeeping under SSRC rewriting.

## In the system

Karma unit test with mocked transceivers and senders; the `_removeRemoteTrack` tests build a tpc with a mocked track map (lib-jitsi-meet:modules/RTC/TraceablePeerConnection.spec.ts:9-181).

## Behavior notes

1. `getTransceiverDirection` suspends an audio sender (recvonly) when the audio-active workaround is needed and audio transfer is inactive; video senders never suspend this way; without the workaround the direction stays sendrecv (lib-jitsi-meet:modules/RTC/TraceablePeerConnection.spec.ts:16-80).
2. `getMediaTransferDirection`/`setMediaTransferActive` suspend and resume senders regardless of track presence, leaving no-track resume unchanged (lib-jitsi-meet:modules/RTC/TraceablePeerConnection.spec.ts:82-104).
3. `_removeRemoteTrack` under SSRC rewriting clears the ssrc-to-track entry so a re-add of the same SSRC is not deduped and emits REMOTE_TRACK_REMOVED; it keeps the entry when it now maps to a different remapped track, and is a no-op without an owner (lib-jitsi-meet:modules/RTC/TraceablePeerConnection.spec.ts:106-181).

## Rust design

Browser-bound. The SSRC-map invariant is the same one the bridge's rewriting must respect (doc 02, svc rewriting); keep the three removal cases as behavior notes for the client workstream.

## Performance opportunities

None applies. Event-path only (docs/10-performance-playbook.md#5).

## Tests and fixtures

Keep in JS. The direction workaround rule ports as a note in the client workstream docs, not as Rust code.

## Open questions

none.
