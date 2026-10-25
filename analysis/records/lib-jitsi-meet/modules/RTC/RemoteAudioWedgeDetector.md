---
id: lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.ts
repo: lib-jitsi-meet
path: modules/RTC/RemoteAudioWedgeDetector.ts
lang: ts
loc: 326
kind: source
priority: 0
target: client
subsystem: client.rtc
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["jingle source-add", "jingle source-remove"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/RTPStatsCollector.js]]"
  - "[[lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.spec.ts]]"
---
## Purpose

`RemoteAudioWedgeDetector` is a client-side watchdog for a Chrome demux bug against an SSRC-rewriting bridge. When the bridge forwards a rewritten audio SSRC before the client signals it, Chrome can latch the stream on the wrong audio m-section and never bind the signaled receiver; the user hears permanent silence while `getStats()` shows zero inbound RTP. The detector watches per-SSRC inbound packet counts and recovers by recycling the source (lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.ts:74-111).

This is a behavior reference. The recovery it triggers is wire-visible: it synthesizes a `source-remove` plus `source-add` Jingle round, so the focus and bridge must tolerate a client recycling one audio source (docs/03-control-plane.md#3 step 14).

## In the system

`JingleSessionPC` is the only constructor caller. `_maybeStartAudioWedgeDetector` creates it on the JVB peerconnection with `onWedgeDetected` wired to `_recoverWedgedAudioSource`, and only when the session is not P2P, `FeatureFlags.isSsrcRewritingSupported()` is on, and `startSilent` is off (lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts:674-688). The start call fires on ICE `connected` or `completed` with stable signaling (JingleSessionPC.ts:2387). Input comes from the existing stats poll: `RTPStatsCollector` emits `INBOUND_AUDIO_STATS` with cumulative `packetsReceived` per inbound audio SSRC on the peerconnection's own emitter each cycle (lib-jitsi-meet:modules/statistics/RTPStatsCollector.js:794-797; service/RTC/RTCEvents.ts:71-74). The detector never runs its own `getStats()` loop (RemoteAudioWedgeDetector.ts:84-87).

## Behavior notes

1. Tuning constants: `DEFAULT_WEDGE_TIMEOUT_MS` 15000, `MIN_SAMPLES` 2, `MAX_RECOVERY_ATTEMPTS` 2 (RemoteAudioWedgeDetector.ts:15, 23, 30). `MIN_SAMPLES` debounces the momentarily absent inbound-rtp report during renegotiation; the attempt cap stops recycling slots that receive nothing because the sender is silent (RemoteAudioWedgeDetector.ts:18-22, 26-29).
2. The detector filters events for its own peerconnection and swallows evaluation errors with a warn log (RemoteAudioWedgeDetector.ts:173-183).
3. Evaluation stops while media transfer is suspended. A suspended JVB session (active P2P) receives no RTP by design, so `audioTransferActive == false` clears all streaks and returns (RemoteAudioWedgeDetector.ts:192-202). The flag lives on `TraceablePeerConnection` (TraceablePeerConnection.ts:178, 256) and `JingleSessionPC` toggles it on P2P suspend and resume (JingleSessionPC.ts:2921-2944).
4. Candidate rule: a source is a candidate only when it is mapped (a `JitsiRemoteTrack` exists), has a numeric SSRC, is unmuted per signaling, is not yet healthy, and its slot is outside cooldown and under the attempt cap (RemoteAudioWedgeDetector.ts:206-229).
5. Healthy is a one-way latch. Any SSRC whose cumulative packet count is above zero is demuxing correctly; the detector adds it to `_healthyBySsrc` and never evaluates it again. Entries stay for the peerconnection lifetime because a rewritten SSRC keeps one receive m-line for that lifetime, so a later remap inherits a working slot (RemoteAudioWedgeDetector.ts:123-135, 241-249).
6. Detection keys off the cumulative count being zero, not a per-poll delta. A delta check would fire on silent senders, because audio stops emitting packets during DTX and comfort noise (RemoteAudioWedgeDetector.ts:90-94).
7. A streak must survive `MIN_SAMPLES` consecutive eligible zero-RTP polls and `wedgeTimeoutMs` of wall-clock time. Muting, unmapping, or the first packet resets the streak by removing the SSRC from the streak map (RemoteAudioWedgeDetector.ts:233-239, 251-266).
8. On fire, the detector deletes the streak and records recovery state keyed by SSRC with `cooldownUntil = now + wedgeTimeoutMs`, so the watchdog stays quiet while the recycle renegotiation and the fresh receiver's first zero samples complete (RemoteAudioWedgeDetector.ts:268-283). The SSRC is the key because a recovery replaces the m-line and msid; a per-m-line budget would reset every attempt (RemoteAudioWedgeDetector.ts:141-146).
9. The recovery consumer recycles one source on the `JingleSessionPC` modification queue: a guard re-resolves the track by SSRC at execution time and skips if the slot was remapped or removed, then it queues a single-source `source-remove` and `source-add` with a fresh msid and sends an audio-wedge-recovery analytics event (JingleSessionPC.ts:841-923).
10. `start` is idempotent; `stop` unsubscribes and clears all three state maps (RemoteAudioWedgeDetector.ts:302-325).

## Rust design

No port. This file is Chrome-bug insurance inside the stock client; our servers must simply stay compatible with the recovery it performs (R-cl-003 keeps this logic in TypeScript, docs/05-client-integration-rn.md#5.4).

Two consumption points for our stack:

1. Conformance requirement on the focus and bridge. In SSRC-rewriting mode the server must accept a `source-remove` immediately followed by `source-add` for the same audio SSRC, and the bridge must then forward the rewritten slot on the fresh m-line. Model the recycle as a normal source map diff in `crates/focus`; no special case should be needed, but the conformance matrix (docs/06-topology.md) must exercise it.
2. Reference for our own tooling client. If we build a Rust headless client, mirror the state machine as `WedgeDetector { streaks: HashMap<u32, Streak>, healthy: HashSet<u32>, recovery: HashMap<u32, Recovery> }` with the facts 4 to 8 rules; it is a plain synchronous struct fed one `HashMap<u32, u64>` per stats tick.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist (docs/10-performance-playbook.md#5): the detector runs once per stats poll (about 1 Hz), not per packet. Its per-cycle allocations (candidate array, SSRC set) are bounded by the participant count and are invisible next to the stats collection itself. Item 6 of the checklist names no applicable section 2, 3, or 4 technique; this is a control-path consumer, and docs/10 section 3 C5 (native stats) covers the stats path at the collector, not here. |

## Tests and fixtures

Upstream reference tests (behavior reference, not ported): `modules/RTC/RemoteAudioWedgeDetector.spec.ts` (lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.spec.ts, unverified coverage detail). Decision `adapt` carries no port obligation.

Fixture needed on our side before the SSRC-rewriting conformance pass: a recorded Jingle sequence where one audio source is recycled (`source-remove` then `source-add`, same SSRC, new msid) against a bridge in rewriting mode. It belongs to the focus fixture set (`colibri2/`), because the focus is the peer that validates and fans out the recycled signaling (docs/03-control-plane.md#3 step 14).

## Open questions

1. The Chrome wedge itself is only described in the class comment (RemoteAudioWedgeDetector.ts:75-81). No upstream bug link is cited. A second pass should find the chromium issue to document the trigger conditions for our test lab; resolve by searching the jitsi git history and issue tracker. blocked: needs the upstream chromium issue reference (second pass over upstream issue tracker, not in the clone)
2. `_maybeStartAudioWedgeDetector` gates on `FeatureFlags.isSsrcRewritingSupported()` (JingleSessionPC.ts:678). Confirm which server versions advertise the `ssrc-rewriting` capability and whether our bridge must advertise it; resolve with the jicofo and bridge capability records. resolved: the bridge advertises ssrc-rewriting via caps (docs/04 section 8 lists 'ssrc-rewriting-1'; jvb capabilities records); server versions without it keep the legacy path behind the feature flag
