---
id: jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java
lang: java
loc: 907
kind: source
priority: 1
target: sip
subsystem: sip.ivr
status: done
decision: port
risk: medium
requirements: [R-fc-002]
touchpoints: ["json-message@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [tokio, rtp]
perf_items: 3
tests_to_port: []
fixtures_needed: ["sip-sounds/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/lobby/Lobby.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/health/SipHealthPeriodicChecker.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sounds/PlaybackQueue.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundRateLimiter.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/Util.java]]"
---
## Purpose

`SoundNotificationManager` decides which IVR sound a SIP caller hears and when: recording and live-streaming notices, participant join/left, alone-in-conference, max-occupants refusal, and the four lobby states. It also owns the RTP injection path that turns an Opus file into real-time RTP on the SIP leg.

## In the system

`SipGatewaySession` constructs one per session (jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java:231-232) and feeds it presence, call state, member join/left, room joined, call ended, lobby events, and max-occupants (SipGatewaySession.java:728, 1115-1119, 1131, 1142-1152, 1161-1167, 1175-1181, 1216-1218, 1264, 1636). `JvbConference` routes MUC member events into the session (jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java:1137, 1329, 1424, 1440, 1533). `Lobby` drives the lobby sounds through the session's getter (jigasi:src/main/java/org/jitsi/jigasi/lobby/Lobby.java:238-239, 264-303). `PlaybackQueue` calls back into the static `injectSoundFile` (jigasi:src/main/java/org/jitsi/jigasi/sounds/PlaybackQueue.java:232), and `SipHealthPeriodicChecker` uses it for a self-test (jigasi:src/main/java/org/jitsi/jigasi/health/SipHealthPeriodicChecker.java:314-315).

## Behavior notes

1. Twelve Opus sound constants map the notification set: `RecordingOn`, `RecordingStopped`, `LiveStreamingOn`, `LiveStreamingOff`, `MaxOccupants`, `Alone`, `ParticipantLeft`, `ParticipantJoined`, `LobbyAccessGranted`, `LobbyAccessDenied`, `LobbyMeetingEnd`, `LobbyWait` (SoundNotificationManager.java:56-117). Files ship as classpath resources in `reference/jigasi/src/main/resources/sounds/`.
2. Recording detection runs only on presence from the focus resource: it reads the `RecordingStatus` extension and the `audioRecorderEnabled` conference property, computes ON when either says so, dedups unchanged status, then queues the on-sound (rate limited, 10 s window) or the off-sound (not limited) (SoundNotificationManager.java:225-303, 180).
3. `injectSoundFile` plays only in translator mode with Opus negotiated: it requires the account property `USE_TRANSLATOR_IN_CONFERENCE`, a live audio `MediaStream`, and a non-(-1) dynamic payload type for Opus (SoundNotificationManager.java:324-331). This is safe because translator mode relays the JVB's Opus untouched, so the SIP side already speaks Opus (SoundNotificationManager.java:306-309).
4. `injectSoundFileInStream` reads the Ogg Opus file, picks random 16-bit `seq`, `ts`, and `ssrc` values, and injects one RTP packet per Opus frame through the stream's `injectPacket`, marking packets `setSkipStats(true)` (SoundNotificationManager.java:355-405).
5. The injector paces at real time: frame duration is `nSamples/48` (48 kHz Opus), the deadline advances per frame, and the first 200 ms is sent as a burst with no sleeping (SoundNotificationManager.java:364-411). Sequence rolls over at `SEQUENCE_MAX`; timestamp wraps at `TimestampUtils.MAX_TIMESTAMP_VALUE` (SoundNotificationManager.java:370-381).
6. On `CallPeerState.BUSY` the manager delays hangup 5 s so jitsi-meet can display BUSY; on `CONNECTED` it plays the recording-on sound if recording, answers with the max-occupants sound and a 15 s delayed hangup when the limit was hit, else starts the playback thread and plays the joined sound; on `DISCONNECTED` it stops playback (SoundNotificationManager.java:422-464, 124).
7. Delayed hangups each spawn a throwaway thread that sleeps then hangs up and counts down the `hangupWait` latch (SoundNotificationManager.java:466-483).
8. `indicateMaxOccupantsLimitReached` blocks its caller: it sets the flag, creates the latch, accepts the call, then awaits up to 15 s for the sound-and-hangup cycle (SoundNotificationManager.java:499-526). The caller is the max-occupants branch of the session (SipGatewaySession.java:1264).
9. Alone notification: on room join with at most 2 participants, or immediately on JVB call end, schedule `Alone.opus` after 15 s or 0 s; any member join cancels the pending timer; `onJvbCallEnded` also resets all three rate limiters (SoundNotificationManager.java:170, 532-594, 649-657, 627).
10. Join/left sounds require a call in progress (sip or jvb) and pass 30 s rate limiters; left also requires the JVB conference still started, so the SIP side hanging up does not play a left sound (SoundNotificationManager.java:175, 185, 601-644, 773-813).
11. Lobby sounds go through `playSoundFileIfPossible`, which accepts the call if not yet in progress; `LobbyAccessDenied` and `LobbyMeetingEnd` hang up after playback via the queue delegate, and `LobbyWait` notifies `notifyLobbyJoined` after playback (SoundNotificationManager.java:664-737, PlaybackQueue.java:235-239).
12. The alone timer and its task serialize on one sync object; the three rate limiters and the jibri status field are lazily created or written without synchronization (SoundNotificationManager.java:191-202, 823-878, 129, 270).

## Rust design

The manager folds into the session actor plus one playback task. Actor state: `jibri_status`, the current on-sound name, `max_occupants_reached`, and the three rate-limiter timestamps (`SoundRateLimiter` becomes a `last_fired: Option<Instant>` check, replacing the lazy objects of fact 12). The alone timer becomes a `tokio::time::sleep_until` join handle with cancel-by-abort, replacing `Timer` plus the sync block (facts 9, 12).

The playback queue is the `PlaybackQueue` record's actor; this file's logic becomes command handlers that enqueue `Play { file, on_finish }`. The delayed hangups of facts 6-7 become one `sleep_until` task per hangup with a cancellation token, not a thread per hangup.

`injectSoundFileInStream` ports as a real-time pacer task over the embedded Opus asset: decode frames once (cache them per file, they are static), then a loop that stamps a fresh random 16-bit `ssrc`/initial `seq`/`ts` per playback (fact 4), writes payload into one reused `BytesMut`, and sleeps to the frame deadline with the 200 ms initial burst (fact 5). Injection goes into the SIP leg's outgoing audio source with `setSkipStats` semantics preserved so health stats ignore notification traffic. The translator-mode and Opus-payload guards of fact 3 stay as preconditions on the inject path.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache decoded Opus frames per sound file | Removes Ogg parse plus per-frame read on every playback | low | Checklist item 1: upstream re-parses the resource per play (fact 4); sounds are static assets, parse once |
| One reused packet buffer per playback task | Removes one allocation plus copy per 20 ms frame during playback | low | Checklist item 2: `makeRTP` allocates and `arraycopy` per frame (fact 4-5); playback is up to 15 s of 50 fps frames |
| Replace per-frame `Thread.sleep` pacing with a deadline-driven pacer | Steady playback without timer drift accumulation | low | Checklist item 4: upstream sleeps after each inject (fact 5); `sleep_until(deadline)` keeps the same schedule without cumulative drift |

Checklist (docs/10#5): 1. allocations: per-frame `RawPacket` during playback only; the cache removes the parse. 2. copies: one payload copy per frame is irreducible into the stream buffer; the second copy of fact 5 folds away. 3. locks: `participantAloneNotificationSync` and lazy-init races collapse into the actor. 4. syscalls: none beyond the audio transport. 5. at 10x: playback tasks are per session and mostly idle; the blocked caller of fact 8 parks an XMPP thread per max-occupants call and is the first thing to break in a storm. 6. techniques: none from docs/10 sections 2-4; the conference media path is untouched.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test targets this class (grep over `reference/jigasi/src/test` finds none). Required fixture (`sip-sounds/`, risk gate): the 12 Opus files copied from `reference/jigasi/src/main/resources/sounds/` plus one captured RTP dump of a playback to pin seq/ts/ssrc policy of fact 4. Port-level tests: recording status edge transitions (fact 2), rate-limiter windows (facts 2, 10), alone-timer schedule and cancel (fact 9), lobby hangup delegates (fact 11), max-occupants accept-play-hangup cycle (facts 6, 8), injector guards (fact 3).

## Open questions

1. The 16-bit `ssrc` range (fact 4) is unusual for RTP; whether any SIP peer or recorder depends on it is `unverified`. Resolve by checking what jitsi-meet does with the SIP leg's SSRC in translator mode. blocked: checking what jitsi-meet does with the sip leg's ssrc in translator mode — not answerable statically in this pass
2. `MAX_OCCUPANTS_SOUND_DURATION_SEC` is 15 s for a 10 s file (SoundNotificationManager.java:120-124); the extra 5 s covers answer time. Whether the hangup must land only after audio stops, or strictly at 15 s, is `unverified`; a SIP trace of a stock deployment would settle it. blocked: needs live capture or deployment survey — not statically answerable

## 